//! Explicit advanced OTP actions. Codes stay inside native replay preparation.

use super::otp_fields::SensitiveOtpSpec;
use super::*;
use crate::crypto::otp;
use crate::platform::autotype::AutotypeContext;
use keepass::db::{Times, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

impl VaultSession {
    /// HOTP consumes one counter at preparation, even if replay is later
    /// cancelled. Snapshot failure rolls the mutation back before any input.
    pub(crate) fn prepare_otp_autotype(
        &mut self,
        uuid: &str,
        kind: AutoTypeOtpKind,
    ) -> Result<(AutotypeContext, Option<VaultState>), String> {
        self.pending_autotype = None;
        let id = helpers::parse_entry_id(uuid).map_err(|_| "OTP_ENTRY_INVALID")?;
        let expected = match kind {
            AutoTypeOtpKind::Hotp => otp::OtpKind::Hotp,
            AutoTypeOtpKind::Totp => otp::OtpKind::Totp,
        };
        if kind == AutoTypeOtpKind::Hotp {
            self.ensure_writable()?;
        }
        let spec = {
            let db = self.require_db()?;
            let entry = db.entry(id).ok_or("OTP_ENTRY_MISSING")?;
            if !helpers::entry_autotype_enabled(&entry) {
                return Err("OTP_AUTOTYPE_DISABLED".into());
            }
            let parsed = helpers::parse_entry_otp_spec_for_kind(&entry, expected)
                .map_err(|_| "OTP_SEED_INVALID")?;
            SensitiveOtpSpec(parsed)
        };
        if spec.0.kind != expected {
            return Err("OTP_KIND_MISMATCH".into());
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "OTP_CLOCK_UNAVAILABLE")?
            .as_secs();
        let code = otp::compute(&spec.0, now).map_err(|_| "OTP_SEED_INVALID")?;
        let context = AutotypeContext {
            username: String::new(),
            password: code.code,
            title: String::new(),
            url: String::new(),
            notes: String::new(),
            password_reference_used: false,
        };
        if kind == AutoTypeOtpKind::Totp {
            return Ok((context, None));
        }
        let mut next = SensitiveOtpSpec(spec.0.clone());
        next.0.counter = next
            .0
            .counter
            .checked_add(1)
            .ok_or("OTP_COUNTER_EXHAUSTED")?;
        let mut candidate = self.require_db()?.clone();
        {
            let mut entry = candidate.entry_mut(id).ok_or("OTP_ENTRY_MISSING")?;
            let official = super::otp_fields::has_official_otp(&entry.as_ref(), otp::OtpKind::Hotp);
            let field = if official {
                super::otp_fields::HOTP_COUNTER
            } else {
                FIELD_HMAC_OTP
            };
            let mut seed = Zeroizing::new(if official {
                next.0.counter.to_string()
            } else {
                otp::render_hotp_seed(&next.0)
            });
            let protected = entry.fields.get(field).is_some_and(Value::is_protected);
            let seed = std::mem::take(&mut *seed);
            entry.set(
                field,
                if protected {
                    Value::protected(seed)
                } else {
                    Value::unprotected(seed)
                },
            );
            entry.times.last_modification = Some(Times::now());
        }
        let original = self.db.replace(candidate);
        let dirty = self.dirty;
        let revision = self.revision;
        let modified = self.modified_at.clone();
        let cache = self.cached_snapshot.take();
        let reload = self.pending_file_reload.take();
        self.mark_dirty();
        match self.snapshot_without_icons() {
            Ok(state) => Ok((context, Some(state))),
            Err(_) => {
                self.db = original;
                self.dirty = dirty;
                self.revision = revision;
                self.modified_at = modified;
                self.cached_snapshot = cache;
                self.pending_file_reload = reload;
                Err("OTP_SNAPSHOT_FAILED".into())
            }
        }
    }
}
