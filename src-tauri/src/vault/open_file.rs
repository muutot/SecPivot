//! Exact-byte version admission before keyfile reads, KDF and decryption.
//! Captured/authorized inputs stay native and never appear in IPC or logs.

use keepass::config::DatabaseVersion;
use std::path::Path;
use zeroize::Zeroizing;

pub(crate) const CANCELLED: &str = "VAULT_OPEN_CANCELLED:";
pub(crate) const DECLINED: &str = "VAULT_OPEN_CANCELLED: newer-version-declined";
pub(crate) const VERSION_INVALID: &str =
    "VAULT_VERSION_UNSUPPORTED: 数据库版本不受支持或文件头无效";

#[derive(Clone, Copy)]
pub(crate) struct NewerVersion {
    pub major: u16,
    pub minor: u16,
}

pub(crate) struct CapturedOpenFile {
    bytes: Zeroizing<Vec<u8>>,
    newer: Option<NewerVersion>,
}

/// Private fields prevent a caller from accidentally skipping admission.
pub(crate) struct AuthorizedOpenFile {
    bytes: Zeroizing<Vec<u8>>,
}

impl CapturedOpenFile {
    pub(crate) fn local(path: &Path) -> Result<Self, String> {
        let data = super::file_io::read(path, "数据库文件")?;
        let probe = super::helpers::probe_vault_bytes(&data);
        if probe.kind == "unknown" {
            return Err(probe.note);
        }
        Self::new(data)
    }

    pub(crate) fn new(data: Vec<u8>) -> Result<Self, String> {
        // Parse only the fixed 12-byte version header, never header/KDF fields.
        let version = DatabaseVersion::parse(&data).map_err(|_| VERSION_INVALID.to_owned())?;
        let newer = match version {
            // Older major versions never trigger the current-major warning,
            // matching KeePass's critical-version comparison.
            DatabaseVersion::KDB4(minor) if minor > 1 => Some(NewerVersion { major: 4, minor }),
            _ => None,
        };
        Ok(Self {
            bytes: Zeroizing::new(data),
            newer,
        })
    }

    pub(crate) fn newer_version(&self) -> Option<NewerVersion> {
        self.newer
    }

    /// Approval refers to this owned input, not a filename checked earlier.
    /// Disabled prompting is an explicit caller policy, never a format bypass.
    pub(crate) fn authorize(self, confirmed: bool) -> Result<AuthorizedOpenFile, String> {
        if self.newer.is_some() && !confirmed {
            return Err(CANCELLED.to_owned());
        }
        Ok(AuthorizedOpenFile { bytes: self.bytes })
    }
}

impl AuthorizedOpenFile {
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
