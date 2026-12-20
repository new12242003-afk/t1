//! HTTP API of the personnel system. Its only client is the Next.js server.

pub mod admin_sql;
mod auth;
mod config;
mod dashboard;
mod error;
mod exports;
mod extract;
mod org;
mod rate_limit;
mod request;
mod staff;

use std::{sync::Arc, time::Duration};

use axum::{
    Router,
    extract::{DefaultBodyLimit, State},
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use store::Database;
use tokio::sync::Semaphore;

pub use config::{Config, ConfigError};
pub use error::ApiError;

use auth::Passwords;
use rate_limit::RateLimit;

/// Requests carry small JSON documents only; file upload will get its own limit.
const MAX_BODY_BYTES: usize = 64 * 1024;
/// Building a file holds all its rows in memory.
const PARALLEL_EXPORTS: usize = 2;

/// Shared by all requests. Cloning it is cheap.
#[derive(Debug, Clone)]
pub struct AppState {
    database: Database,
    passwords: Passwords,
    sign_in_limit: Arc<RateLimit>,
    password_limit: Arc<RateLimit>,
    export_limit: Arc<RateLimit>,
    export_slots: Arc<Semaphore>,
}

impl AppState {
    /// Prepares the state around a database.
    ///
    /// # Errors
    /// Returns an error when the system cannot hash passwords.
    pub fn new(database: Database) -> Result<Self, ApiError> {
        let minute = Duration::from_secs(60);
        Ok(Self {
            database,
            passwords: Passwords::new()?,
            sign_in_limit: Arc::new(RateLimit::new(20, minute)),
            password_limit: Arc::new(RateLimit::new(5, minute)),
            export_limit: Arc::new(RateLimit::new(10, minute * 60)),
            export_slots: Arc::new(Semaphore::new(PARALLEL_EXPORTS)),
        })
    }
}

/// All routes of the API.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/auth/me", get(auth::me))
        .route("/auth/password", post(auth::change_password))
        .route("/hospitals/{hospital_id}/dashboard", get(dashboard::show))
        .route("/hospitals/{hospital_id}/unit-types", get(org::list_unit_types))
        .route("/hospitals/{hospital_id}/org-units/tree", get(org::list_units))
        .route("/hospitals/{hospital_id}/staff-types", get(staff::list_staff_types))
        .route("/hospitals/{hospital_id}/professional-types", get(staff::list_professions))
        .route("/hospitals/{hospital_id}/staff", get(staff::list))
        .route("/hospitals/{hospital_id}/exports", post(exports::create))
        .route("/org-units/{unit_id}", get(org::show_unit))
        .route("/staff/{staff_id}", get(staff::show));
    Router::new()
        .nest("/api/v1", api)
        .route("/health/live", get(|| async { StatusCode::NO_CONTENT }))
        .route("/health/ready", get(ready))
        .fallback(|| async { ApiError::NotFound })
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(middleware::from_fn(request::track))
        .with_state(state)
}

async fn ready(State(state): State<AppState>) -> Result<StatusCode, ApiError> {
    state.database.ping().await?;
    Ok(StatusCode::NO_CONTENT)
}
