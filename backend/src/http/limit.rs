use crate::config::Config;
use axum::{
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub(super) struct Limit {
    requests: u32,
    window: Duration,
    capacity: usize,
    table: Mutex<Table>,
}

#[derive(Default)]
struct Table {
    counts: HashMap<IpAddr, (Instant, u32)>,
    next_pass: Option<Instant>,
    #[cfg(test)]
    passes: usize,
}

impl From<&Config> for Limit {
    fn from(c: &Config) -> Self {
        Self {
            requests: c.public_rate_limit_requests,
            window: c.public_rate_limit_window,
            capacity: c.rate_limit_max_addresses,
            table: Mutex::default(),
        }
    }
}

pub(super) struct Allowance {
    ip: IpAddr,
    end: Instant,
}
impl Limit {
    pub(super) fn confirmations(c: &Config) -> Self {
        Self {
            requests: c.confirmation_address_limit,
            window: c.confirmation_window,
            ..Self::from(c)
        }
    }
    // Transport loss leaves the result unknown. Only a definitive refusal refunds.
    pub(super) fn failed_commit(&self, ticket: Allowance, code: Option<&str>) {
        if let Some(code) = code
            && !code.starts_with("08")
            && !matches!(code, "57P01" | "57P02" | "57P03")
        {
            self.refund(ticket, Instant::now());
        }
    }
    pub(super) fn refund(&self, ticket: Allowance, now: Instant) {
        let mut table = self.table.lock().unwrap();
        if let Some((end, count)) = table.counts.get_mut(&ticket.ip)
            && *end == ticket.end
            && now < *end
        {
            *count -= 1;
            if *count == 0 {
                table.counts.remove(&ticket.ip);
                table.next_pass = None;
            }
        }
    }

    pub(super) fn sessions(c: &Config) -> Self {
        Self {
            requests: c.session_rate_limit_requests,
            window: c.session_rate_limit_window,
            ..Self::from(c)
        }
    }

    fn admit(&self, ip: IpAddr, clock: impl FnOnce() -> Instant) -> bool {
        self.take(ip, clock).is_some()
    }

    pub(super) fn take(&self, ip: IpAddr, clock: impl FnOnce() -> Instant) -> Option<Allowance> {
        let mut table = self.table.lock().unwrap();
        // Read the clock under the lock so arrivals cannot run out of order.
        let now = clock();
        if let Some((end, count)) = table.counts.get_mut(&ip) {
            if now >= *end {
                *end = now + self.window;
                *count = 0;
            }
            if *count >= self.requests {
                return None;
            }
            *count += 1;
            return Some(Allowance { ip, end: *end });
        }
        if table.counts.len() == self.capacity {
            if table.next_pass.is_some_and(|t| now < t) {
                return None;
            }
            #[cfg(test)]
            {
                table.passes += 1;
            }
            let mut earliest = None;
            table.counts.retain(|_, (end, _)| {
                if *end <= now {
                    return false;
                }
                earliest = Some(earliest.map_or(*end, |t: Instant| t.min(*end)));
                true
            });
            if table.counts.len() == self.capacity {
                table.next_pass = earliest;
                return None;
            }
            table.next_pass = None;
        }
        table.counts.insert(ip, (now + self.window, 1));
        Some(Allowance {
            ip,
            end: now + self.window,
        })
    }
}

pub(super) async fn check(
    State(limit): State<Arc<Limit>>,
    mut req: Request,
    next: Next,
) -> Response {
    if req
        .extensions()
        .get::<axum::extract::MatchedPath>()
        .is_some_and(|p| p.as_str() == super::sessions::CONFIRM)
    {
        req.extensions_mut().insert(tokio::time::Instant::now());
    }
    let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    if !limit.admit(addr.ip(), Instant::now) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    fn limit(capacity: usize) -> Limit {
        Limit {
            requests: 2,
            capacity,
            window: Duration::from_millis(10),
            table: Mutex::default(),
        }
    }
    fn ip(n: u8) -> IpAddr {
        [127, 0, 0, n].into()
    }

    #[test]
    fn confirmation_window_and_commit_outcomes() {
        let l = limit(1);
        let t = Instant::now();
        let first = l.take(ip(1), || t).unwrap();
        let next = l.take(ip(1), || t).unwrap();
        assert!(l.take(ip(1), || t).is_none());
        assert_eq!(l.table.lock().unwrap().counts[&ip(1)].1, 2);
        l.refund(first, t);
        assert_eq!(l.table.lock().unwrap().counts[&ip(1)].1, 1);
        let last = l.take(ip(1), || t).unwrap();
        l.refund(next, t + l.window);
        assert_eq!(l.table.lock().unwrap().counts[&ip(1)].1, 2);
        assert!(l.admit(ip(1), || t + l.window));
        l.refund(last, t + l.window);
        assert_eq!(l.table.lock().unwrap().counts[&ip(1)].1, 1);
        for code in [
            None,
            Some("08006"),
            Some("57P01"),
            Some("57P02"),
            Some("57P03"),
            Some("P0001"),
        ] {
            let mut table = limit(1);
            table.window = Duration::from_secs(600);
            let a = table.take(ip(1), Instant::now).unwrap();
            table.failed_commit(a, code);
            assert_eq!(table.admit(ip(2), Instant::now), code == Some("P0001"));
        }
    }
    #[test]
    fn window() {
        let t = Instant::now();
        let l = limit(3);
        let hit = |i, n| l.admit(ip(i), || t + Duration::from_millis(n));
        assert!(hit(1, 0) && hit(1, 1));
        assert!(!hit(1, 9));
        assert_eq!(l.table.lock().unwrap().counts[&ip(1)].1, 2);
        assert!(hit(2, 9) && hit(1, 10) && hit(1, 10));
        assert!(!hit(1, 10));
        assert_eq!(l.table.lock().unwrap().passes, 0);
    }

    #[test]
    fn removal() {
        let t = Instant::now();
        let l = limit(3);
        let hit = |i, n| l.admit(ip(i), || t + Duration::from_millis(n));
        assert!(hit(1, 0) && hit(2, 0) && hit(3, 3));
        assert!(!hit(4, 4) && !hit(5, 9));
        assert_eq!(l.table.lock().unwrap().passes, 1);
        assert!(hit(4, 10));
        let table = l.table.lock().unwrap();
        assert_eq!(table.passes, 2);
        assert_eq!(table.counts.len(), 2);
        assert_eq!(table.counts[&ip(3)].1, 1);
        assert_eq!(table.counts[&ip(4)].1, 1);
    }

    #[test]
    fn simultaneous_counts_and_removal() {
        let barrier = Barrier::new(8);
        for _ in 0..100 {
            let t = Instant::now();
            let single = limit(1);
            let full = limit(8);
            for i in 0..8 {
                assert!(full.admit(ip(i), || t))
            }
            std::thread::scope(|scope| {
                let jobs: Vec<_> = (0..8)
                    .map(|i| {
                        let (barrier, single, full) = (&barrier, &single, &full);
                        scope.spawn(move || {
                            barrier.wait();
                            let ok = single.admit(ip(1), || t);
                            barrier.wait();
                            assert!(full.admit(ip(i + 4), || t + full.window));
                            assert!(full.table.lock().unwrap().counts.len() <= 8);
                            usize::from(ok)
                        })
                    })
                    .collect();
                assert_eq!(
                    jobs.into_iter().map(|j| j.join().unwrap()).sum::<usize>(),
                    2
                );
            });
            let table = full.table.lock().unwrap();
            assert_eq!(table.passes, 1);
            assert_eq!(table.counts.len(), 8);
            for i in 4..12 {
                assert_eq!(table.counts[&ip(i)].1, 1)
            }
        }
    }
}
