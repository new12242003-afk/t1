//! Organizational units of a hospital.

use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::Tx;

/// More units than any hospital has; keeps a faulty import from flooding the response.
const MAX_UNITS: i64 = 5_000;

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnitType {
    pub id: Uuid,
    pub name_th: String,
    pub is_filter_dimension: bool,
}

/// Unit types from the top of the hierarchy to the bottom.
///
/// # Errors
/// Returns a database error.
pub async fn list_unit_types(tx: &mut Tx, hospital_id: Uuid) -> Result<Vec<UnitType>, sqlx::Error> {
    sqlx::query_as(
        "select id, name_th, is_filter_dimension from app.unit_types
         where hospital_id = $1 and is_active order by display_order, name_th limit 100",
    )
    .bind(hospital_id)
    .fetch_all(&mut **tx)
    .await
}

/// One unit of the tree; the caller nests them by `parent_unit_id`.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnitNode {
    pub id: Uuid,
    pub parent_unit_id: Option<Uuid>,
    pub unit_type_id: Uuid,
    pub type_name: String,
    pub name_th: String,
    /// Active staff of the unit and everything below it.
    pub total_staff: i64,
}

/// Every active unit of a hospital with its head count.
///
/// # Errors
/// Returns a database error.
pub async fn list_units(tx: &mut Tx, hospital_id: Uuid) -> Result<Vec<UnitNode>, sqlx::Error> {
    sqlx::query_as(
        "with direct as materialized (
           select current_unit_id as unit_id, count(*) as people from app.staff
           where hospital_id = $1 and status = 'active' and current_unit_id is not null group by 1),
         total as (
           select p.ancestor_unit_id as unit_id, sum(d.people)::bigint as people
           from direct d join app.organizational_unit_paths p on p.descendant_unit_id = d.unit_id group by 1)
         select u.id, u.parent_unit_id, u.unit_type_id, t.name_th as type_name, u.name_th, coalesce(total.people, 0) as total_staff
         from app.organizational_units u
         join app.unit_types t on t.id = u.unit_type_id
         left join total on total.unit_id = u.id
         where u.hospital_id = $1 and u.status = 'active'
         order by u.sort_order, u.name_th limit $2",
    )
    .bind(hospital_id)
    .bind(MAX_UNITS)
    .fetch_all(&mut **tx)
    .await
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnitLink {
    pub id: Uuid,
    pub name_th: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct UnitHead {
    pub staff_id: Uuid,
    pub full_name: String,
    pub position_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitDetail {
    pub id: Uuid,
    pub code: Option<String>,
    pub name_th: String,
    pub type_name: String,
    /// Root first, the parent last.
    pub breadcrumb: Vec<UnitLink>,
    pub head: Option<UnitHead>,
    pub direct_staff: i64,
    pub total_staff: i64,
    pub children: Vec<UnitNode>,
}

#[derive(FromRow)]
struct UnitRow {
    id: Uuid,
    hospital_id: Uuid,
    code: Option<String>,
    name_th: String,
    type_name: String,
    direct_staff: i64,
}

/// One unit with its place in the hierarchy, or `None` when the caller may not see it.
///
/// # Errors
/// Returns a database error.
pub async fn find_unit(tx: &mut Tx, unit_id: Uuid) -> Result<Option<UnitDetail>, sqlx::Error> {
    let unit: Option<UnitRow> = sqlx::query_as(
        "select u.id, u.hospital_id, u.code, u.name_th, t.name_th as type_name,
                (select count(*) from app.staff s where s.current_unit_id = u.id and s.status = 'active') as direct_staff
         from app.organizational_units u join app.unit_types t on t.id = u.unit_type_id where u.id = $1",
    )
    .bind(unit_id)
    .fetch_optional(&mut **tx)
    .await?;
    let Some(unit) = unit else { return Ok(None) };

    let breadcrumb = sqlx::query_as(
        "select u.id, u.name_th from app.organizational_unit_paths p join app.organizational_units u on u.id = p.ancestor_unit_id
         where p.descendant_unit_id = $1 and p.depth > 0 order by p.depth desc",
    )
    .bind(unit_id)
    .fetch_all(&mut **tx)
    .await?;
    let head = sqlx::query_as("select staff_id, full_name, position_name from app.current_unit_heads($1) where unit_id = $2")
        .bind(unit.hospital_id)
        .bind(unit_id)
        .fetch_optional(&mut **tx)
        .await?;
    let units = list_units(tx, unit.hospital_id).await?;
    let total_staff = units.iter().find(|node| node.id == unit_id).map_or(0, |node| node.total_staff);
    let children = units.into_iter().filter(|node| node.parent_unit_id == Some(unit_id)).collect();

    Ok(Some(UnitDetail {
        id: unit.id,
        code: unit.code,
        name_th: unit.name_th,
        type_name: unit.type_name,
        breadcrumb,
        head,
        direct_staff: unit.direct_staff,
        total_staff,
        children,
    }))
}
