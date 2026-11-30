//! Explicit code reads publish HOTP consumption with a masked state snapshot.

use super::*;
use crate::crypto::otp::OtpKind;
use zeroize::Zeroizing;

impl VaultSession {
    pub(crate) fn totp_code_with_state(&mut self, uuid: &str) -> Result<OtpCodeResult, String> {
        let is_hotp = {
            let entry = self
                .require_db()?
                .entry(helpers::parse_entry_id(uuid)?)
                .ok_or("OTP_ENTRY_MISSING")?;
            let spec = otp_fields::SensitiveOtpSpec(
                helpers::parse_entry_otp_spec(&entry).map_err(|_| "OTP_SEED_INVALID")?,
            );
            spec.0.kind == OtpKind::Hotp
        };
        if !is_hotp {
            return self
                .totp_code(uuid)
                .map(|code| OtpCodeResult { code, state: None });
        }
        self.ensure_writable()?;
        let original = self.db.clone();
        let dirty = self.dirty;
        let revision = self.revision;
        let modified = self.modified_at.clone();
        let cache = self.cached_snapshot.take();
        let reload = self.pending_file_reload.take();
        let result = (|| {
            let mut code = self.totp_code(uuid)?;
            let mut text = Zeroizing::new(std::mem::take(&mut code.code));
            let state = self
                .snapshot_without_icons()
                .map_err(|_| "OTP_SNAPSHOT_FAILED")?;
            code.code = std::mem::take(&mut *text);
            Ok(OtpCodeResult {
                code,
                state: Some(state),
            })
        })();
        if result.is_err() {
            self.db = original;
            self.dirty = dirty;
            self.revision = revision;
            self.modified_at = modified;
            self.cached_snapshot = cache;
            self.pending_file_reload = reload;
        }
        result
    }
}
