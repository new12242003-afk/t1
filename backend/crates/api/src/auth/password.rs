use std::sync::Arc;

use argon2::{
    Argon2,
    password_hash::{Error, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use tokio::{sync::Semaphore, task};

use crate::ApiError;

/// Shortest password a user may choose.
pub(crate) const MIN_LENGTH: usize = 12;
const MAX_LENGTH: usize = 128;
/// Each check uses 19 MiB, so this bounds both memory and CPU under a flood of sign-ins.
const PARALLEL_CHECKS: usize = 4;

/// Checks and creates password hashes (Argon2id, 19 MiB, 2 passes: the OWASP minimum and crate default).
#[derive(Debug, Clone)]
pub(crate) struct Passwords {
    slots: Arc<Semaphore>,
    /// Checked when there is no account, so that takes as long as a wrong password.
    decoy: Arc<str>,
}

impl Passwords {
    pub(crate) fn new() -> Result<Self, ApiError> {
        let mut random = [0_u8; 32];
        getrandom::fill(&mut random).map_err(ApiError::Random)?;
        Ok(Self { slots: Arc::new(Semaphore::new(PARALLEL_CHECKS)), decoy: hash(&random)?.into() })
    }

    /// Whether `password` matches. Without a stored hash the answer is always no, after the same work.
    pub(crate) async fn verify(&self, password: String, stored: Option<String>) -> Result<bool, ApiError> {
        let has_account = stored.is_some();
        let stored = stored.unwrap_or_else(|| self.decoy.to_string());
        let matches = self
            .run(move || {
                let parsed = PasswordHash::new(&stored).map_err(|error| ApiError::PasswordHash(error.into()))?;
                match Argon2::default().verify_password(password.as_bytes(), &parsed) {
                    Ok(()) => Ok(true),
                    Err(Error::PasswordInvalid) => Ok(false),
                    Err(error) => Err(ApiError::PasswordHash(error)),
                }
            })
            .await?;
        Ok(matches && has_account)
    }

    /// Hashes a password the user chose, if it is acceptable.
    pub(crate) async fn hash_new(&self, password: String, username: &str) -> Result<String, ApiError> {
        check_policy(&password, username)?;
        self.run(move || hash(password.as_bytes())).await
    }

    async fn run<T: Send + 'static>(&self, work: impl FnOnce() -> Result<T, ApiError> + Send + 'static) -> Result<T, ApiError> {
        // The semaphore is never closed, so waiting cannot fail.
        let _slot = self.slots.acquire().await;
        task::spawn_blocking(work).await?
    }
}

/// Hashes a password without checking how strong it is.
pub(crate) fn hash(password: &[u8]) -> Result<String, ApiError> {
    Argon2::default().hash_password(password).map(|hash: argon2::PasswordHash| hash.to_string()).map_err(ApiError::PasswordHash)
}

fn check_policy(password: &str, username: &str) -> Result<(), ApiError> {
    let length = password.chars().count();
    let message = if length < MIN_LENGTH {
        "รหัสผ่านใหม่ต้องยาวอย่างน้อย 12 ตัวอักษร"
    } else if length > MAX_LENGTH {
        "รหัสผ่านใหม่ต้องยาวไม่เกิน 128 ตัวอักษร"
    } else if password.eq_ignore_ascii_case(username) {
        "รหัสผ่านใหม่ต้องไม่ซ้ำกับชื่อผู้ใช้"
    } else {
        return Ok(());
    };
    Err(ApiError::Invalid { field: "newPassword", message })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn accepts_only_the_right_password_of_a_real_account() {
        let passwords = Passwords::new().unwrap();
        let stored = hash("ตัวอย่าง-รหัสผ่าน".as_bytes()).unwrap();
        assert!(stored.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "unexpected parameters in {stored}");
        assert!(passwords.verify("ตัวอย่าง-รหัสผ่าน".into(), Some(stored.clone())).await.unwrap());
        assert!(!passwords.verify("wrong".into(), Some(stored)).await.unwrap());
        assert!(!passwords.verify("anything".into(), None).await.unwrap());
    }

    #[test]
    fn new_passwords_must_be_long_and_differ_from_the_username() {
        assert!(check_policy("short-pass", "admin").is_err());
        assert!(check_policy("Long.Username.1", "long.username.1").is_err());
        assert!(check_policy("สิบสองตัวอักษรขึ้นไป", "admin").is_ok());
    }
}
