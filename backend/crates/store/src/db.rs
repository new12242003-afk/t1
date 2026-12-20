use std::{net::IpAddr, time::Duration};

use sqlx::{
    PgPool, Postgres, Transaction,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use uuid::Uuid;

/// Upper bound of open connections. A hosted Supabase project allows 60 in total.
const MAX_CONNECTIONS: u32 = 10;

pub type Tx = Transaction<'static, Postgres>;

/// The database role a transaction runs as. The login role itself has no privileges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatabaseRole {
    /// Sign-in and session checks; cannot read personnel data.
    Auth,
    /// Requests of a signed-in user, limited by row level security.
    User,
}

impl DatabaseRole {
    fn name(self) -> &'static str {
        match self {
            Self::Auth => "app_auth",
            Self::User => "app_user",
        }
    }
}

/// Who is asking. Policies and the audit log read these values inside the database.
#[derive(Debug, Clone, Default)]
pub struct RequestContext {
    pub request_id: Uuid,
    pub user_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub ip: Option<IpAddr>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    /// Prepares a pool without connecting yet, so the API can start before the database.
    ///
    /// # Errors
    /// Returns an error when the URL is not a valid PostgreSQL URL.
    pub fn connect_lazy(url: &str) -> Result<Self, sqlx::Error> {
        let options: PgConnectOptions = url.parse()?;
        let pool = PgPoolOptions::new()
            .max_connections(MAX_CONNECTIONS)
            .acquire_timeout(Duration::from_secs(5))
            .idle_timeout(Duration::from_secs(300))
            .connect_lazy_with(options.application_name("personnel-api"));
        Ok(Self { pool })
    }

    /// Opens a transaction that acts as `role` on behalf of the caller in `context`.
    ///
    /// # Errors
    /// Returns an error when no connection is available or the role cannot be set.
    pub async fn begin(&self, role: DatabaseRole, context: &RequestContext) -> Result<Tx, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        // `true` limits every setting to this transaction, so a pooled connection carries nothing over.
        sqlx::query(
            "select set_config('role', $1, true), set_config('app.user_id', $2, true), set_config('app.session_id', $3, true),
                    set_config('app.request_id', $4, true), set_config('app.ip', $5, true), set_config('app.user_agent', $6, true)",
        )
        .bind(role.name())
        .bind(text(context.user_id))
        .bind(text(context.session_id))
        .bind(context.request_id.to_string())
        .bind(text(context.ip))
        .bind(context.user_agent.as_deref().unwrap_or_default())
        .execute(&mut *tx)
        .await?;
        Ok(tx)
    }

    /// Checks that the database answers.
    ///
    /// # Errors
    /// Returns an error when it does not.
    pub async fn ping(&self) -> Result<(), sqlx::Error> {
        sqlx::query("select 1").execute(&self.pool).await.map(|_| ())
    }
}

fn text(value: Option<impl ToString>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}
