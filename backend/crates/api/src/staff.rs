use axum::extract::State;
use domain::Permission;
use serde::{Deserialize, Serialize};
use store::staff::{self, Choice, Filters, ListItem, Profession, Profile, Status};
use uuid::Uuid;

use crate::{
    ApiError, AppState,
    auth::CurrentUser,
    extract::{Path, Query},
};

const DEFAULT_LIMIT: u8 = 25;
const MAX_LIMIT: u8 = 100;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ListQuery {
    #[serde(default)]
    q: String,
    unit_id: Option<Uuid>,
    staff_type_id: Option<Uuid>,
    professional_type_id: Option<Profession>,
    status: Option<Status>,
    cursor: Option<Uuid>,
    limit: Option<u8>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ListResponse {
    data: Vec<ListItem>,
    page: PageInfo,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    total: i64,
    next_cursor: Option<Uuid>,
}

pub(crate) async fn list(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
    Query(query): Query<ListQuery>,
) -> Result<axum::Json<ListResponse>, ApiError> {
    current.require(Permission::StaffDirectoryRead)?;
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let filters = Filters {
        q: query.q,
        unit_id: query.unit_id,
        staff_type_id: query.staff_type_id,
        professional_type_id: query.professional_type_id,
        status: query.status,
    };
    let mut tx = current.begin(&state).await?;
    let page = staff::list(&mut tx, hospital_id, &filters, query.cursor, limit).await?;
    tx.commit().await?;
    Ok(axum::Json(ListResponse { data: page.data, page: PageInfo { total: page.total, next_cursor: page.next_cursor } }))
}

pub(crate) async fn show(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(staff_id): Path<Uuid>,
) -> Result<axum::Json<Profile>, ApiError> {
    let is_self = current.user.staff_id == Some(staff_id);
    if !is_self {
        current.require(Permission::StaffDirectoryRead)?;
    }
    let mut tx = current.begin(&state).await?;
    let (person, contacts) = staff::find(&mut tx, staff_id).await?.ok_or(ApiError::NotFound)?;
    let professional = if is_self || current.has(Permission::StaffProfessionalRead) {
        Some(staff::find_professional(&mut tx, staff_id).await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok(axum::Json(Profile { person, contacts, professional }))
}

pub(crate) async fn list_staff_types(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
) -> Result<axum::Json<Vec<Choice>>, ApiError> {
    let mut tx = current.begin(&state).await?;
    let choices = staff::list_staff_types(&mut tx, hospital_id).await?;
    tx.commit().await?;
    Ok(axum::Json(choices))
}

pub(crate) async fn list_professions(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
) -> Result<axum::Json<Vec<Choice>>, ApiError> {
    let mut tx = current.begin(&state).await?;
    let choices = staff::list_professions(&mut tx, hospital_id).await?;
    tx.commit().await?;
    Ok(axum::Json(choices))
}
