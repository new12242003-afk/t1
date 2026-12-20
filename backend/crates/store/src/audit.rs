//! Events that are not row changes. Row changes are logged by triggers.

use serde_json::Value;
use uuid::Uuid;

use crate::Tx;

/// Writes one event; the database takes the actor from the transaction, not from the caller.
///
/// # Errors
/// Returns a database error.
pub async fn record(
    tx: &mut Tx,
    action: &'static str,
    entity_type: &'static str,
    entity_id: Option<Uuid>,
    hospital_id: Option<Uuid>,
    context: Value,
) -> Result<(), sqlx::Error> {
    sqlx::query("select audit.record_event($1, $2, $3, $4, $5)")
        .bind(action)
        .bind(entity_type)
        .bind(entity_id)
        .bind(hospital_id)
        .bind(context)
        .execute(&mut **tx)
        .await
        .map(|_| ())
}
