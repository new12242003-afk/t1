use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use domain::Permission;
use sha2::{Digest, Sha256};
use store::{DatabaseRole, RequestContext, Tx, accounts};

use crate::{ApiError, AppState};

/// The signed-in user of a request. Handlers that take it answer 401 without a valid session.
#[derive(Debug)]
pub(crate) struct CurrentUser {
    pub user: accounts::SessionUser,
    pub context: RequestContext,
}

impl CurrentUser {
    pub(crate) fn has(&self, permission: Permission) -> bool {
        self.user.permissions.iter().any(|code| code == permission.code())
    }

    /// Fails unless the user holds `permission` somewhere; row level security applies the scope.
    pub(crate) fn require(&self, permission: Permission) -> Result<(), ApiError> {
        if self.has(permission) { Ok(()) } else { Err(ApiError::Forbidden) }
    }

    /// Opens a transaction that sees only what this user may see.
    pub(crate) async fn begin(&self, state: &AppState) -> Result<Tx, ApiError> {
        Ok(state.database.begin(DatabaseRole::User, &self.context).await?)
    }
}

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, ApiError> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(ApiError::Unauthenticated)?;
        let context = parts.extensions.get::<RequestContext>().cloned().unwrap_or_default();

        let mut tx = state.database.begin(DatabaseRole::Auth, &context).await?;
        let user = accounts::find_session(&mut tx, &token_hash(token)).await?.ok_or(ApiError::Unauthenticated)?;
        if user.needs_touch {
            accounts::touch_session(&mut tx, user.session_id).await?;
        }
        tx.commit().await?;

        let context = RequestContext { user_id: Some(user.user_id), session_id: Some(user.session_id), ..context };
        Ok(Self { user, context })
    }
}

/// The database stores this instead of the token, so a leaked table opens no session.
pub(super) fn token_hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}
