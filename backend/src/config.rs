use sqlx::postgres::PgConnectOptions;
use std::{
    env,
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

#[derive(Debug, thiserror::Error)]
#[error("Missing or invalid setting: {0}")]
pub struct Invalid(pub &'static str);

pub struct Config {
    pub database: PgConnectOptions,
    pub port: u16,
    pub pool_max: u32,
    pub acquire_timeout: Duration,
    pub health_timeout: Duration,
    pub log_level: tracing::Level,
}

impl Config {
    pub fn load() -> Result<Self, Invalid> {
        Self::parse(|name| match env::var(name) {
            Ok(v) => Ok(Some(v)),
            Err(env::VarError::NotPresent) => Ok(None),
            Err(_) => Err(Invalid(name)),
        })
    }
    pub fn parse(
        get: impl Fn(&'static str) -> Result<Option<String>, Invalid>,
    ) -> Result<Self, Invalid> {
        if get("APP_ENV")?.as_deref() != Some("local") {
            return Err(Invalid("APP_ENV"));
        }
        let url = get("DATABASE_URL")?.ok_or(Invalid("DATABASE_URL"))?;
        if !url.starts_with("postgres://") && !url.starts_with("postgresql://") {
            return Err(Invalid("DATABASE_URL"));
        }
        let database = url
            .parse::<PgConnectOptions>()
            .map_err(|_| Invalid("DATABASE_URL"))?;
        if database.get_username() != "ls_app"
            || !matches!(database.get_host(), "127.0.0.1" | "localhost" | "::1")
            || database.get_socket().is_some()
        {
            return Err(Invalid("DATABASE_URL"));
        }
        let number = |name, default, max| {
            let n = match get(name)? {
                Some(s) => s.parse::<u64>().map_err(|_| Invalid(name))?,
                None => default,
            };
            if n == 0 || n > max {
                Err(Invalid(name))
            } else {
                Ok(n)
            }
        };
        Ok(Self {
            database,
            port: number("PORT", 8080, u16::MAX.into())? as u16,
            pool_max: number("DB_POOL_MAX", 10, 10)? as u32,
            acquire_timeout: Duration::from_millis(number(
                "DB_ACQUIRE_TIMEOUT_MS",
                3000,
                u32::MAX.into(),
            )?),
            health_timeout: Duration::from_millis(number(
                "HEALTH_TIMEOUT_MS",
                2000,
                u32::MAX.into(),
            )?),
            log_level: get("LOG_LEVEL")?
                .as_deref()
                .unwrap_or("info")
                .parse()
                .map_err(|_| Invalid("LOG_LEVEL"))?,
        })
    }
    pub fn address(&self) -> SocketAddr {
        (Ipv4Addr::LOCALHOST, self.port).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings() {
        let parse = |app: Option<&str>, db: Option<&str>, max: Option<&str>| {
            Config::parse(|k| {
                Ok(match k {
                    "APP_ENV" => app,
                    "DATABASE_URL" => db,
                    "DB_POOL_MAX" => max,
                    _ => None,
                }
                .map(str::to_owned))
            })
        };
        let url = Some("postgres://ls_app@127.0.0.1/example");
        for app in [None, Some(""), Some("unknown")] {
            assert_eq!(parse(app, url, None).err().unwrap().0, "APP_ENV");
        }
        for db in [
            None,
            Some(""),
            Some("invalid"),
            Some("postgres://other@127.0.0.1/example"),
            Some("postgres://ls_app@db.example.invalid/example"),
            Some("postgres://ls_app@127.0.0.1/example?host=/tmp"),
        ] {
            assert_eq!(
                parse(Some("local"), db, None).err().unwrap().0,
                "DATABASE_URL"
            );
        }
        assert_eq!(
            parse(Some("local"), url, Some("11")).err().unwrap().0,
            "DB_POOL_MAX"
        );
        let c = parse(Some("local"), url, None).unwrap();
        assert_eq!(
            (
                c.port,
                c.pool_max,
                c.acquire_timeout.as_millis(),
                c.health_timeout.as_millis(),
                c.log_level
            ),
            (8080, 10, 3000, 2000, tracing::Level::INFO)
        );
    }
}
