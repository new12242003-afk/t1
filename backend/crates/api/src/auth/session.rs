use axum::{Extension, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::json;
use store::{DatabaseRole, RequestContext, accounts, audit};

use super::current_user::{CurrentUser, token_hash};
use crate::{ApiError, AppState, extract::Json};

/// Longer input is refused before any hashing.
const MAX_USERNAME: usize = 64;
const MAX_PASSWORD_BYTES: usize = 512;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Credentials {
    username: String,
    password: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SignedIn {
    token: String,
    expires_in_seconds: i64,
}

pub(crate) async fn login(
    State(state): State<AppState>,
    Extension(context): Extension<RequestContext>,
    Json(credentials): Json<Credentials>,
) -> Result<axum::Json<SignedIn>, ApiError> {
    let caller = context.ip.map(|ip| ip.to_string()).unwrap_or_default();
    if !state.sign_in_limit.allow(caller) {
        return Err(ApiError::TooManyRequests);
    }
    let username = credentials.username.trim();
    if username.len() > MAX_USERNAME || credentials.password.len() > MAX_PASSWORD_BYTES {
        return Err(ApiError::SignInRefused);
    }

    let mut tx = state.database.begin(DatabaseRole::Auth, &context).await?;
    let account = accounts::find_for_login(&mut tx, username).await?;
    let may_sign_in = account.as_ref().is_some_and(|account| account.may_sign_in);
    let stored = account.as_ref().filter(|_| may_sign_in).and_then(|account| account.password_hash.clone());
    let is_correct = state.passwords.verify(credentials.password, stored).await?;

    let Some(account) = account.as_ref().filter(|_| is_correct) else {
        refuse(&mut tx, account.as_ref(), may_sign_in).await?;
        tx.commit().await?;
        return Err(ApiError::SignInRefused);
    };
    let token = new_token()?;
    let session = accounts::open_session(&mut tx, account.id, &token_hash(&token), &context).await?;
    audit::record(&mut tx, "login_success", "users", Some(account.id), account.default_hospital_id, json!({})).await?;
    tx.commit().await?;
    Ok(axum::Json(SignedIn { token, expires_in_seconds: session.expires_in_seconds }))
}

/// Counts and logs a refused sign-in. The typed name is not logged: people paste passwords there.
async fn refuse(tx: &mut store::Tx, account: Option<&accounts::LoginAccount>, may_sign_in: bool) -> Result<(), ApiError> {
    if let Some(account) = account.filter(|_| may_sign_in) {
        accounts::record_wrong_password(tx, account.id).await?;
    }
    let context = json!({ "knownAccount": account.is_some(), "lockedOrDisabled": account.is_some() && !may_sign_in });
    let (id, hospital_id) = account.map_or((None, None), |account| (Some(account.id), account.default_hospital_id));
    audit::record(tx, "login_failure", "users", id, hospital_id, context).await?;
    Ok(())
}

pub(crate) async fn logout(State(state): State<AppState>, current: CurrentUser) -> Result<StatusCode, ApiError> {
    let mut tx = state.database.begin(DatabaseRole::Auth, &current.context).await?;
    accounts::close_session(&mut tx, current.user.session_id).await?;
    audit::record(&mut tx, "logout", "users", Some(current.user.user_id), None, json!({})).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Me {
    display_name: String,
    must_change_password: bool,
    permissions: Vec<String>,
    /// The default hospital comes first.
    hospitals: Vec<accounts::Hospital>,
}

pub(crate) async fn me(State(state): State<AppState>, current: CurrentUser) -> Result<axum::Json<Me>, ApiError> {
    let mut tx = current.begin(&state).await?;
    let hospitals = accounts::list_hospitals(&mut tx, current.user.user_id).await?;
    tx.commit().await?;
    Ok(axum::Json(Me {
        display_name: current.user.display_name,
        must_change_password: current.user.must_change_password,
        permissions: current.user.permissions,
        hospitals,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PasswordChange {
    current_password: String,
    new_password: String,
}

pub(crate) async fn change_password(
    State(state): State<AppState>,
    current: CurrentUser,
    Json(change): Json<PasswordChange>,
) -> Result<StatusCode, ApiError> {
    if !state.password_limit.allow(current.user.user_id.to_string()) {
        return Err(ApiError::TooManyRequests);
    }
    if change.current_password.len() > MAX_PASSWORD_BYTES || change.new_password.len() > MAX_PASSWORD_BYTES {
        return Err(ApiError::Invalid {
            field: "newPassword", message: "รหัสผ่านใหม่ต้องยาวไม่เกิน 128 ตัวอักษร"
        });
    }
    let mut tx = state.database.begin(DatabaseRole::Auth, &current.context).await?;
    let account = accounts::find_by_id(&mut tx, current.user.user_id).await?.ok_or(ApiError::Unauthenticated)?;
    if !state.passwords.verify(change.current_password.clone(), account.password_hash).await? {
        return Err(ApiError::Invalid {
            field: "currentPassword", message: "รหัสผ่านปัจจุบันไม่ถูกต้อง"
        });
    }
    if change.new_password == change.current_password {
        return Err(ApiError::Invalid {
            field: "newPassword", message: "รหัสผ่านใหม่ต้องไม่ซ้ำกับรหัสเดิม"
        });
    }
    let hash = state.passwords.hash_new(change.new_password, &account.username).await?;
    accounts::change_password(&mut tx, account.id, &hash, current.user.session_id).await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 256 random bits in hexadecimal.
fn new_token() -> Result<String, ApiError> {
    use std::fmt::Write as _;

    let mut random = [0_u8; 32];
    getrandom::fill(&mut random).map_err(ApiError::Random)?;
    Ok(random.iter().fold(String::with_capacity(64), |mut token, byte| {
        // Writing to a String cannot fail.
        let _ = write!(token, "{byte:02x}");
        token
    }))
}
