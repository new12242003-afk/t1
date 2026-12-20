use std::{env, net::SocketAddr};

/// Settings read from the environment.
pub struct Config {
    pub database_url: String,
    pub bind: SocketAddr,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // The URL holds the database password.
        f.debug_struct("Config").field("bind", &self.bind).finish_non_exhaustive()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("DATABASE_URL is not set; run `npm run db:setup` first")]
    MissingDatabaseUrl,
    #[error("API_BIND is not an address such as 127.0.0.1:8080")]
    InvalidBind(#[from] std::net::AddrParseError),
}

impl Config {
    /// Reads `DATABASE_URL` and the optional `API_BIND`.
    ///
    /// # Errors
    /// Returns an error when a value is missing or malformed.
    pub fn from_env() -> Result<Self, ConfigError> {
        let database_url = env::var("DATABASE_URL").map_err(|_| ConfigError::MissingDatabaseUrl)?;
        let bind = env::var("API_BIND").as_deref().unwrap_or("127.0.0.1:8080").parse()?;
        Ok(Self { database_url, bind })
    }
}
