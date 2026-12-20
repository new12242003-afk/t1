//! The staff directory, profiles and the rows behind an export.

use serde::{Deserialize, Serialize};
use sqlx::{Arguments, FromRow, postgres::PgArguments};
use time::Date;
use uuid::Uuid;

use crate::Tx;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Active,
    Inactive,
}

impl Status {
    fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }
}

/// Filter by profession: one of them, or `"none"` for staff without a licensed profession.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Profession {
    Unlicensed,
    Is(Uuid),
}

impl TryFrom<String> for Profession {
    type Error = uuid::Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value == "none" { Ok(Self::Unlicensed) } else { value.parse().map(Self::Is) }
    }
}

impl From<Profession> for String {
    fn from(value: Profession) -> Self {
        match value {
            Profession::Unlicensed => "none".to_owned(),
            Profession::Is(id) => id.to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct Filters {
    /// Words from the name, staff code or position, in any order.
    pub q: String,
    /// The unit and everything below it.
    pub unit_id: Option<Uuid>,
    pub staff_type_id: Option<Uuid>,
    pub professional_type_id: Option<Profession>,
    pub status: Option<Status>,
}

/// The condition shared by the list, its total and the export. Uses parameters 1 to 7.
macro_rules! matching_staff {
    () => {
        "s.hospital_id = $1
         and ($2::text is null or s.status = $2)
         and ($3::uuid is null or s.current_staff_type_id = $3)
         and ($4::uuid is null or s.professional_type_id = $4)
         and (not $5::boolean or s.professional_type_id is null)
         and ($6::uuid is null or s.current_unit_id in (
               select p.descendant_unit_id from app.organizational_unit_paths p where p.ancestor_unit_id = $6))
         and s.search_text like all (app.search_patterns($7::text))"
    };
}

fn filter_arguments(hospital_id: Uuid, filters: &Filters) -> Result<PgArguments, sqlx::Error> {
    let profession = match filters.professional_type_id {
        Some(Profession::Is(id)) => Some(id),
        Some(Profession::Unlicensed) | None => None,
    };
    let mut arguments = PgArguments::default();
    arguments.add(hospital_id).map_err(sqlx::Error::Encode)?;
    arguments.add(filters.status.map(Status::as_str)).map_err(sqlx::Error::Encode)?;
    arguments.add(filters.staff_type_id).map_err(sqlx::Error::Encode)?;
    arguments.add(profession).map_err(sqlx::Error::Encode)?;
    arguments.add(filters.professional_type_id == Some(Profession::Unlicensed)).map_err(sqlx::Error::Encode)?;
    arguments.add(filters.unit_id).map_err(sqlx::Error::Encode)?;
    arguments.add(filters.q.as_str()).map_err(sqlx::Error::Encode)?;
    Ok(arguments)
}

/// A directory entry. Position, unit and type are empty once a person has left.
#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ListItem {
    pub id: Uuid,
    pub staff_code: String,
    pub full_name: String,
    pub position_name: Option<String>,
    pub unit_id: Option<Uuid>,
    pub unit_name: Option<String>,
    pub staff_type_name: Option<String>,
    pub profession_name: Option<String>,
    pub status: String,
}

/// Columns of [`ListItem`], then `$extra`, and the joins they need.
macro_rules! select_staff {
    ($extra:literal) => {
        concat!(
            "select s.id, s.staff_code, concat_ws(' ', concat(s.name_prefix_th, s.first_name_th), s.last_name_th) as full_name,
                    position.name_th as position_name, s.current_unit_id as unit_id, unit.name_th as unit_name,
                    staff_type.name_th as staff_type_name, profession.name_th as profession_name, s.status",
            $extra,
            " from app.staff s
              left join app.positions position on position.id = s.current_position_id
              left join app.organizational_units unit on unit.id = s.current_unit_id
              left join app.staff_types staff_type on staff_type.id = s.current_staff_type_id
              left join app.professional_types profession on profession.id = s.professional_type_id"
        )
    };
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub data: Vec<ListItem>,
    pub total: i64,
    /// The last person of this page when there are more.
    pub next_cursor: Option<Uuid>,
}

/// One page of matching staff in name order, starting after the person `cursor`.
///
/// # Errors
/// Returns a database error.
pub async fn list(tx: &mut Tx, hospital_id: Uuid, filters: &Filters, cursor: Option<Uuid>, limit: u8) -> Result<Page, sqlx::Error> {
    let arguments = filter_arguments(hospital_id, filters)?;
    let total = sqlx::query_scalar_with(concat!("select count(*) from app.staff s where ", matching_staff!()), arguments)
        .fetch_one(&mut **tx)
        .await?;

    let arguments = filter_arguments(hospital_id, filters)?;
    // One extra row tells whether another page follows.
    let mut data: Vec<ListItem> = sqlx::query_as_with(
        concat!(
            select_staff!(""),
            " where ",
            matching_staff!(),
            " and ($8::uuid is null or (s.first_name_th, s.last_name_th, s.id) >
                 (select c.first_name_th, c.last_name_th, c.id from app.staff c where c.id = $8))
              order by s.first_name_th, s.last_name_th, s.id limit $9"
        ),
        arguments,
    )
    .bind(cursor)
    .bind(i64::from(limit) + 1)
    .fetch_all(&mut **tx)
    .await?;
    let has_more = data.len() > usize::from(limit);
    data.truncate(usize::from(limit));
    let next_cursor = if has_more { data.last().map(|person| person.id) } else { None };
    Ok(Page { data, total, next_cursor })
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Choice {
    pub id: Uuid,
    pub name_th: String,
}

/// Staff types that can be chosen in a filter.
///
/// # Errors
/// Returns a database error.
pub async fn list_staff_types(tx: &mut Tx, hospital_id: Uuid) -> Result<Vec<Choice>, sqlx::Error> {
    sqlx::query_as("select id, name_th from app.staff_types where hospital_id = $1 and is_active order by sort_order, name_th limit 200")
        .bind(hospital_id)
        .fetch_all(&mut **tx)
        .await
}

/// Professions that can be chosen in a filter.
///
/// # Errors
/// Returns a database error.
pub async fn list_professions(tx: &mut Tx, hospital_id: Uuid) -> Result<Vec<Choice>, sqlx::Error> {
    sqlx::query_as(
        "select id, name_th from app.professional_types where hospital_id = $1 and is_active order by sort_order, name_th limit 200",
    )
    .bind(hospital_id)
    .fetch_all(&mut **tx)
    .await
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    pub contact_type: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Assignment {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub unit_name: String,
    pub position_name: Option<String>,
    pub unit_role: String,
    pub start_date: String,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Education {
    pub id: Uuid,
    pub education_level: String,
    pub degree_name: Option<String>,
    pub institution: String,
    pub graduation_year: Option<i16>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct License {
    pub id: Uuid,
    pub license_number: String,
    pub issuing_body: String,
    pub expiry_date: Option<String>,
    /// `valid`, `expiring` (within 90 days), `expired`, `suspended` or `revoked`.
    pub state: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Training {
    pub id: Uuid,
    pub course_name: String,
    pub start_date: String,
    pub hours: Option<f64>,
}

/// Work history and qualifications (data class D2).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionalSection {
    pub employed_since: Option<String>,
    pub assignments: Vec<Assignment>,
    pub education: Vec<Education>,
    pub licenses: Vec<License>,
    pub trainings: Vec<Training>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    #[serde(flatten)]
    pub person: ListItem,
    pub contacts: Vec<Contact>,
    /// Absent when the caller may not read it.
    pub professional: Option<ProfessionalSection>,
}

/// The directory entry of one person, or `None` when the caller may not see them.
///
/// # Errors
/// Returns a database error.
pub async fn find(tx: &mut Tx, staff_id: Uuid) -> Result<Option<(ListItem, Vec<Contact>)>, sqlx::Error> {
    let person = sqlx::query_as(concat!(select_staff!(""), " where s.id = $1")).bind(staff_id).fetch_optional(&mut **tx).await?;
    let Some(person) = person else { return Ok(None) };
    let contacts = sqlx::query_as(
        "select contact_type, value from app.staff_contacts where staff_id = $1 order by is_primary desc, sort_order, contact_type limit 50",
    )
    .bind(staff_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(Some((person, contacts)))
}

/// The professional section of one person. The caller checks the permission first.
///
/// # Errors
/// Returns a database error.
pub async fn find_professional(tx: &mut Tx, staff_id: Uuid) -> Result<ProfessionalSection, sqlx::Error> {
    let employed_since = sqlx::query_scalar("select min(start_date)::text from app.employment_records where staff_id = $1")
        .bind(staff_id)
        .fetch_one(&mut **tx)
        .await?;
    let assignments = sqlx::query_as(
        "select a.id, a.unit_id, u.name_th as unit_name, p.name_th as position_name, a.unit_role,
                a.start_date::text as start_date, a.end_date::text as end_date
         from app.staff_assignments a
         join app.organizational_units u on u.id = a.unit_id
         left join app.positions p on p.id = a.position_id
         where a.staff_id = $1 order by a.start_date desc, a.id limit 200",
    )
    .bind(staff_id)
    .fetch_all(&mut **tx)
    .await?;
    let education = sqlx::query_as(
        "select id, education_level, degree_name, institution, graduation_year from app.education_records
         where staff_id = $1 order by is_highest desc, graduation_year desc nulls last limit 100",
    )
    .bind(staff_id)
    .fetch_all(&mut **tx)
    .await?;
    let licenses = sqlx::query_as(
        "select l.id, l.license_number, l.issuing_body, l.expiry_date::text as expiry_date,
                case when l.administrative_status <> 'active' then l.administrative_status
                     when l.expiry_date < clock.today then 'expired'
                     when l.expiry_date <= clock.today + 90 then 'expiring'
                     else 'valid' end as state
         from app.professional_licenses l, (select (now() at time zone 'Asia/Bangkok')::date as today) as clock
         where l.staff_id = $1 order by l.expiry_date desc nulls first limit 100",
    )
    .bind(staff_id)
    .fetch_all(&mut **tx)
    .await?;
    let trainings = sqlx::query_as(
        "select t.id, t.course_name, t.start_date::text as start_date, t.hours::float8 as hours from app.training_records t
         where t.staff_id = $1 order by t.start_date desc, t.id limit 200",
    )
    .bind(staff_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(ProfessionalSection { employed_since, assignments, education, licenses, trainings })
}

/// One exported person. Professional columns stay empty unless they were asked for.
#[derive(Debug, Clone, FromRow)]
pub struct ExportRow {
    #[sqlx(flatten)]
    pub person: ListItem,
    pub extension: Option<String>,
    pub work_email: Option<String>,
    pub employed_since: Option<Date>,
    pub license_number: Option<String>,
    pub license_expiry: Option<Date>,
    pub highest_education: Option<String>,
}

/// Whether an export also reads work history and licenses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportScope {
    Directory,
    WithProfessional,
}

/// Up to `limit` matching people in name order.
///
/// # Errors
/// Returns a database error.
pub async fn list_for_export(
    tx: &mut Tx,
    hospital_id: Uuid,
    filters: &Filters,
    scope: ExportScope,
    limit: i64,
) -> Result<Vec<ExportRow>, sqlx::Error> {
    sqlx::query("set local statement_timeout = '20s'").execute(&mut **tx).await?;
    sqlx::query_as_with(
        concat!(
            "select base.*, contact.extension, contact.work_email, work.employed_since, license.license_number,
                    license.expiry_date as license_expiry, education.degree_name as highest_education
             from (",
            select_staff!(", row_number() over (order by s.first_name_th, s.last_name_th, s.id) as ordinal"),
            " where ",
            matching_staff!(),
            " order by ordinal limit $9) as base
             left join lateral (
               select min(c.value) filter (where c.contact_type = 'extension') as extension,
                      min(c.value) filter (where c.contact_type = 'work_email') as work_email
               from app.staff_contacts c where c.staff_id = base.id and c.is_primary) as contact on true
             left join lateral (
               select min(e.start_date) as employed_since from app.employment_records e where $8 and e.staff_id = base.id) as work on true
             left join lateral (
               select l.license_number, l.expiry_date from app.professional_licenses l
               where $8 and l.staff_id = base.id and l.administrative_status = 'active'
               order by l.expiry_date desc nulls first limit 1) as license on true
             left join lateral (
               select e.degree_name from app.education_records e where $8 and e.staff_id = base.id and e.is_highest) as education on true
             order by base.ordinal"
        ),
        filter_arguments(hospital_id, filters)?,
    )
    .bind(scope == ExportScope::WithProfessional)
    .bind(limit)
    .fetch_all(&mut **tx)
    .await
}
