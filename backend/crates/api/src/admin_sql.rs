//! Creates the first administrator. The API's own database role cannot add accounts,
//! so this prints SQL for the owner of the database to run.

use crate::{ApiError, auth};

#[derive(Debug, thiserror::Error)]
pub enum AdminSqlError {
    #[error("the username must have 3 to 64 characters: a-z, 0-9, dot, hyphen or underscore")]
    Username,
    #[error("the password is empty")]
    Password,
    #[error(transparent)]
    Hash(#[from] ApiError),
}

/// SQL that creates the super admin `username` or resets the password, and ends old sessions.
///
/// Only the Argon2id hash appears in it. A short password is accepted; the account is then
/// asked to change it after signing in.
///
/// # Errors
/// Returns an error when the username or password cannot be used.
pub fn build(username: &str, password: &str) -> Result<String, AdminSqlError> {
    let is_valid = (3..=64).contains(&username.len())
        && username.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte));
    if !is_valid {
        return Err(AdminSqlError::Username);
    }
    if password.is_empty() {
        return Err(AdminSqlError::Password);
    }
    let hash = auth::hash(password.as_bytes())?;
    let must_change = password.chars().count() < auth::MIN_LENGTH;
    // Both values have a fixed alphabet without quotes: `username` is checked above and `hash` is a PHC string.
    // It is one statement, because `supabase db query` runs exactly one.
    Ok(format!(
        "do $admin$ begin
insert into app.users (username, display_name, default_hospital_id, password_hash, must_change_password, password_changed_at)
values ('{username}', 'ผู้ดูแลระบบ', (select id from app.hospitals order by created_at, id limit 1), '{hash}', {must_change}, now())
on conflict (username) do update set password_hash = excluded.password_hash, must_change_password = excluded.must_change_password,
  password_changed_at = now(), status = 'active', failed_login_count = 0, locked_until = null;
insert into app.user_roles (user_id, role_id, scope_kind, reason)
select u.id, r.id, 'system', 'บัญชีผู้ดูแลระบบเริ่มต้น' from app.users u cross join app.roles r
where u.username = '{username}' and r.code = 'SUPER_ADMIN' on conflict do nothing;
update app.user_sessions set revoked_at = now(), revoke_reason = 'admin'
where revoked_at is null and user_id = (select id from app.users where username = '{username}');
end $admin$;
"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_contains_the_password_and_rejects_unsafe_names() {
        let sql = build("admin", "a-secret-word").unwrap();
        assert!(sql.contains("$argon2id$") && !sql.contains("a-secret-word"));
        for username in ["ab", "Admin", "x'; drop table app.users; --", "มานี"] {
            assert!(matches!(build(username, "whatever"), Err(AdminSqlError::Username)), "{username}");
        }
    }

    #[test]
    fn short_passwords_must_be_changed() {
        assert!(build("admin", "short").unwrap().contains(", true, now())"));
        assert!(build("admin", "long-enough-password").unwrap().contains(", false, now())"));
    }
}
