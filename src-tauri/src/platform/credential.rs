//! Optional master-password retention in the OS credential store
//! (Windows Credential Manager via the `keyring` crate), used for the
//! "Windows Hello" quick unlock. Keyed per vault path.

use keyring::Entry;

const SERVICE: &str = "SecPivot";

fn entry_for(path: &str) -> Result<Entry, String> {
    if path.is_empty() {
        return Err("数据库路径为空".to_owned());
    }
    Entry::new(SERVICE, path).map_err(|e| format!("初始化凭据存储失败: {e}"))
}

/// Store the master password for `path` in the OS credential store.
/// Refuses empty passwords: unlocking with one always fails, so storing it
/// would only create a confusing saved-credential state.
pub fn remember(path: &str, password: &str) -> Result<(), String> {
    let entry = entry_for(path)?;
    if password.is_empty() {
        return Err("主密码为空".to_owned());
    }
    entry
        .set_password(password)
        .map_err(|e| format!("保存凭据失败: {e}"))
}

/// Fetch the stored master password for `path`, if any.
pub fn get(path: &str) -> Result<Option<String>, String> {
    let entry = entry_for(path)?;
    match entry.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(format!("读取凭据失败: {e}")),
    }
}

/// Remove the stored master password for `path`. Idempotent: clearing an
/// absent entry succeeds so disabling the remember-password switch never
/// surfaces a spurious error.
pub fn forget(path: &str) -> Result<(), String> {
    let entry = entry_for(path)?;
    match entry.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(format!("清除凭据失败: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Real credential-store coverage requires an explicit runtime opt-in.
    #[test]
    fn credential_round_trip_when_store_available() {
        if std::env::var("SECPIVOT_CREDENTIAL_LIVE").ok().as_deref() != Some("1") {
            eprintln!("credential live coverage skipped; set SECPIVOT_CREDENTIAL_LIVE=1");
            return;
        }
        let path = format!(
            "secpivot-test://credential-round-trip/{}",
            uuid::Uuid::new_v4()
        );
        forget(&path).unwrap();
        remember(&path, "s3cret-master").unwrap();
        assert_eq!(get(&path).unwrap(), Some("s3cret-master".to_owned()));
        forget(&path).unwrap();
        assert_eq!(get(&path).unwrap(), None);
    }

    #[test]
    fn forget_is_idempotent_and_remember_rejects_empty_password() {
        // Empty path is rejected before touching the store.
        assert!(remember("", "s3cret").is_err());
        assert!(get("").is_err());
        assert!(forget("").is_err());

        // A nonempty path constructs the provider before checking the password.
        if std::env::var("SECPIVOT_CREDENTIAL_LIVE").ok().as_deref() != Some("1") {
            eprintln!("credential live coverage skipped; set SECPIVOT_CREDENTIAL_LIVE=1");
            return;
        }
        let path = format!("secpivot-test://credential-guards/{}", uuid::Uuid::new_v4());
        forget(&path).unwrap();
        // Refusing an empty password must not create an entry.
        assert_eq!(remember(&path, ""), Err("主密码为空".to_owned()));
        assert_eq!(get(&path).unwrap(), None);
        // Clearing an absent entry succeeds (idempotent disable path).
        forget(&path).unwrap();
        forget(&path).unwrap();
        assert_eq!(get(&path).unwrap(), None);
    }
}
