use axum::extract::State;
use domain::Permission;
use store::org::{self, UnitDetail, UnitNode, UnitType};
use uuid::Uuid;

use crate::{ApiError, AppState, auth::CurrentUser, extract::Path};

pub(crate) async fn list_unit_types(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
) -> Result<axum::Json<Vec<UnitType>>, ApiError> {
    current.require(Permission::OrgRead)?;
    let mut tx = current.begin(&state).await?;
    let types = org::list_unit_types(&mut tx, hospital_id).await?;
    tx.commit().await?;
    Ok(axum::Json(types))
}

pub(crate) async fn list_units(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
) -> Result<axum::Json<Vec<UnitNode>>, ApiError> {
    current.require(Permission::OrgRead)?;
    let mut tx = current.begin(&state).await?;
    let units = org::list_units(&mut tx, hospital_id).await?;
    tx.commit().await?;
    Ok(axum::Json(units))
}

pub(crate) async fn show_unit(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(unit_id): Path<Uuid>,
) -> Result<axum::Json<UnitDetail>, ApiError> {
    current.require(Permission::OrgRead)?;
    let mut tx = current.begin(&state).await?;
    let unit = org::find_unit(&mut tx, unit_id).await?.ok_or(ApiError::NotFound)?;
    tx.commit().await?;
    Ok(axum::Json(unit))
}
