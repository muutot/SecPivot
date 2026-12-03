//! Entry-aware sequence values remain native and are inserted as terminal text.

use super::*;
use crate::platform::autotype::{self, AutotypeContext, AutotypeError};
use zeroize::Zeroizing;

impl VaultSession {
    pub(super) fn compile_entry_autotype(
        &self,
        uuid: &str,
        sequence: &str,
    ) -> Result<(String, AutotypeContext), String> {
        let db = self.require_db()?;
        let id = helpers::parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or("AUTOTYPE_ENTRY_MISSING")?;
        if !helpers::entry_autotype_enabled(&entry) {
            return Err("AUTOTYPE_ENTRY_DISABLED".into());
        }
        if sequence.len() > 64 * 1024 {
            return Err("AUTOTYPE_SEQUENCE_LIMIT".into());
        }
        let filtered = Zeroizing::new(
            autotype::comments::split_sequence_comments(sequence, false)
                .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID")?
                .0,
        );
        let bin = helpers::recycle_bin_id(db);
        let mut time_code: Option<Zeroizing<String>> = None;
        let mut date_time: Option<autotype::metadata::SequenceTime> = None;
        let mut paths = autotype::paths::SequencePaths::default();
        let mut password_reference_used = false;
        let expanded = autotype::values::expand_values_with_picks(&filtered, |name| {
            let upper = Zeroizing::new(name.to_ascii_uppercase());
            let field = match upper.as_str() {
                "USERNAME" | "USER" => Some(FIELD_USERNAME),
                "PASSWORD" | "PASS" => Some(FIELD_PASSWORD),
                "TITLE" => Some(FIELD_TITLE),
                "URL" => Some(FIELD_URL),
                "NOTES" => Some(FIELD_NOTES),
                _ => None,
            };
            let value = if let Some(field) = field {
                if field == FIELD_USERNAME || field == FIELD_PASSWORD {
                    let (value, used) = self
                        .resolve_credential_with_password_reference(uuid, field)
                        .map_err(|_| AutotypeError::Policy("AUTOTYPE_CREDENTIAL_INVALID".into()))?;
                    password_reference_used |= used;
                    value
                } else {
                    entry.get(field).unwrap_or_default().to_owned()
                }
            } else if upper.starts_with("S:") {
                let key = &name[2..];
                // KeePass matches placeholder names case-insensitively. Refuse
                // ambiguous names instead of choosing a HashMap iteration order.
                let mut keys = entry
                    .fields
                    .keys()
                    .filter(|key| key.eq_ignore_ascii_case(&name[2..]));
                let actual = keys
                    .next()
                    .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_FIELD_MISSING".into()))?;
                if key.is_empty() || keys.next().is_some() {
                    return Err(AutotypeError::Policy("AUTOTYPE_FIELD_AMBIGUOUS".into()));
                }
                super::linked_fields::value(&entry, actual)
                    .map_err(|_| AutotypeError::Policy("AUTOTYPE_FIELD_INVALID".into()))?
                    .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_FIELD_MISSING".into()))?
            } else if upper.starts_with("REF:") {
                let spec = autotype::parse_ref(&name[4..])?;
                let mut found = None;
                helpers::walk_ref_match(db.root(), bin, spec, &mut found, true);
                let value = found
                    .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_REFERENCE_MISSING".into()))?;
                password_reference_used |= spec.field.eq_ignore_ascii_case("P");
                value
            } else if upper.starts_with("URL:") {
                let Some(value) = autotype::metadata::url_component(
                    entry.get(FIELD_URL).unwrap_or_default(),
                    &upper,
                )?
                else {
                    return Ok(None);
                };
                value
            } else if upper.starts_with("DT_") {
                let time = date_time.get_or_insert_with(autotype::metadata::SequenceTime::capture);
                let Some(value) = time.resolve(&upper) else {
                    return Ok(None);
                };
                value
            } else if let Some(value) = autotype::paths::database_path_value(
                self.path.as_deref().unwrap_or_default(),
                &upper,
                cfg!(target_os = "windows"),
            )? {
                value
            } else if let Some(value) = paths.resolve(&upper)? {
                value
            } else if upper.as_str() == "UUID" {
                id.uuid().simple().to_string().to_ascii_uppercase()
            } else if matches!(
                upper.as_str(),
                "GROUP" | "GROUP_PATH" | "GROUPPATH" | "GROUP_NOTES"
            ) {
                let parent = entry.parent();
                match upper.as_str() {
                    "GROUP" => parent.name.clone(),
                    "GROUP_NOTES" => parent.notes.clone().unwrap_or_default(),
                    _ => {
                        let mut names = Vec::new();
                        let mut current = Some(parent.id());
                        while let Some(group_id) = current {
                            let group = db.group(group_id).ok_or_else(|| {
                                AutotypeError::Policy("AUTOTYPE_GROUP_MISSING".into())
                            })?;
                            let parent_id = group.parent().map(|group| group.id());
                            if parent_id.is_none() && !names.is_empty() {
                                break;
                            }
                            names.push(group.name.clone());
                            current = parent_id;
                        }
                        names.reverse();
                        names.join(".")
                    }
                }
            } else if upper.as_str() == "TIMEOTP" {
                if time_code.is_none() {
                    let spec = super::otp_fields::SensitiveOtpSpec(
                        helpers::parse_entry_otp_spec_for_kind(
                            &entry,
                            crate::crypto::otp::OtpKind::Totp,
                        )
                        .map_err(|_| AutotypeError::Policy("AUTOTYPE_OTP_INVALID".into()))?,
                    );
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|_| AutotypeError::Policy("AUTOTYPE_CLOCK_INVALID".into()))?
                        .as_secs();
                    let code = crate::crypto::otp::compute(&spec.0, now)
                        .map_err(|_| AutotypeError::Policy("AUTOTYPE_OTP_INVALID".into()))?;
                    time_code = Some(Zeroizing::new(code.code));
                }
                time_code.as_ref().expect("initialized code").to_string()
            } else {
                return Ok(None);
            };
            Ok(Some(value))
        })
        .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID".to_owned())?;
        // Validate every key/token before callers minimize or start replay.
        let expanded = Zeroizing::new(expanded);
        let context = AutotypeContext {
            username: String::new(),
            password: String::new(),
            title: String::new(),
            url: String::new(),
            notes: String::new(),
            password_reference_used,
        };
        let validation = Zeroizing::new(
            autotype::values::expand_values(&expanded, |name| {
                Ok(name.eq_ignore_ascii_case("HMACOTP").then(|| "0".to_owned()))
            })
            .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID")?,
        );
        let _tokens = Zeroizing::new(
            autotype::parse_sequence(&validation, &context)
                .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID")?,
        );
        Ok((expanded.to_string(), context))
    }

    /// The ordinary preparation methods retain their pure/read-only contract.
    /// Native input callers must finalize this deferred stateful placeholder
    /// under the same originating session lock, before binding replay origin.
    #[cfg(desktop)]
    pub(crate) fn finalize_autotype_sequence(
        &mut self,
        uuid: &str,
        prepared: (String, AutotypeContext),
    ) -> Result<((String, AutotypeContext), Option<VaultState>), String> {
        let (sequence, context) = prepared;
        let sequence = Zeroizing::new(sequence);
        let mut code: Option<Zeroizing<String>> = None;
        let expanded = autotype::values::expand_values(&sequence, |name| {
            if !name.eq_ignore_ascii_case("HMACOTP") {
                return Ok(None);
            }
            if code.is_none() {
                self.ensure_writable()
                    .map_err(|_| AutotypeError::Policy("AUTOTYPE_OTP_READ_ONLY".into()))?;
                let entry = self
                    .require_db()
                    .map_err(|_| AutotypeError::Policy("AUTOTYPE_ENTRY_MISSING".into()))?
                    .entry(
                        helpers::parse_entry_id(uuid)
                            .map_err(|_| AutotypeError::Policy("AUTOTYPE_ENTRY_MISSING".into()))?,
                    )
                    .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_ENTRY_MISSING".into()))?;
                let spec = super::otp_fields::SensitiveOtpSpec(
                    helpers::parse_entry_otp_spec_for_kind(
                        &entry,
                        crate::crypto::otp::OtpKind::Hotp,
                    )
                    .map_err(|_| AutotypeError::Policy("AUTOTYPE_OTP_INVALID".into()))?,
                );
                if spec.0.counter == u64::MAX {
                    return Err(AutotypeError::Policy(
                        "AUTOTYPE_OTP_COUNTER_EXHAUSTED".into(),
                    ));
                }
                let computed = crate::crypto::otp::compute(&spec.0, 0)
                    .map_err(|_| AutotypeError::Policy("AUTOTYPE_OTP_INVALID".into()))?;
                code = Some(Zeroizing::new(computed.code));
            }
            Ok(Some(code.as_ref().expect("initialized code").to_string()))
        })
        .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID".to_owned())?;
        let expanded = Zeroizing::new(expanded);
        let tokens = Zeroizing::new(
            autotype::parse_sequence(&expanded, &context)
                .map_err(|_| "AUTOTYPE_SEQUENCE_INVALID")?,
        );
        if tokens
            .iter()
            .map(|token| match token {
                autotype::AutotypeToken::Text(value) => value.len(),
                autotype::AutotypeToken::Key(_)
                | autotype::AutotypeToken::Delay(_)
                | autotype::AutotypeToken::SetDelay(_)
                | autotype::AutotypeToken::Modifiers(_) => 0,
            })
            .try_fold(0usize, |size, bytes| size.checked_add(bytes))
            .is_none_or(|size| size > 256 * 1024)
        {
            return Err("AUTOTYPE_SEQUENCE_LIMIT".into());
        }
        let state = if code.is_some() {
            // Uses the same explicit-kind resolver and candidate/snapshot
            // rollback as the advanced menu. All occurrences consume once.
            let (_consumed, state) = self.prepare_otp_autotype(uuid, AutoTypeOtpKind::Hotp)?;
            state
        } else {
            None
        };
        Ok(((expanded.to_string(), context), state))
    }
}
