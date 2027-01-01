//! Durable work. A claim fences writes to the job, not effects on its subject.
//! Handlers must check current state and tolerate repeated delivery.
use crate::{
    config::Invalid,
    db::{Database, DbFailure, RestaurantTx},
    http::{LOCATION, OPERATIONAL, Slot, utc_now},
};
use std::{
    collections::HashMap,
    pin::Pin,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::task::JoinSet;
use uuid::Uuid;

mod store;
pub use store::{WriteError, enqueue};

#[derive(Clone, Copy)]
pub struct Settings {
    pub wake: Duration,
    pub window: Duration,
    pub claim: Duration,
    pub max_attempts: i32,
    pub retry: Duration,
    pub stalled: Duration,
    pub run_limit: Duration,
    pub pass_limit: Duration,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wake: Duration::from_secs(1),
            window: Duration::from_secs(300),
            claim: Duration::from_secs(60),
            max_attempts: 5,
            retry: Duration::from_secs(30),
            stalled: Duration::from_secs(300),
            run_limit: Duration::from_secs(30),
            pass_limit: Duration::from_secs(30),
        }
    }
}

pub struct Job {
    pub id: Uuid,
    pub restaurant_id: Uuid,
    pub location_id: Uuid,
    pub subject_kind: String,
    pub subject_id: Uuid,
    pub handle: Handle,
}

// Keep the trusted scope independent of any fields a handler can change.
pub struct Handle {
    limit: Duration,
    db: Database,
    restaurant: Uuid,
    location: Uuid,
}
impl Handle {
    pub async fn begin(&mut self) -> Result<RestaurantTx, DbFailure> {
        self.db
            .job_transaction(self.restaurant, self.location, self.limit)
            .await
    }
}

#[derive(Debug)]
pub enum Failure {
    Code(&'static str),
    Database(DbFailure),
}
impl From<DbFailure> for Failure {
    fn from(value: DbFailure) -> Self {
        Self::Database(value)
    }
}

fn valid(code: &str) -> bool {
    code.len() <= 40
        && code.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && code
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

type Run = Pin<Box<dyn Future<Output = Result<(), Failure>> + Send>>;
type Handler = Box<dyn Fn(Job) -> Run + Send + Sync>;

#[derive(Default)]
pub struct Registry(HashMap<String, Handler>);
impl Registry {
    pub fn register<F: Future<Output = Result<(), Failure>> + Send + 'static>(
        &mut self,
        kind: &str,
        run: impl Fn(Job) -> F + Send + Sync + 'static,
    ) -> Result<(), Invalid> {
        if !valid(kind) || self.0.contains_key(kind) {
            return Err(Invalid("job kind"));
        }
        self.0
            .insert(kind.into(), Box::new(move |job| Box::pin(run(job))));
        Ok(())
    }
}

pub(crate) struct Due {
    pub job_id: Uuid,
    pub restaurant_id: Uuid,
    pub kind: String,
}

struct Claim {
    id: Uuid,
    attempt: i32,
    limit: i32,
    location: Uuid,
    subject_kind: String,
    subject_id: Uuid,
}

struct Problem {
    kind: &'static str,
    detail: String,
}
impl Problem {
    fn note(&self) -> String {
        match self.kind {
            "unavailable" if self.detail == "timeout_setting" => "unavailable:none".to_owned(),
            "error" | "database" | "unavailable" => format!("{}:{}", self.kind, self.detail),
            other => other.to_owned(),
        }
    }
    fn report(&self, due: &Due, attempt: i32, terminal: bool) {
        macro_rules! emit {
            ($level:expr,$label:literal) => {
                tracing::event!(target: OPERATIONAL, $level, time = %utc_now(), level = $label,
                    event = "job_failed", job_id = %due.job_id, job_kind = %due.kind,
                    attempt, kind = self.kind, detail = %self.detail, "final" = terminal)
            }
        }
        if self.kind == "unavailable" {
            emit!(tracing::Level::WARN, "warn");
        } else {
            emit!(tracing::Level::ERROR, "error");
        }
    }
}

#[derive(Clone, Copy)]
struct Pass {
    start: Instant,
    from_loop: bool,
}

pub struct Runner {
    stop: tokio::sync::watch::Sender<bool>,
    db: Database,
    settings: Settings,
    kinds: Registry,
    pass: tokio::sync::Mutex<()>,
    wake: Mutex<Instant>,
    call: Mutex<Option<Instant>>,
}

impl Runner {
    pub fn new(db: Database, settings: Settings, kinds: Registry) -> Result<Arc<Self>, Invalid> {
        if settings.run_limit >= settings.claim {
            return Err(Invalid("job run limit"));
        }
        Ok(Arc::new(Self {
            db,
            stop: tokio::sync::watch::channel(false).0,
            settings,
            kinds,
            pass: Default::default(),
            wake: Mutex::new(Instant::now()),
            call: Mutex::new(None),
        }))
    }

    pub(crate) fn stalled(&self) -> bool {
        self.wake.lock().unwrap().elapsed() >= self.settings.stalled
    }

    pub(crate) fn registered(&self, kind: &str) -> bool {
        self.kinds.0.contains_key(kind)
    }
    pub(crate) fn stop(&self) {
        self.stop.send_replace(true);
    }
    pub(crate) fn signal(&self) -> tokio::sync::watch::Receiver<bool> {
        self.stop.subscribe()
    }
    pub(crate) async fn stopped(&self) {
        let _ = self.stop.subscribe().wait_for(|stop| *stop).await;
    }
    pub(crate) fn stopping(&self) -> bool {
        *self.stop.borrow()
    }
    pub fn start(self: &Arc<Self>) -> tokio::task::JoinHandle<()> {
        let runner = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _=runner.stopped()=>break,
                    _=tokio::time::sleep(runner.settings.wake)=>{}
                }
                let _ = runner.pass(true).await;
            }
        })
    }

    pub(crate) async fn tick(self: &Arc<Self>) -> Result<(), DbFailure> {
        *self.call.lock().unwrap() = Some(Instant::now());
        self.pass(false).await
    }

    async fn find(&self) -> Result<Vec<Due>, DbFailure> {
        if self.kinds.0.is_empty() {
            return Ok(vec![]);
        }
        self.db
            .due_jobs(&self.kinds.0.keys().cloned().collect::<Vec<_>>())
            .await
    }

    fn may_start(&self, pass: Pass) -> bool {
        !self.stopping()
            && pass.start.elapsed() < self.settings.pass_limit
            && (!pass.from_loop
                || self
                    .call
                    .lock()
                    .unwrap()
                    .is_some_and(|t| t.elapsed() < self.settings.window))
    }

    async fn pass(self: &Arc<Self>, from_loop: bool) -> Result<(), DbFailure> {
        let Ok(_guard) = self.pass.try_lock() else {
            return Ok(());
        };
        let pass = Pass {
            start: Instant::now(),
            from_loop,
        };
        if from_loop {
            *self.wake.lock().unwrap() = pass.start;
        }
        if !self.may_start(pass) {
            return Ok(());
        }
        let due =
            tokio::select! {biased; _=self.stopped()=>return Ok(()), result=self.find()=>result?};
        for due in due {
            if !self.may_start(pass) {
                break;
            }
            if from_loop {
                *self.wake.lock().unwrap() = Instant::now();
            }
            self.process(due, pass).await?;
        }
        Ok(())
    }

    async fn process(self: &Arc<Self>, due: Due, pass: Pass) -> Result<(), DbFailure> {
        let claim = tokio::select! {biased; _=self.stopped()=>return Ok(()),result=self.claim(&due,pass)=>result?};
        let Some(claim) = claim else {
            return Ok(());
        };
        // Commit starts the job. A deadline crossed during commit stops the next claim.
        if self.stopping() {
            return Ok(());
        }
        let problem = self.run(&due, &claim).await.err();
        if self.stopping() {
            return Ok(());
        }
        let recorded = tokio::select! {biased; _=self.stopped()=>return Ok(()),result=self.record(&due,&claim,problem.as_ref())=>result};
        if let Some(problem) = problem {
            problem.report(
                &due,
                claim.attempt,
                claim.attempt == claim.limit && matches!(recorded, Ok(true)),
            );
        }
        recorded.map(|_| ())
    }

    async fn run(self: &Arc<Self>, due: &Due, claim: &Claim) -> Result<(), Problem> {
        let job = Job {
            id: due.job_id,
            restaurant_id: due.restaurant_id,
            location_id: claim.location,
            subject_kind: claim.subject_kind.clone(),
            subject_id: claim.subject_id,
            handle: Handle {
                limit: self.settings.run_limit,
                db: self.db.clone(),
                restaurant: due.restaurant_id,
                location: claim.location,
            },
        };
        let slot = Slot::default();
        let runner = self.clone();
        let kind = due.kind.clone();
        // Include construction of the handler future inside the panic boundary.
        let mut tasks = JoinSet::new();
        tasks.spawn(LOCATION.scope(
            slot.clone(),
            async move { runner.kinds.0[&kind](job).await },
        ));
        let (kind, detail) = match tokio::select! {
            biased;
            _=self.stopped()=>{tasks.shutdown().await;return Ok(())},
            result=tokio::time::timeout(self.settings.run_limit, tasks.join_next())=>result,
        } {
            Err(_) => {
                // Abort and join. A non-yielding handler must keep the pass locked.
                tasks.shutdown().await;
                ("timeout", "none".into())
            }
            Ok(Some(Ok(result))) => match result {
                Ok(()) => return Ok(()),
                Err(Failure::Code(code)) => {
                    ("error", if valid(code) { code } else { "none" }.to_owned())
                }
                Err(Failure::Database(e)) => (
                    if e.unavailable() {
                        "unavailable"
                    } else {
                        "database"
                    },
                    e.detail().to_owned(),
                ),
            },
            _ => (
                "panic",
                slot.get().cloned().unwrap_or_else(|| "none".into()),
            ),
        };
        Err(Problem { kind, detail })
    }
}

#[cfg(test)]
mod tests;
