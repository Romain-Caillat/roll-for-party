use std::env;

pub struct Config {
    pub database_url: String,
    /// Address the server listens on. Production keeps loopback: the
    /// `X-NB-*` headers are only trusted because nothing but Caddy can
    /// reach the server ([NetBird sign-in](../../docs/platform/server/netbird-sign-in.md)).
    pub bind: String,
    pub port: u16,
    pub allowed_origins: Vec<String>,
    /// Built front served next to `/api`, when set.
    pub front_dir: Option<String>,
    /// Development only: identity used when a request carries no
    /// `X-NB-User`, written `email|Name`.
    pub dev_identity: Option<(String, String)>,
}

impl Config {
    /// Read the server configuration from the environment. `.env.example`
    /// at the repository root lists every variable.
    ///
    /// # Errors
    ///
    /// Fails when `DATABASE_URL` is missing or `PORT` is not a valid u16.
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let database_url =
            env::var("DATABASE_URL").map_err(|_| "DATABASE_URL must be set (see .env.example)")?;
        let port_str = env::var("PORT").unwrap_or_else(|_| "4433".to_string());
        let port: u16 = port_str
            .parse()
            .map_err(|_| format!("Invalid PORT value: '{port_str}', must be a valid u16"))?;
        let allowed_origins = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| {
                "http://localhost:4434,http://127.0.0.1:4434,tauri://localhost".to_string()
            })
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let dev_identity = env::var("DEV_IDENTITY")
            .ok()
            .filter(|v| !v.is_empty())
            .and_then(|v| {
                let (email, name) = v.split_once('|')?;
                Some((email.trim().to_string(), name.trim().to_string()))
            });
        Ok(Self {
            database_url,
            bind: env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port,
            allowed_origins,
            front_dir: env::var("FRONT_DIR").ok().filter(|v| !v.is_empty()),
            dev_identity,
        })
    }
}
