//! All SQL of the personnel system. Nothing outside this crate talks to the database.
//!
//! Every query runs in a transaction opened by [`Database::begin`], which picks the database
//! role and the acting user. Row level security then decides which rows exist for that user.

pub mod accounts;
pub mod audit;
pub mod dashboard;
mod db;
pub mod org;
pub mod staff;

pub use db::{Database, DatabaseRole, RequestContext, Tx};
pub use sqlx::Error;
