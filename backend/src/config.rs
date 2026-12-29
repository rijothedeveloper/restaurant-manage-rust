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
    pub cors_allowed_origins: Vec<String>,
    pub frontend_dir: std::path::PathBuf,
    pub database: PgConnectOptions,
    pub port: u16,
    pub pool_max: u32,
    pub acquire_timeout: Duration,
    pub health_timeout: Duration,
    pub public_rate_limit_requests: u32,
    pub public_rate_limit_window: Duration,
    pub rate_limit_max_addresses: usize,
    pub log_level: tracing::Level,
}

// Selected by the executable, never by an environment setting.
pub enum OriginRule {
    Loopback,
    Development,
}

impl Config {
    pub fn load() -> Result<Self, Invalid> {
        Self::load_for(OriginRule::Loopback)
    }
    pub(crate) fn load_for(rule: OriginRule) -> Result<Self, Invalid> {
        Self::parse_for(rule, |name| match env::var(name) {
            Ok(v) => Ok(Some(v)),
            Err(env::VarError::NotPresent) => Ok(None),
            Err(_) => Err(Invalid(name)),
        })
    }
    pub fn parse(
        get: impl Fn(&'static str) -> Result<Option<String>, Invalid>,
    ) -> Result<Self, Invalid> {
        Self::parse_for(OriginRule::Loopback, get)
    }
    fn parse_for(
        rule: OriginRule,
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
        let origins = get("CORS_ALLOWED_ORIGINS")?.unwrap_or_default();
        let mut cors_allowed_origins = Vec::new();
        let (prefix, default_port) = match rule {
            OriginRule::Loopback => ("http://127.0.0.1:", 80),
            OriginRule::Development => ("https://order.logicshades.test:", 443),
        };
        if !origins.is_empty() {
            for origin in origins.split(',') {
                let port = origin
                    .strip_prefix(prefix)
                    .and_then(|s| s.parse::<u16>().ok())
                    .ok_or(Invalid("CORS_ALLOWED_ORIGINS"))?;
                // Browsers omit the default port, but local entries require an explicit port.
                if port == 0 || port == default_port || origin != format!("{prefix}{port}") {
                    return Err(Invalid("CORS_ALLOWED_ORIGINS"));
                }
                cors_allowed_origins.push(origin.to_owned());
            }
        }
        Ok(Self {
            cors_allowed_origins,
            frontend_dir: get("FRONTEND_DIR")?
                .unwrap_or_else(|| "../frontend/dist".into())
                .into(),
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
            public_rate_limit_requests: number("PUBLIC_RATE_LIMIT_REQUESTS", 120, 100_000)? as u32,
            public_rate_limit_window: Duration::from_millis(number(
                "PUBLIC_RATE_LIMIT_WINDOW_MS",
                60_000,
                3_600_000,
            )?),
            rate_limit_max_addresses: number("RATE_LIMIT_MAX_ADDRESSES", 10_000, 1_000_000)?
                as usize,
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
    fn local_cors_origins() {
        let parse = |origins: Option<&str>| {
            Config::parse(|name| {
                Ok(match name {
                    "APP_ENV" => Some("local"),
                    "DATABASE_URL" => Some("postgres://ls_app@127.0.0.1/example"),
                    "CORS_ALLOWED_ORIGINS" => origins,
                    _ => None,
                }
                .map(str::to_owned))
            })
        };
        for empty in [None, Some("")] {
            assert!(parse(empty).unwrap().cors_allowed_origins.is_empty());
        }
        let pair = "http://127.0.0.1:1,http://127.0.0.1:65535";
        assert_eq!(
            parse(Some(pair)).unwrap().cors_allowed_origins.join(","),
            pair
        );
        for bad in [
            "*",
            "null",
            "http://127.0.0.1",
            "http://localhost:5173",
            "https://127.0.0.1:5173",
            "http://127.0.0.1:0",
            "http://127.0.0.1:80",
            "http://127.0.0.1:65536",
            "http://127.0.0.1:05173",
            "http://127.0.0.1:+5173",
            "http://127.0.0.1:5173/",
            "http://127.0.0.1:5173/path",
            "http://127.0.0.1:5173,",
            ",http://127.0.0.1:5173",
            " http://127.0.0.1:5173",
            "http://127.0.0.1:5173 ",
            "http://127.0.0.1:5173,*",
        ] {
            assert_eq!(parse(Some(bad)).err().unwrap().0, "CORS_ALLOWED_ORIGINS");
        }
    }

    #[test]
    fn default_frontend_directory() {
        let config = Config::parse(|name| {
            Ok(match name {
                "APP_ENV" => Some("local".into()),
                "DATABASE_URL" => Some("postgres://ls_app@127.0.0.1/example".into()),
                _ => None,
            })
        })
        .unwrap();
        assert!(config.frontend_dir == std::path::Path::new("../frontend/dist"));
    }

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

    #[test]
    fn limiter_settings() {
        for (name, max) in [
            ("PUBLIC_RATE_LIMIT_REQUESTS", 100000),
            ("PUBLIC_RATE_LIMIT_WINDOW_MS", 3600000),
            ("RATE_LIMIT_MAX_ADDRESSES", 1000000),
        ] {
            let parse = |v: Option<String>| {
                Config::parse(|k| {
                    Ok(match k {
                        "APP_ENV" => Some("local".into()),
                        "DATABASE_URL" => Some("postgres://ls_app@127.0.0.1/example".into()),
                        _ if k == name => v.clone(),
                        _ => None,
                    })
                })
            };
            let c = parse(None).unwrap();
            assert_eq!(
                (
                    c.public_rate_limit_requests,
                    c.public_rate_limit_window.as_millis(),
                    c.rate_limit_max_addresses
                ),
                (120, 60000, 10000)
            );
            for n in [1, max] {
                assert!(parse(Some(n.to_string())).is_ok())
            }
            for n in [0, max + 1] {
                assert_eq!(
                    parse(Some(n.to_string())).err().unwrap().to_string(),
                    format!("Missing or invalid setting: {name}")
                )
            }
        }
    }
}
