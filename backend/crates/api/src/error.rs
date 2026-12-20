use axum::{
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// Everything a handler can answer instead of data.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("malformed request: {0}")]
    BadRequest(String),
    #[error("no valid session")]
    Unauthenticated,
    /// One answer for unknown users, wrong passwords, locked and disabled accounts.
    #[error("sign-in refused")]
    SignInRefused,
    #[error("missing permission")]
    Forbidden,
    /// Also used for data outside the caller's scope, so its existence is not revealed.
    #[error("not found")]
    NotFound,
    #[error("invalid {field}")]
    Invalid { field: &'static str, message: &'static str },
    #[error("too many requests")]
    TooManyRequests,
    #[error("request took too long")]
    Timeout,
    #[error("database error")]
    Database(#[from] store::Error),
    #[error("export failed")]
    Export(#[from] exporter::ExportError),
    #[error("password hashing failed: {0}")]
    PasswordHash(argon2::password_hash::Error),
    #[error("the system has no randomness: {0}")]
    Random(getrandom::Error),
    #[error("background work failed")]
    Task(#[from] tokio::task::JoinError),
}

/// An RFC 9457 problem. The request middleware turns it into the body, adding the request id.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Problem {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub code: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub errors: Vec<FieldError>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct FieldError {
    pub field: &'static str,
    pub message: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, title) = match &self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request", "คำขอไม่ถูกต้อง"),
            Self::Unauthenticated => (StatusCode::UNAUTHORIZED, "unauthenticated", "กรุณาเข้าสู่ระบบ"),
            Self::SignInRefused => (StatusCode::UNAUTHORIZED, "sign_in_refused", "ชื่อผู้ใช้หรือรหัสผ่านไม่ถูกต้อง หากใส่ผิดหลายครั้ง บัญชีจะถูกล็อก 15 นาที"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "forbidden", "บัญชีนี้ไม่มีสิทธิ์ทำรายการนี้"),
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "ไม่พบข้อมูล"),
            Self::Invalid { .. } => (StatusCode::UNPROCESSABLE_ENTITY, "validation_failed", "ข้อมูลไม่ถูกต้อง"),
            Self::TooManyRequests => (StatusCode::TOO_MANY_REQUESTS, "too_many_requests", "ทำรายการถี่เกินไป กรุณารอแล้วลองใหม่"),
            Self::Timeout => (StatusCode::SERVICE_UNAVAILABLE, "timeout", "ระบบใช้เวลานานเกินไป กรุณาลองใหม่"),
            Self::Database(store::Error::PoolTimedOut | store::Error::Io(_)) => {
                (StatusCode::SERVICE_UNAVAILABLE, "database_unavailable", "เชื่อมต่อฐานข้อมูลไม่ได้ กรุณาลองใหม่")
            }
            Self::Database(_) | Self::Export(_) | Self::PasswordHash(_) | Self::Random(_) | Self::Task(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal", "ระบบขัดข้อง กรุณาลองใหม่")
            }
        };
        if status.is_server_error() {
            let error = &self as &dyn std::error::Error;
            tracing::error!(error, "request failed");
        }
        let errors = match self {
            Self::Invalid { field, message } => vec![FieldError { field, message }],
            _ => Vec::new(),
        };
        let mut response = status.into_response();
        response.extensions_mut().insert(Problem { kind: "about:blank", title, status: status.as_u16(), code, errors });
        response
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for ApiError {
    fn from(rejection: QueryRejection) -> Self {
        Self::BadRequest(rejection.body_text())
    }
}

/// An id that is not a UUID cannot exist.
impl From<PathRejection> for ApiError {
    fn from(_: PathRejection) -> Self {
        Self::NotFound
    }
}
