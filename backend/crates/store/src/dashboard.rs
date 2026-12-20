//! Head counts for the dashboard.

use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{Tx, org};

const TOP_UNITS: i64 = 10;
const MAX_GROUPS: i64 = 200;

/// Active staff in one group. `id` is empty for staff without a value, such as no licensed profession.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct GroupCount {
    pub id: Option<Uuid>,
    pub label: Option<String>,
    pub value: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub total: i64,
    pub active: i64,
    pub inactive: i64,
    pub unit_count: i64,
    /// Unit types the counts can be grouped by.
    pub dimensions: Vec<org::UnitType>,
    pub dimension_id: Option<Uuid>,
    pub by_dimension: Vec<GroupCount>,
    pub by_profession: Vec<GroupCount>,
    pub by_staff_type: Vec<GroupCount>,
    pub top_units: Vec<GroupCount>,
}

/// Counts the staff the caller may see, grouped by `dimension_id` or else by the first dimension.
///
/// # Errors
/// Returns a database error.
pub async fn load(tx: &mut Tx, hospital_id: Uuid, dimension_id: Option<Uuid>) -> Result<Dashboard, sqlx::Error> {
    let (total, active, unit_count): (i64, i64, i64) = sqlx::query_as(
        "select count(*), count(*) filter (where status = 'active'),
                (select count(*) from app.organizational_units where hospital_id = $1 and status = 'active')
         from app.staff where hospital_id = $1",
    )
    .bind(hospital_id)
    .fetch_one(&mut **tx)
    .await?;

    let mut dimensions = org::list_unit_types(tx, hospital_id).await?;
    dimensions.retain(|unit_type| unit_type.is_filter_dimension);
    let dimension_id =
        dimensions.iter().find(|unit_type| Some(unit_type.id) == dimension_id).or(dimensions.first()).map(|unit_type| unit_type.id);

    let by_dimension = sqlx::query_as(
        "select u.id, u.name_th as label, count(distinct s.id) as value
         from app.staff s
         join app.organizational_unit_paths p on p.descendant_unit_id = s.current_unit_id
         join app.organizational_units u on u.id = p.ancestor_unit_id and u.unit_type_id = $2
         where s.hospital_id = $1 and s.status = 'active'
         group by u.id, u.name_th order by value desc, label limit $3",
    )
    .bind(hospital_id)
    .bind(dimension_id)
    .bind(MAX_GROUPS)
    .fetch_all(&mut **tx)
    .await?;
    let by_profession = sqlx::query_as(
        "select t.id, t.name_th as label, count(*) as value
         from app.staff s left join app.professional_types t on t.id = s.professional_type_id
         where s.hospital_id = $1 and s.status = 'active'
         group by t.id, t.name_th order by value desc, label limit $2",
    )
    .bind(hospital_id)
    .bind(MAX_GROUPS)
    .fetch_all(&mut **tx)
    .await?;
    let by_staff_type = sqlx::query_as(
        "select t.id, t.name_th as label, count(*) as value
         from app.staff s join app.staff_types t on t.id = s.current_staff_type_id
         where s.hospital_id = $1 and s.status = 'active'
         group by t.id, t.name_th order by value desc, label limit $2",
    )
    .bind(hospital_id)
    .bind(MAX_GROUPS)
    .fetch_all(&mut **tx)
    .await?;
    let top_units = sqlx::query_as(
        "select u.id, u.name_th as label, count(*) as value
         from app.staff s join app.organizational_units u on u.id = s.current_unit_id
         where s.hospital_id = $1 and s.status = 'active'
         group by u.id, u.name_th order by value desc, label limit $2",
    )
    .bind(hospital_id)
    .bind(TOP_UNITS)
    .fetch_all(&mut **tx)
    .await?;

    Ok(Dashboard {
        total,
        active,
        inactive: total - active,
        unit_count,
        dimensions,
        dimension_id,
        by_dimension,
        by_profession,
        by_staff_type,
        top_units,
    })
}
