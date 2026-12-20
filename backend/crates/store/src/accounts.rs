//! Accounts and sessions, used with [`DatabaseRole::Auth`](crate::DatabaseRole::Auth).

use serde::Serialize;
use sqlx::FromRow;
use uuid::Uuid;

use crate::{RequestContext, Tx};

/// What sign-in needs to know about an account.
#[derive(Clone, FromRow)]
pub struct LoginAccount {
    pub id: Uuid,
    pub username: String,
    pub default_hospital_id: Option<Uuid>,
    pub password_hash: Option<String>,
    /// Active and not locked at this moment.
    pub may_sign_in: bool,
}

impl std::fmt::Debug for LoginAccount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginAccount").field("id", &self.id).finish_non_exhaustive()
    }
}

/// Finds an account and locks its row, so parallel guesses are counted one by one.
///
/// # Errors
/// Returns a database error.
pub async fn find_for_login(tx: &mut Tx, username: &str) -> Result<Option<LoginAccount>, sqlx::Error> {
    sqlx::query_as(
        "select id, username, default_hospital_id, password_hash,
                status = 'active' and (locked_until is null or locked_until <= now()) as may_sign_in
         from app.users where username = lower($1) for update",
    )
    .bind(username)
    .fetch_optional(&mut **tx)
    .await
}

/// The same for the account that is already signed in.
///
/// # Errors
/// Returns a database error.
pub async fn find_by_id(tx: &mut Tx, user_id: Uuid) -> Result<Option<LoginAccount>, sqlx::Error> {
    sqlx::query_as(
        "select id, username, default_hospital_id, password_hash,
                status = 'active' and (locked_until is null or locked_until <= now()) as may_sign_in
         from app.users where id = $1 for update",
    )
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await
}

/// Counts a wrong password. Every fifth one in a row locks the account: 15 minutes, then 30, up to 2 hours.
///
/// # Errors
/// Returns a database error.
pub async fn record_wrong_password(tx: &mut Tx, user_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update app.users set
           failed_login_count = least(failed_login_count + 1, 1000),
           locked_until = case when (failed_login_count + 1) % 5 = 0
             then now() + make_interval(mins => 15 * least((failed_login_count + 1) / 5, 8)) else locked_until end
         where id = $1",
    )
    .bind(user_id)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

#[derive(Debug, Clone, Copy, FromRow)]
pub struct NewSession {
    pub id: Uuid,
    pub expires_in_seconds: i64,
}

/// Starts a session and clears the wrong-password counter. Only the hash of the token is stored.
/// The rest of the transaction acts as this user, so the audit log names them.
///
/// # Errors
/// Returns a database error.
pub async fn open_session(tx: &mut Tx, user_id: Uuid, token_hash: &[u8], context: &RequestContext) -> Result<NewSession, sqlx::Error> {
    sqlx::query("update app.users set failed_login_count = 0, locked_until = null, last_login_at = now() where id = $1")
        .bind(user_id)
        .execute(&mut **tx)
        .await?;
    let session: NewSession = sqlx::query_as(
        "insert into app.user_sessions (id, user_id, token_hash, auth_level, idle_expires_at, absolute_expires_at, ip_address, user_agent)
         values ($1, $2, $3, 'password', now() + interval '30 minutes', now() + interval '12 hours', $4::text::inet, $5)
         returning id, extract(epoch from absolute_expires_at - now())::bigint as expires_in_seconds",
    )
    .bind(Uuid::now_v7())
    .bind(user_id)
    .bind(token_hash)
    .bind(context.ip.map(|ip| ip.to_string()))
    .bind(context.user_agent.as_deref())
    .fetch_one(&mut **tx)
    .await?;
    sqlx::query("select set_config('app.user_id', $1, true), set_config('app.session_id', $2, true)")
        .bind(user_id.to_string())
        .bind(session.id.to_string())
        .execute(&mut **tx)
        .await?;
    Ok(session)
}

/// The user behind a valid session.
#[derive(Debug, Clone, FromRow)]
pub struct SessionUser {
    pub user_id: Uuid,
    pub session_id: Uuid,
    pub display_name: String,
    pub staff_id: Option<Uuid>,
    pub must_change_password: bool,
    pub permissions: Vec<String>,
    /// More than a minute since the last recorded activity.
    pub needs_touch: bool,
}

/// Looks a session up by the hash of its token. Expired, revoked and disabled ones are not found.
///
/// # Errors
/// Returns a database error.
pub async fn find_session(tx: &mut Tx, token_hash: &[u8]) -> Result<Option<SessionUser>, sqlx::Error> {
    sqlx::query_as(
        "select u.id as user_id, s.id as session_id, u.display_name, u.staff_id, u.must_change_password,
                s.last_seen_at < now() - interval '1 minute' as needs_touch,
                array(select distinct rp.permission_code
                      from app.user_roles ur join app.role_permissions rp on rp.role_id = ur.role_id
                      where ur.user_id = u.id and ur.revoked_at is null and (ur.expires_at is null or ur.expires_at > now())
                      order by 1) as permissions
         from app.user_sessions s
         join app.users u on u.id = s.user_id and u.status = 'active'
         where s.token_hash = $1 and s.revoked_at is null and s.idle_expires_at > now() and s.absolute_expires_at > now()",
    )
    .bind(token_hash)
    .fetch_optional(&mut **tx)
    .await
}

/// Extends the idle timeout of a session in use.
///
/// # Errors
/// Returns a database error.
pub async fn touch_session(tx: &mut Tx, session_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update app.user_sessions set last_seen_at = now(), idle_expires_at = least(now() + interval '30 minutes', absolute_expires_at)
         where id = $1",
    )
    .bind(session_id)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

/// Ends one session.
///
/// # Errors
/// Returns a database error.
pub async fn close_session(tx: &mut Tx, session_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query("update app.user_sessions set revoked_at = now(), revoke_reason = 'logout' where id = $1 and revoked_at is null")
        .bind(session_id)
        .execute(&mut **tx)
        .await
        .map(|_| ())
}

/// Stores a new password and ends every other session of the account.
///
/// # Errors
/// Returns a database error.
pub async fn change_password(tx: &mut Tx, user_id: Uuid, password_hash: &str, current_session_id: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update app.users set password_hash = $2, must_change_password = false, password_changed_at = now(), failed_login_count = 0 where id = $1",
    )
    .bind(user_id)
    .bind(password_hash)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "update app.user_sessions set revoked_at = now(), revoke_reason = 'password_change'
         where user_id = $1 and id <> $2 and revoked_at is null",
    )
    .bind(user_id)
    .bind(current_session_id)
    .execute(&mut **tx)
    .await
    .map(|_| ())
}

#[derive(Debug, Clone, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Hospital {
    pub id: Uuid,
    pub name_th: String,
}

/// Hospitals where the caller has a role, the default one first. Needs [`DatabaseRole::User`](crate::DatabaseRole::User).
///
/// # Errors
/// Returns a database error.
pub async fn list_hospitals(tx: &mut Tx, user_id: Uuid) -> Result<Vec<Hospital>, sqlx::Error> {
    sqlx::query_as(
        "select h.id, h.name_th from app.hospitals h
         where h.status = 'active'
         order by h.id = (select default_hospital_id from app.users where id = $1) desc nulls last, h.name_th limit 100",
    )
    .bind(user_id)
    .fetch_all(&mut **tx)
    .await
}
