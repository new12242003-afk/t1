use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};
use domain::{Permission, format_thai_date, thai_time};
use exporter::{Column, Format, Report};
use serde::{Deserialize, Serialize};
use serde_json::json;
use store::{
    Tx, accounts, audit, org,
    staff::{self, ExportRow, ExportScope, Filters, Profession, Status},
};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    ApiError, AppState,
    auth::CurrentUser,
    extract::{Json, Path},
};

const MAX_ROWS: usize = 20_000;
const MAX_REASON_CHARS: usize = 200;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum FileFormat {
    Pdf,
    Xlsx,
    Docx,
}

impl FileFormat {
    fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Xlsx => "xlsx",
            Self::Docx => "docx",
        }
    }

    fn content_type(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        }
    }
}

impl From<FileFormat> for Format {
    fn from(format: FileFormat) -> Self {
        match format {
            FileFormat::Pdf => Self::Pdf,
            FileFormat::Xlsx => Self::Xlsx,
            FileFormat::Docx => Self::Docx,
        }
    }
}

/// A column the user can ask for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Field {
    StaffCode,
    FullName,
    PositionName,
    UnitName,
    StaffTypeName,
    ProfessionName,
    Status,
    Extension,
    WorkEmail,
    EmployedSince,
    LicenseNumber,
    LicenseExpiry,
    HighestEducation,
}

impl Field {
    /// The permission that covers the data class of this column.
    fn permission(self) -> Permission {
        match self {
            Self::EmployedSince | Self::LicenseNumber | Self::LicenseExpiry | Self::HighestEducation => Permission::ExportProfessional,
            Self::StaffCode
            | Self::FullName
            | Self::PositionName
            | Self::UnitName
            | Self::StaffTypeName
            | Self::ProfessionName
            | Self::Status
            | Self::Extension
            | Self::WorkEmail => Permission::ExportDirectory,
        }
    }

    fn column(self) -> Column {
        let (label, weight) = match self {
            Self::StaffCode => ("รหัส", 1.0),
            Self::FullName => ("ชื่อ-นามสกุล", 2.0),
            Self::PositionName => ("ตำแหน่ง", 1.7),
            Self::UnitName => ("หน่วยงาน", 2.6),
            Self::StaffTypeName => ("ประเภทบุคลากร", 1.7),
            Self::ProfessionName => ("วิชาชีพ", 1.3),
            Self::Status => ("สถานะ", 1.0),
            Self::Extension => ("เบอร์ภายใน", 1.0),
            Self::WorkEmail => ("อีเมลที่ทำงาน", 2.3),
            Self::EmployedSince => ("เริ่มปฏิบัติงาน", 1.2),
            Self::LicenseNumber => ("เลขที่ใบอนุญาต", 1.5),
            Self::LicenseExpiry => ("ใบอนุญาตหมดอายุ", 1.7),
            Self::HighestEducation => ("วุฒิสูงสุด", 2.2),
        };
        Column { label: label.to_owned(), weight }
    }

    fn value(self, row: &ExportRow) -> String {
        let person = &row.person;
        match self {
            Self::StaffCode => person.staff_code.clone(),
            Self::FullName => person.full_name.clone(),
            Self::Status => status_label(if person.status == "active" { Status::Active } else { Status::Inactive }).to_owned(),
            Self::PositionName => text(&person.position_name),
            Self::UnitName => text(&person.unit_name),
            Self::StaffTypeName => text(&person.staff_type_name),
            Self::ProfessionName => text(&person.profession_name),
            Self::Extension => text(&row.extension),
            Self::WorkEmail => text(&row.work_email),
            Self::LicenseNumber => text(&row.license_number),
            Self::HighestEducation => text(&row.highest_education),
            Self::EmployedSince => row.employed_since.map(format_thai_date).unwrap_or_default(),
            Self::LicenseExpiry => row.license_expiry.map(format_thai_date).unwrap_or_default(),
        }
    }
}

fn text(value: &Option<String>) -> String {
    value.clone().unwrap_or_default()
}

fn status_label(status: Status) -> &'static str {
    match status {
        Status::Active => "ปฏิบัติงาน",
        Status::Inactive => "ปิดใช้งาน",
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExportRequest {
    format: FileFormat,
    #[serde(default)]
    filters: Filters,
    fields: Vec<Field>,
    #[serde(default)]
    reason: String,
}

/// Answers with a file of the matching staff. The audit entry is committed before the file leaves.
pub(crate) async fn create(
    State(state): State<AppState>,
    current: CurrentUser,
    Path(hospital_id): Path<Uuid>,
    Json(request): Json<ExportRequest>,
) -> Result<Response, ApiError> {
    current.require(Permission::ExportDirectory)?;
    for field in &request.fields {
        current.require(field.permission())?;
    }
    let is_repeated = request.fields.iter().enumerate().any(|(index, field)| request.fields[..index].contains(field));
    if request.fields.is_empty() || is_repeated {
        return Err(ApiError::Invalid {
            field: "fields", message: "เลือกคอลัมน์อย่างน้อย 1 คอลัมน์ และไม่ซ้ำกัน"
        });
    }
    if request.reason.chars().count() > MAX_REASON_CHARS {
        return Err(ApiError::Invalid {
            field: "reason", message: "เหตุผลต้องยาวไม่เกิน 200 ตัวอักษร"
        });
    }
    if !state.export_limit.allow(current.user.user_id.to_string()) {
        return Err(ApiError::TooManyRequests);
    }
    // The semaphore is never closed, so waiting cannot fail.
    let _slot = state.export_slots.acquire().await;

    let needs_professional = request.fields.iter().any(|field| field.permission() == Permission::ExportProfessional);
    let scope = if needs_professional { ExportScope::WithProfessional } else { ExportScope::Directory };
    let now = thai_time(OffsetDateTime::now_utc());
    let mut tx = current.begin(&state).await?;
    let hospital = accounts::list_hospitals(&mut tx, current.user.user_id)
        .await?
        .into_iter()
        .find(|hospital| hospital.id == hospital_id)
        .ok_or(ApiError::NotFound)?;
    let rows = staff::list_for_export(&mut tx, hospital_id, &request.filters, scope, MAX_ROWS as i64 + 1).await?;
    if rows.len() > MAX_ROWS {
        return Err(ApiError::Invalid {
            field: "filters", message: "ส่งออกได้ครั้งละไม่เกิน 20,000 คน กรุณาเลือกตัวกรองเพิ่ม"
        });
    }
    let conditions = describe_filters(&mut tx, hospital_id, &request.filters).await?;
    let context = json!({
        "format": request.format, "fields": request.fields, "filters": request.filters, "rows": rows.len(), "reason": request.reason.trim(),
    });
    audit::record(&mut tx, "export", "staff", None, Some(hospital_id), context).await?;
    tx.commit().await?;

    let report = Report {
        title: "รายชื่อบุคลากร".to_owned(),
        details: vec![
            format!("{} · จำนวน {} คน · เงื่อนไข: {conditions}", hospital.name_th, rows.len()),
            format!(
                "ส่งออกเมื่อ {} เวลา {:02}:{:02} น. โดย {} · ข้อมูลส่วนบุคคล ใช้ภายในโรงพยาบาลเท่านั้น",
                format_thai_date(now.date()),
                now.hour(),
                now.minute(),
                current.user.display_name
            ),
        ],
        columns: request.fields.iter().map(|field| field.column()).collect(),
        rows: rows.iter().map(|row| request.fields.iter().map(|field| field.value(row)).collect()).collect(),
    };
    let file_name = format!(
        "staff-{}{:02}{:02}-{:02}{:02}.{}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        request.format.extension()
    );
    let bytes = tokio::task::spawn_blocking(move || exporter::write(&report, request.format.into())).await??;
    Ok((
        [
            (header::CONTENT_TYPE, request.format.content_type().to_owned()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{file_name}\"")),
        ],
        bytes,
    )
        .into_response())
}

/// The filters in words, so a printed list says what it leaves out.
async fn describe_filters(tx: &mut Tx, hospital_id: Uuid, filters: &Filters) -> Result<String, ApiError> {
    let mut parts = Vec::new();
    let words = filters.q.trim();
    if !words.is_empty() {
        parts.push(format!("ค้นหา \"{words}\""));
    }
    if let Some(unit_id) = filters.unit_id {
        let unit = org::list_units(tx, hospital_id).await?.into_iter().find(|unit| unit.id == unit_id);
        parts.push(unit.map_or("หน่วยงานที่เลือก".to_owned(), |unit| unit.name_th));
    }
    if let Some(type_id) = filters.staff_type_id {
        let staff_type = staff::list_staff_types(tx, hospital_id).await?.into_iter().find(|choice| choice.id == type_id);
        parts.push(staff_type.map_or("ประเภทที่เลือก".to_owned(), |choice| choice.name_th));
    }
    match filters.professional_type_id {
        Some(Profession::Is(type_id)) => {
            let profession = staff::list_professions(tx, hospital_id).await?.into_iter().find(|choice| choice.id == type_id);
            parts.push(profession.map_or("วิชาชีพที่เลือก".to_owned(), |choice| choice.name_th));
        }
        Some(Profession::Unlicensed) => parts.push("ไม่มีใบอนุญาตวิชาชีพ".to_owned()),
        None => {}
    }
    if let Some(status) = filters.status {
        parts.push(status_label(status).to_owned());
    }
    Ok(if parts.is_empty() { "ทั้งหมด".to_owned() } else { parts.join(", ") })
}
