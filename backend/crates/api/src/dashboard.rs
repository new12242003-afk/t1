use axum::extract::State;
use domain::Permission;
use serde::Deserialize;
use store::dashboard::Dashboard;
use uuid::Uuid;

use crate::{
    ApiError, AppState,
    auth::CurrentUser,
    extract::{Path, Query},
};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DashboardQuery {
    group_by_unit_type_id: Option<Uuid>,
}

pub(crate) async fn show(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
    Query(query): Query<DashboardQuery>,
) -> Result<axum::Json<Dashboard>, ApiError> {
    current.require(Permission::DashboardRead)?;
    let mut tx = current.begin(&state).await?;
    let dashboard = store::dashboard::load(&mut tx, hospital_id, query.group_by_unit_type_id).await?;
    tx.commit().await?;
    Ok(axum::Json(dashboard))
}
