//! OTP, favorites, favicons, auto-type context, password access, security
//! report and CSV export helpers on the open `VaultSession` (extracted from
//! mod.rs).

use super::autotype_matching::{
    AutoTypeRequestKind, PendingAutoTypeRequest, SelectedAutoTypeRequest,
};
use super::entries::history_diff;
use super::helpers::{
    entry_autotype_enabled, otp_kind_name, parse_entry_id, parse_entry_otp_spec, parse_group_id,
    recycle_bin_id, walk_ref_match,
};
use super::serialize::{
    collect_favicon_hosts, entry_size, escape_csv, estimate_entropy, extract_host, format_iso,
};
use super::*;
use crate::config::AutoTypeMatchingSettings;
use crate::crypto::otp;
use crate::platform::autotype::{self, AutotypeContext};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use keepass::db::{EntryId, GroupId, Icon, Times, Value};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

// Index keys own one temporary copy and wipe it even when a duplicate key is
// discarded. Equality and hashing retain the original String key semantics.
#[derive(Eq, PartialEq)]
struct SecurityReportPassword(Zeroizing<String>);
impl Hash for SecurityReportPassword {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_str().hash(state);
    }
}

/// Display copies only: single-line, <=4096 UTF-8 bytes, no placeholder expansion.
fn picker_display_text(value: &str) -> String {
    let mut text = String::with_capacity(value.len().min(4096));
    for ch in value.chars() {
        let ch = if matches!(ch, '\r' | '\n' | '\t') {
            ' '
        } else {
            ch
        };
        if text.len() + ch.len_utf8() > 4096 {
            while text.len() > 4093 {
                text.pop();
            }
            text.push('…');
            break;
        }
        text.push(ch);
    }
    text
}

impl VaultSession {
    pub(crate) fn attachment_data(&self, uuid: &str, name: &str) -> Result<Vec<u8>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        let attachment = entry
            .attachment_by_name(name)
            .ok_or_else(|| "附件不存在".to_owned())?;
        Ok(attachment.data.get().to_vec())
    }

    /// In-memory attachment preview: text stays in memory as utf8, raster
    /// images become `data:` URLs, anything else reports as binary. Preview
    /// payloads are capped at [`PREVIEW_MAX_BYTES`]; the full byte size is
    /// still reported so the UI can show the truncation.
    pub fn attachment_preview(&self, uuid: &str, name: &str) -> Result<AttachmentPreview, String> {
        const PREVIEW_MAX_BYTES: usize = 2 * 1024 * 1024;
        // Copy at most the preview head: the previous `attachment_data`
        // full `to_vec()` OOM'd on hundred-MB attachments before truncating.
        let (size, head) = {
            let db = self.require_db()?;
            let id = parse_entry_id(uuid)?;
            let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
            let attachment = entry
                .attachment_by_name(name)
                .ok_or_else(|| "附件不存在".to_owned())?;
            let raw = attachment.data.get();
            let size = raw.len();
            let head = raw[..size.min(PREVIEW_MAX_BYTES)].to_vec();
            (size, head)
        };
        let truncated = size > PREVIEW_MAX_BYTES;
        let slice = &head[..];
        if let Some(mime) = preview_image_mime(name) {
            Ok(AttachmentPreview {
                kind: "image".into(),
                data: format!("data:{mime};base64,{}", BASE64.encode(slice)),
                size,
                truncated,
            })
        } else if is_preview_text_name(name) {
            Ok(AttachmentPreview {
                kind: "text".into(),
                data: String::from_utf8_lossy(slice).into_owned(),
                size,
                truncated,
            })
        } else {
            Ok(AttachmentPreview {
                kind: "binary".into(),
                data: String::new(),
                size,
                truncated,
            })
        }
    }

    /// Convenience used by tests and callers that may hold the lock anyway.
    pub fn save_attachment(&self, uuid: &str, name: &str, dest: &str) -> Result<(), String> {
        let data = self.attachment_data(uuid, name)?;
        write_attachment_file(&data, dest)
    }

    /// Toggle the favorite/pin marker on an entry (persisted as a custom field).
    pub fn toggle_favorite(&mut self, uuid: &str) -> Result<VaultState, String> {
        self.toggle_favorite_delta(uuid)?;
        self.snapshot_without_icons()
    }

    /// Same mutation as `toggle_favorite`, but returns only the delta (new
    /// revision + affected entry) instead of rebuilding/serializing the whole
    /// tree — the renderer applies it to its local state.
    pub fn toggle_favorite_delta(&mut self, uuid: &str) -> Result<MutationDelta, String> {
        let (favorite, modified, size) = {
            let db = self.require_db_mut()?;
            let id = parse_entry_id(uuid)?;
            let mut entry = db.entry_mut(id).ok_or_else(|| "条目不存在".to_owned())?;
            let favorite = entry.get(FIELD_FAVORITE) != Some(FIELD_FAVORITE_TRUE);
            if favorite {
                entry.set(
                    FIELD_FAVORITE,
                    Value::unprotected(FIELD_FAVORITE_TRUE.to_owned()),
                );
            } else {
                entry.fields.remove(FIELD_FAVORITE);
            }
            let modified = Times::now();
            entry.times.last_modification = Some(modified);
            (
                favorite,
                format_iso(modified),
                entry_size(&entry.as_ref()).total(),
            )
        };
        self.mark_dirty();
        Ok(MutationDelta::Favorite {
            revision: self.revision,
            status: self.mutation_status(),
            uuid: uuid.to_owned(),
            favorite,
            modified,
            size,
        })
    }

    /// Compute the one-time password for an entry that carries an OTP seed
    /// field. Detects the kind from the field name: `otp`/`TimeOtp` = TOTP,
    /// `HmacOtp` = HOTP, `SteamOtp`/`steam` = Steam Guard. HOTP advances its
    /// counter on every request and rewrites the seed field server-side (no
    /// history snapshot), so the next code uses the new counter.
    pub fn totp_code(&mut self, uuid: &str) -> Result<TotpCode, String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| format!("读取系统时间失败: {e}"))?
            .as_secs();
        let id = parse_entry_id(uuid)?;
        let (is_hotp, spec) = {
            let db = self.require_db()?;
            let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
            let spec = parse_entry_otp_spec(&entry)?;
            (spec.kind == otp::OtpKind::Hotp, spec)
        };
        let spec = super::otp_fields::SensitiveOtpSpec(spec);
        if is_hotp {
            self.ensure_writable()?;
        }
        let code = otp::compute(&spec.0, now)?;
        if is_hotp {
            self.advance_hotp_counter(id, &spec.0)?;
        }
        Ok(TotpCode {
            code: code.code,
            kind: otp_kind_name(spec.0.kind).to_owned(),
            valid_for: code.valid_for,
            period: code.period,
            counter: code.counter,
        })
    }

    /// Advance an `HmacOtp` entry's counter by rewriting the seed field with
    /// `counter+1`. Mutates without `track_changes` so showing a code does not
    /// pollute the entry's history; the vault is left dirty so the next save
    /// persists the new counter. The entry's `last_modification` is stamped
    /// like any other edit so timestamp-based merge keeps ordering the counter
    /// forward instead of tripping the same-timestamp divergence guard.
    fn advance_hotp_counter(&mut self, id: EntryId, spec: &otp::OtpSpec) -> Result<(), String> {
        self.ensure_writable()?;
        let official = {
            let entry = self.require_db()?.entry(id).ok_or("条目不存在")?;
            super::otp_fields::has_official_otp(&entry, otp::OtpKind::Hotp)
        };
        let field = if official {
            super::otp_fields::HOTP_COUNTER
        } else {
            FIELD_HMAC_OTP
        };
        let mut next = zeroize::Zeroizing::new({
            let mut next = super::otp_fields::SensitiveOtpSpec(spec.clone());
            next.0.counter = spec
                .counter
                .checked_add(1)
                .ok_or_else(|| "HOTP 计数器已达上限".to_owned())?;
            if official {
                next.0.counter.to_string()
            } else {
                otp::render_hotp_seed(&next.0)
            }
        });
        {
            let db = self.require_db_mut()?;
            let mut entry = db.entry_mut(id).ok_or_else(|| "条目不存在".to_owned())?;
            let protected = entry.fields.get(field).is_some_and(Value::is_protected);
            entry.set(
                field,
                if protected {
                    Value::protected(std::mem::take(&mut *next))
                } else {
                    Value::unprotected(std::mem::take(&mut *next))
                },
            );
            entry.times.last_modification = Some(Times::now());
        }
        self.mark_dirty();
        Ok(())
    }

    /// Distinct URL hosts referenced by entry URLs, with the entries per host
    /// (KeePass "Download Favicons" job list). Non-http(s) URLs are skipped.
    pub fn favicon_jobs(&self) -> Result<Vec<FaviconJob>, String> {
        let db = self.require_db()?;
        let mut map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        collect_favicon_hosts(&db.root(), &mut map);
        Ok(map
            .into_iter()
            .map(|(host, entry_uuids)| FaviconJob { host, entry_uuids })
            .collect())
    }

    /// Favicon jobs restricted to the given entry UUIDs (multi-select download);
    /// only those entries get icons, never their same-host siblings. Entries
    /// without a parseable http(s) URL are skipped; unknown uuids are ignored.
    pub fn favicon_jobs_selected(&self, uuids: &[String]) -> Result<Vec<FaviconJob>, String> {
        let db = self.require_db()?;
        let mut map: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            let Some(entry) = db.entry(id) else {
                continue;
            };
            if let Some(host) = extract_host(entry.get(FIELD_URL).unwrap_or_default()) {
                map.entry(host)
                    .or_default()
                    .push(entry.id().uuid().to_string());
            }
        }
        Ok(map
            .into_iter()
            .map(|(host, entry_uuids)| FaviconJob { host, entry_uuids })
            .collect())
    }

    /// Store fetched favicon bytes as database custom icons and point every
    /// entry of the same host at that icon. An entry that already references
    /// an identical icon keeps it; otherwise the icon data is replaced (or a
    /// new custom icon is created). Marks the session dirty when any icon
    /// bytes were actually written, so a manual save (or the favicon
    /// auto-save path) persists the change; persisting is the caller's job.
    pub fn apply_favicons(
        &mut self,
        jobs: &[FaviconJob],
        fetched: Vec<FaviconFetch>,
    ) -> Result<(), String> {
        let db = self.require_db_mut()?;
        let jobs: HashMap<&str, &FaviconJob> = jobs.iter().map(|j| (j.host.as_str(), j)).collect();
        let mut changed = false;
        for item in fetched {
            let Some(job) = jobs.get(item.host.as_str()) else {
                continue;
            };
            let Some(first) = job.entry_uuids.first() else {
                continue;
            };
            let first_id = parse_entry_id(first)?;
            let existing = {
                let Some(first_entry) = db.entry_mut(first_id) else {
                    continue;
                };
                first_entry.icon().cloned()
            };
            let icon_id = match existing {
                Some(Icon::Custom(id)) => {
                    let identical = db
                        .custom_icon(id)
                        .is_some_and(|icon| icon.data == item.bytes);
                    if !identical {
                        if let Some(mut icon) = db.custom_icon_mut(id) {
                            icon.data = item.bytes.clone();
                            changed = true;
                        }
                    }
                    id
                }
                _ => {
                    let Some(mut first_entry) = db.entry_mut(first_id) else {
                        continue;
                    };
                    let id = first_entry.set_icon_custom_new(item.bytes.clone()).id();
                    changed = true;
                    id
                }
            };
            for uuid in job.entry_uuids.iter().skip(1) {
                let Some(mut entry) = db.entry_mut(parse_entry_id(uuid)?) else {
                    continue;
                };
                let _ = entry.set_icon_custom(icon_id);
            }
        }
        if changed {
            self.mark_dirty();
        }
        Ok(())
    }

    /// Collect the fields an auto-type sequence can substitute, for the given entry.
    pub fn autotype_context(&self, uuid: &str) -> Result<AutotypeContext, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        Ok(AutotypeContext {
            username: self.resolve_credential(uuid, FIELD_USERNAME)?,
            password: self.resolve_credential(uuid, FIELD_PASSWORD)?,
            title: entry.get_title().unwrap_or_default().to_owned(),
            url: entry.get(FIELD_URL).unwrap_or_default().to_owned(),
            notes: entry.get(FIELD_NOTES).unwrap_or_default().to_owned(),
            password_reference_used: false,
        })
    }

    /// Admit manual Auto-Type before expanding a sequence or copying fields.
    pub fn prepare_autotype(
        &self,
        uuid: &str,
        sequence: &str,
    ) -> Result<(String, AutotypeContext), String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        if !entry_autotype_enabled(&entry) {
            return Err("条目自动填充已禁用".to_owned());
        }
        self.compile_entry_autotype(uuid, sequence)
    }

    /// Whether the entry carries an OTP seed (for the TCATO TOTP channel).
    pub fn entry_has_totp(&self, uuid: &str) -> Result<bool, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        Ok(super::helpers::entry_has_otp(&entry))
    }

    /// Record the foreground window a TCATO inject just targeted.
    pub fn note_tcato_window(&mut self, uuid: &str, window_title: &str) {
        self.tcato_last_window
            .insert(uuid.to_owned(), window_title.to_owned());
    }

    /// Last foreground window this entry was TCATO-injected into, if any.
    pub fn tcato_last_window(&self, uuid: &str) -> Option<String> {
        self.tcato_last_window.get(uuid).cloned()
    }

    /// TCATO may not target entries inside the recycle bin (matching auto-type
    /// and bridge/RPC semantics where the bin is excluded).
    pub fn ensure_tcato_allowed(&self, uuid: &str) -> Result<(), String> {
        let db = self.require_db()?;
        let id = super::helpers::parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        if let Some(bin) = super::helpers::recycle_bin_id(db) {
            let group_id = entry.parent().id();
            if super::helpers::group_contains(db, bin, group_id) {
                return Err("回收站中的条目不可填充".to_owned());
            }
        }
        Ok(())
    }

    /// Expand `{REF:...}` field references in an auto-type sequence against
    /// the database. Entries inside the recycle bin are not referenceable.
    pub fn expand_autotype_sequence(&self, sequence: &str) -> Result<String, String> {
        let db = self.require_db()?;
        let bin_id = recycle_bin_id(db);
        let filtered = zeroize::Zeroizing::new(
            autotype::comments::split_sequence_comments(sequence, false)
                .map_err(|error| error.to_string())?
                .0,
        );
        autotype::expand_refs(&filtered, |spec| {
            let mut found: Option<String> = None;
            walk_ref_match(db.root(), bin_id, spec, &mut found, true);
            found
        })
        .map_err(|e| e.to_string())
    }

    /// Resolve the effective auto-type sequence for an entry, following the
    /// KeePass lookup order: the entry's own `AutoType.default_sequence`,
    /// then the nearest ancestor group's `default_autotype_sequence` (walking
    /// up the tree), then the global default. `AutoType.enabled=false` on the
    /// entry, or the nearest explicit group flag being false, yields `None`
    /// (auto-type is disabled for this entry entirely).
    pub fn resolve_autotype_sequence(&self, uuid: &str) -> Result<Option<String>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        if !entry_autotype_enabled(&entry) {
            return Ok(None);
        }
        if let Some(autotype) = &entry.autotype {
            if let Some(seq) = autotype.default_sequence.as_deref() {
                if !seq.trim().is_empty() {
                    return Ok(Some(seq.to_owned()));
                }
            }
        }
        // Walk ancestor groups; the nearest group with a sequence wins.
        let mut gid = entry.parent().id();
        loop {
            let group = db.group(gid).ok_or_else(|| "分组不存在".to_owned())?;
            if let Some(seq) = group.default_autotype_sequence.as_deref() {
                if !seq.is_empty() {
                    return Ok(Some(seq.to_owned()));
                }
            }
            match group.parent() {
                Some(parent) => gid = parent.id(),
                None => break,
            }
        }
        Ok(None)
    }

    /// Resolve the sequence for a global-hotkey auto-type run given the
    /// focused window title. KeePass order: the first matching window
    /// association wins, otherwise the entry/group default resolution applies.
    pub fn resolve_autotype_sequence_for_window(
        &self,
        uuid: &str,
        window_title: &str,
    ) -> Result<Option<String>, String> {
        self.resolve_autotype_sequence_for_window_with_options(
            uuid,
            window_title,
            &AutoTypeMatchingSettings::default(),
        )
    }

    pub fn resolve_autotype_sequence_for_window_with_options(
        &self,
        uuid: &str,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
    ) -> Result<Option<String>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        if !entry_autotype_enabled(&entry) {
            return Ok(None);
        }
        if let Some(autotype) = &entry.autotype {
            for association in &autotype.associations {
                if super::autotype_matching::window_matches(
                    &association.window,
                    window_title,
                    options.normalize_dashes,
                ) {
                    if !association.sequence.trim().is_empty() {
                        return Ok(Some(association.sequence.clone()));
                    }
                    break;
                }
            }
            if let Some(sequence) = autotype.default_sequence.as_deref() {
                if !sequence.trim().is_empty() {
                    return Ok(Some(sequence.to_owned()));
                }
            }
        }
        let mut group_id = entry.parent().id();
        loop {
            let group = db.group(group_id).ok_or_else(|| "分组不存在".to_owned())?;
            if let Some(sequence) = group.default_autotype_sequence.as_deref() {
                if !sequence.is_empty() {
                    return Ok(Some(sequence.to_owned()));
                }
            }
            match group.parent() {
                Some(parent) => group_id = parent.id(),
                None => break,
            }
        }
        Ok(Some(super::autotype_matching::DEFAULT_SEQUENCE.to_owned()))
    }

    /// KeePass simple filters and bounded regex, with the default dash policy.
    pub fn window_title_matches(pattern: &str, title: &str) -> bool {
        super::autotype_matching::window_matches(pattern, title, true)
    }

    /// Best matching entry under the official default options.
    pub fn autotype_match(&self, window_title: &str) -> Result<String, String> {
        self.autotype_match_with_options(window_title, &AutoTypeMatchingSettings::default())
    }

    pub fn autotype_match_with_options(
        &self,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
    ) -> Result<String, String> {
        self.autotype_match_candidates_with_options(window_title, options)?
            .into_iter()
            .next()
            .map(|candidate| candidate.uuid)
            .ok_or_else(|| "没有找到匹配的条目".to_owned())
    }

    pub fn autotype_match_candidates(
        &self,
        window_title: &str,
    ) -> Result<Vec<AutotypeCandidate>, String> {
        self.autotype_match_candidates_with_options(
            window_title,
            &AutoTypeMatchingSettings::default(),
        )
    }

    /// Shared global Auto-Type/TCATO matcher; explicit associations precede
    /// heuristic hits. Existing ranking, eight-result cap and policy vetoes stay.
    pub fn autotype_match_candidates_with_options(
        &self,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
    ) -> Result<Vec<AutotypeCandidate>, String> {
        let db = self.require_db()?;
        if window_title.len() > 4096 {
            return Err("目标窗口标题过长".to_owned());
        }
        let normalized =
            super::autotype_matching::normalize(window_title, options.normalize_dashes);
        if normalized.is_empty() {
            return Err("目标窗口标题为空".to_owned());
        }
        let mut scored = Vec::new();
        super::autotype_matching::walk(
            db.root(),
            recycle_bin_id(db),
            &normalized,
            options,
            Times::now(),
            &mut scored,
            true,
        );
        scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut candidates = Vec::new();
        for (_, uuid) in scored.into_iter().take(8) {
            let id = parse_entry_id(&uuid)?;
            let Some(entry) = db.entry(id) else {
                continue;
            };
            candidates.push(AutotypeCandidate {
                session_id: String::new(),
                title: entry.get_title().unwrap_or_default().to_owned(),
                username: entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                url: None,
                notes: None,
                sequence: None,
                comments: None,
                uuid,
            });
        }
        if candidates.is_empty() && !options.always_show_selection {
            return Err("没有找到匹配的条目".to_owned());
        }
        Ok(candidates)
    }

    pub(crate) fn prepare_global_autotype(
        &mut self,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
        session_id: &str,
    ) -> Result<super::AutoTypeAction, String> {
        self.prepare_global_autotype_with_mode(
            window_title,
            options,
            session_id,
            AutoTypeMode::Default,
        )
    }

    pub(crate) fn prepare_global_autotype_with_mode(
        &mut self,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
        session_id: &str,
        mode: AutoTypeMode,
    ) -> Result<super::AutoTypeAction, String> {
        self.pending_autotype = None;
        let mut candidates = self.autotype_match_candidates_with_options(window_title, options)?;
        for candidate in &mut candidates {
            candidate.session_id = session_id.to_owned();
        }
        if candidates.len() > 1 || options.always_show_selection {
            let pending =
                PendingAutoTypeRequest::new(window_title, mode, AutoTypeRequestKind::Match);
            let request_id = pending.id.clone();
            self.pending_autotype = Some(pending);
            return Ok(super::AutoTypeAction::Pick(
                super::autotype_matching::AutoTypePickRequest {
                    session_id: session_id.to_owned(),
                    request_id,
                    candidates,
                },
            ));
        }
        let uuid = &candidates
            .first()
            .ok_or_else(|| "没有找到匹配的条目".to_owned())?
            .uuid;
        let (expanded, context) =
            self.prepare_window_autotype(uuid, window_title, options, mode)?;
        #[cfg(desktop)]
        let (expanded, context) = {
            let ((expanded, context), state) =
                self.finalize_autotype_sequence(uuid, (expanded, context))?;
            if let Some(state) = state {
                return Ok(super::AutoTypeAction::RunOtp(
                    expanded,
                    context,
                    Box::new(state),
                ));
            }
            (expanded, context)
        };
        Ok(super::AutoTypeAction::Run(expanded, context))
    }

    pub(crate) fn prepare_global_autotype_with_columns(
        &mut self,
        window_title: &str,
        options: &AutoTypeMatchingSettings,
        session_id: &str,
        mode: AutoTypeMode,
        flags: u32,
    ) -> Result<super::AutoTypeAction, String> {
        let mut action = match mode {
            AutoTypeMode::Default => {
                self.prepare_global_autotype(window_title, options, session_id)?
            }
            AutoTypeMode::Password => {
                self.prepare_global_autotype_with_mode(window_title, options, session_id, mode)?
            }
        };
        if let super::AutoTypeAction::Pick(request) = &mut action {
            if let Err(error) = self.project_autotype_picker_metadata(
                &mut request.candidates,
                window_title,
                options,
                mode,
                flags,
            ) {
                self.pending_autotype = None;
                return Err(error);
            }
        }
        Ok(action)
    }

    /// Picker copy of a display field: `{REF:...}` is resolved against the
    /// database like the official chooser; anything else stays as written.
    fn picker_compiled(&self, text: &str) -> String {
        let lower = text.to_ascii_lowercase();
        if !lower.contains("{ref:") {
            return text.to_owned();
        }
        self.expand_autotype_sequence(text)
            .unwrap_or_else(|_| text.to_owned())
    }

    fn project_autotype_picker_metadata(
        &self,
        candidates: &mut [AutotypeCandidate],
        window_title: &str,
        options: &AutoTypeMatchingSettings,
        mode: AutoTypeMode,
        flags: u32,
    ) -> Result<(), String> {
        let flags = crate::config::settings::normalize_autotype_ctx_flags(flags);
        let db = self.require_db()?;
        for candidate in candidates {
            let entry = db
                .entry(parse_entry_id(&candidate.uuid)?)
                .ok_or_else(|| "条目不存在".to_owned())?;
            // Official UIUtil.CreateEntryList compiles these four columns. Only
            // {REF:...} is dereferenced (T/U/P/A/N/I, never passwords); a broken
            // or missing reference keeps the raw text and other placeholders stay
            // literal, so no credential can reach the chooser.
            candidate.title = picker_display_text(&self.picker_compiled(&candidate.title));
            candidate.username = if flags & 0x2 != 0 {
                picker_display_text(&self.picker_compiled(&candidate.username))
            } else {
                String::new()
            };
            candidate.url = (flags & 0x8 != 0).then(|| {
                picker_display_text(&self.picker_compiled(entry.get(FIELD_URL).unwrap_or_default()))
            });
            candidate.notes = (flags & 0x10 != 0).then(|| {
                picker_display_text(
                    &self.picker_compiled(entry.get(FIELD_NOTES).unwrap_or_default()),
                )
            });
            candidate.comments = None;
            candidate.sequence = if flags & (0x20 | 0x40) != 0 {
                let sequence = if mode == AutoTypeMode::Password {
                    super::autotype_matching::PASSWORD_SEQUENCE.to_owned()
                } else {
                    self.resolve_autotype_sequence_for_window_with_options(
                        &candidate.uuid,
                        window_title,
                        options,
                    )?
                    .ok_or_else(|| "条目自动填充已禁用".to_owned())?
                };
                if flags & 0x40 != 0 {
                    let (filtered, comments) =
                        autotype::comments::split_sequence_comments(&sequence, true)
                            .unwrap_or_else(|_| (sequence.clone(), Vec::new()));
                    candidate.comments = Some(picker_display_text(
                        &autotype::comments::preferred_comments(&comments),
                    ));
                    (flags & 0x20 != 0).then(|| picker_display_text(&filtered))
                } else {
                    Some(picker_display_text(&sequence))
                }
            } else {
                None
            };
        }
        Ok(())
    }

    pub(crate) fn prepare_autotype_pick(
        &mut self,
        uuid: &str,
        options: &AutoTypeMatchingSettings,
        request_id: &str,
    ) -> Result<(String, AutotypeContext), String> {
        let pending = self.take_autotype_request(request_id, AutoTypeRequestKind::Match)?;
        if !self
            .autotype_match_candidates_with_options(&pending.window, options)?
            .iter()
            .any(|candidate| candidate.uuid == uuid)
        {
            return Err("条目不再匹配自动填充目标".to_owned());
        }
        self.prepare_window_autotype(uuid, &pending.window, options, pending.mode)
    }

    fn prepare_window_autotype(
        &self,
        uuid: &str,
        window: &str,
        options: &AutoTypeMatchingSettings,
        mode: AutoTypeMode,
    ) -> Result<(String, AutotypeContext), String> {
        if mode == AutoTypeMode::Password {
            return self.prepare_password_autotype(uuid);
        }
        let sequence = self
            .resolve_autotype_sequence_for_window_with_options(uuid, window, options)?
            .ok_or_else(|| "条目自动填充已禁用".to_owned())?;
        self.prepare_autotype(uuid, &sequence)
    }

    /// Nonsecret origin captured under the same lock as credential preparation.
    #[cfg(desktop)]
    pub(crate) fn autotype_origin(&self) -> (uuid::Uuid, u64) {
        (self.history_lifetime, self.revision)
    }

    pub(crate) fn prepare_password_autotype(
        &self,
        uuid: &str,
    ) -> Result<(String, AutotypeContext), String> {
        let db = self.require_db()?;
        let entry = db
            .entry(parse_entry_id(uuid)?)
            .ok_or_else(|| "条目不存在".to_owned())?;
        if !entry_autotype_enabled(&entry) {
            return Err("条目自动填充已禁用".to_owned());
        }
        // A password-only request never resolves the username or copies other
        // fields. The password resolver's terminal text remains literal.
        let (password, password_reference_used) =
            self.resolve_credential_with_password_reference(uuid, FIELD_PASSWORD)?;
        let context = AutotypeContext {
            username: String::new(),
            password,
            title: String::new(),
            url: String::new(),
            notes: String::new(),
            password_reference_used,
        };
        Ok((
            super::autotype_matching::PASSWORD_SEQUENCE.to_owned(),
            context,
        ))
    }

    pub(crate) fn prepare_manual_autotype(
        &mut self,
        uuid: &str,
        sequence: Option<&str>,
    ) -> Result<(String, AutotypeContext), String> {
        self.pending_autotype = None;
        if sequence == Some(super::autotype_matching::PASSWORD_SEQUENCE) {
            return self.prepare_password_autotype(uuid);
        }
        if let Some(value @ ("{USERNAME}" | "{USERNAME}{ENTER}")) = sequence {
            return self.prepare_username_autotype(uuid, value);
        }
        if sequence == Some("{PASSWORD}{ENTER}") {
            let (_, context) = self.prepare_password_autotype(uuid)?;
            return Ok(("{PASSWORD}{ENTER}".to_owned(), context));
        }
        let effective = match sequence {
            Some(value) => value.to_owned(),
            None => self
                .resolve_autotype_sequence(uuid)?
                .unwrap_or_else(|| super::autotype_matching::MANUAL_DEFAULT_SEQUENCE.to_owned()),
        };
        self.prepare_autotype(uuid, &effective)
    }

    /// A username recipe never resolves an unrelated password or entry context.
    fn prepare_username_autotype(
        &self,
        uuid: &str,
        sequence: &str,
    ) -> Result<(String, AutotypeContext), String> {
        let db = self.require_db()?;
        let entry = db
            .entry(parse_entry_id(uuid)?)
            .ok_or_else(|| "条目不存在".to_owned())?;
        if !entry_autotype_enabled(&entry) {
            return Err("条目自动填充已禁用".to_owned());
        }
        let (username, password_reference_used) =
            self.resolve_credential_with_password_reference(uuid, FIELD_USERNAME)?;
        let context = AutotypeContext {
            username,
            password: String::new(),
            title: String::new(),
            url: String::new(),
            notes: String::new(),
            password_reference_used,
        };
        Ok((sequence.to_owned(), context))
    }

    pub(crate) fn prepare_selected_autotype_request(
        &mut self,
        window: &str,
        session_id: &str,
    ) -> Result<SelectedAutoTypeRequest, String> {
        self.pending_autotype = None;
        self.require_db()?;
        if window.trim().is_empty() || window.len() > 4096 {
            return Err("自动填充目标窗口无效".to_owned());
        }
        let pending = PendingAutoTypeRequest::new(
            window,
            AutoTypeMode::Default,
            AutoTypeRequestKind::Selected,
        );
        let request = SelectedAutoTypeRequest {
            session_id: session_id.to_owned(),
            request_id: pending.id.clone(),
        };
        self.pending_autotype = Some(pending);
        Ok(request)
    }

    pub(crate) fn prepare_selected_autotype(
        &mut self,
        uuid: &str,
        request_id: &str,
        options: &AutoTypeMatchingSettings,
    ) -> Result<(String, AutotypeContext), String> {
        let pending = self.take_autotype_request(request_id, AutoTypeRequestKind::Selected)?;
        self.prepare_window_autotype(uuid, &pending.window, options, pending.mode)
    }

    fn take_autotype_request(
        &mut self,
        request_id: &str,
        kind: AutoTypeRequestKind,
    ) -> Result<PendingAutoTypeRequest, String> {
        let pending = self
            .pending_autotype
            .as_ref()
            .ok_or_else(|| "没有待处理的自动填充请求".to_owned())?;
        if pending.id != request_id || pending.kind != kind {
            return Err("自动填充请求已替换".to_owned());
        }
        if pending.expires <= std::time::Instant::now() {
            self.pending_autotype = None;
            return Err("自动填充请求已过期".to_owned());
        }
        self.pending_autotype
            .take()
            .ok_or_else(|| "没有待处理的自动填充请求".to_owned())
    }
}

impl VaultSession {
    /// The entry's `OverrideURL` field, when set. KeePass runs this command
    /// template instead of the URL field when opening an entry.
    pub fn get_entry_override_url(&self, uuid: &str) -> Result<Option<String>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        Ok(entry.override_url.clone().filter(|s| !s.trim().is_empty()))
    }

    pub fn get_entry_password(&self, uuid: &str) -> Result<String, String> {
        self.resolve_credential(uuid, FIELD_PASSWORD)
    }

    pub fn get_entry_username(&self, uuid: &str) -> Result<String, String> {
        self.resolve_credential(uuid, FIELD_USERNAME)
    }

    /// Follow complete U/P UUID references created by duplication, retaining
    /// literal terminal text (including braces/commands) without executing it.
    /// Other reference formats retain their existing separate Auto-Type path.
    fn resolve_credential(&self, uuid: &str, field: &str) -> Result<String, String> {
        self.resolve_credential_with_password_reference(uuid, field)
            .map(|(value, _)| value)
    }

    /// The flag records only successfully followed P references. Passive
    /// reads retain the existing no-dialog contract; replay consumes the flag.
    pub(super) fn resolve_credential_with_password_reference(
        &self,
        uuid: &str,
        field: &str,
    ) -> Result<(String, bool), String> {
        Self::resolve_field_reference(self.require_db()?, uuid, field)
    }

    /// Browser-extension and bridge answers compile `{REF:U@I:…}` / `{REF:P@I:…}`
    /// references the way KeePassRPC does before returning a login; a broken
    /// reference keeps the stored text so the extension sees what the entry holds.
    pub(super) fn compiled_login_field(db: &keepass::Database, uuid: &str, field: &str) -> String {
        Self::resolve_field_reference(db, uuid, field)
            .map(|(value, _)| value)
            .unwrap_or_else(|_| {
                uuid::Uuid::parse_str(uuid)
                    .ok()
                    .and_then(|id| db.entry(EntryId::from_uuid(id)))
                    .map_or_else(String::new, |entry| {
                        entry.get(field).unwrap_or_default().to_owned()
                    })
            })
    }

    /// Follow complete U/P UUID references created by duplication, retaining
    /// literal terminal text. Rejects cycles, bins and missing targets.
    fn resolve_field_reference(
        db: &keepass::Database,
        uuid: &str,
        field: &str,
    ) -> Result<(String, bool), String> {
        let mut id = parse_entry_id(uuid)?;
        let mut field = field;
        let mut visited = std::collections::HashSet::new();
        let mut password_reference = false;
        for depth in 0..32 {
            if !visited.insert((id, field)) {
                return Err("凭据字段引用存在循环或层级过深".into());
            }
            let entry = db
                .entry(id)
                .ok_or_else(|| "凭据字段引用的条目不存在".to_owned())?;
            if depth > 0 {
                if let Some(bin) = recycle_bin_id(db) {
                    if super::helpers::group_contains(db, bin, entry.parent().id()) {
                        return Err("凭据字段引用的条目已在回收站".into());
                    }
                }
            }
            let value = entry.get(field).unwrap_or_default();
            let Some(prefix) = value.get(..5) else {
                return Ok((value.to_owned(), password_reference));
            };
            if !prefix.eq_ignore_ascii_case("{REF:") {
                return Ok((value.to_owned(), password_reference));
            }
            let Some(inner) = value.get(5..).and_then(|v| v.strip_suffix('}')) else {
                return Ok((value.to_owned(), password_reference));
            };
            let Some((code, rest)) = inner.split_once('@') else {
                return Ok((value.to_owned(), password_reference));
            };
            let Some((search, target)) = rest.split_once(':') else {
                return Ok((value.to_owned(), password_reference));
            };
            if !search.eq_ignore_ascii_case("I")
                || !(code.eq_ignore_ascii_case("U") || code.eq_ignore_ascii_case("P"))
            {
                return Ok((value.to_owned(), password_reference));
            }
            id = uuid::Uuid::parse_str(target)
                .map(EntryId::from_uuid)
                .map_err(|_| "凭据字段引用的 UUID 无效".to_owned())?;
            field = if code.eq_ignore_ascii_case("U") {
                FIELD_USERNAME
            } else {
                password_reference = true;
                FIELD_PASSWORD
            };
        }
        Err("凭据字段引用存在循环或层级过深".into())
    }

    /// Serialize the given entries into a KDBX entry-exchange payload and put it
    /// on the clipboard under KeePass' own `Entry-F` / `Entries-F` format
    /// (`Entry → Data Exchange → Copy Entry`). Both variants carry plaintext
    /// field values — the encrypted one only adds a DPAPI wrapper — so the
    /// production command publishes and schedules the exchange atomically.
    #[allow(dead_code)]
    pub fn copy_entries_to_exchange(
        &self,
        uuids: &[String],
        encrypt: bool,
    ) -> Result<usize, String> {
        let format = crate::vault::exchange::clipboard_format_for_count(uuids.len())?;
        let payload = self.prepare_entries_exchange_payload(uuids, encrypt)?;
        crate::platform::clipboard::write_clipboard_bytes(format, &payload)?;
        Ok(uuids.len())
    }

    /// Pure owned preparation for the addressed native publication command.
    pub(crate) fn prepare_entries_exchange_payload(
        &self,
        uuids: &[String],
        encrypt: bool,
    ) -> Result<zeroize::Zeroizing<Vec<u8>>, String> {
        if uuids.is_empty() {
            return Err("没有选中条目".to_owned());
        }
        let document = zeroize::Zeroizing::new({
            let db = self.require_db()?;
            let ids = uuids
                .iter()
                .map(|uuid| parse_entry_id(uuid))
                .collect::<Result<Vec<_>, _>>()?;
            crate::vault::import::build_entries_exchange_document(db, &ids)?
        });
        crate::vault::exchange::encode_payload(&document, encrypt).map(zeroize::Zeroizing::new)
    }

    /// Read an entry-exchange payload back from the clipboard and insert the
    /// entries into `group_uuid` under fresh UUIDs
    /// (`Entry → Data Exchange → Paste Entry`). Returns the new UUIDs together
    /// with a fresh snapshot so the caller can select what was just pasted.
    pub fn paste_entries_from_exchange(
        &mut self,
        group_uuid: &str,
    ) -> Result<(Vec<String>, super::dto::VaultState), String> {
        let payload = crate::platform::clipboard::read_clipboard_bytes_preferred(
            crate::vault::exchange::CLIP_FORMAT_ENTRIES,
            crate::vault::exchange::CLIP_FORMAT_ENTRY,
        )?
        .ok_or_else(|| "剪贴板中没有条目数据".to_owned())?;
        let document = Zeroizing::new(crate::vault::exchange::decode_payload(&payload.bytes)?);
        self.paste_entries_exchange_document(group_uuid, &document)
    }

    /// Prepare a complete native selection, then publish one rollback-safe
    /// candidate. No plaintext XML, archive or credentials become renderer rows.
    pub(crate) fn paste_entries_exchange_document(
        &mut self,
        group_uuid: &str,
        document: &[u8],
    ) -> Result<(Vec<String>, super::dto::VaultState), String> {
        let db = self.require_db()?;
        if db.has_pending_history() {
            return Err("条目历史操作尚未完成；未粘贴任何内容".into());
        }
        let target = if group_uuid == ROOT_GROUP_UUID {
            db.root().id()
        } else {
            parse_group_id(group_uuid)?
        };
        if db.group(target).is_none() {
            return Err("目标分组不存在".into());
        }
        let source = crate::vault::exchange::parse_entries_database(document)?;
        let mut candidate = db.clone();
        let inserted = candidate
            .import_entry_selection(source, target)
            .map_err(|_| "剪贴板条目选择无效；未粘贴任何内容")?
            .into_iter()
            .map(|id| id.uuid().to_string())
            .collect();
        let state = self.publish_entry_candidate(candidate)?;
        Ok((inserted, state))
    }

    /// Fetch a single entry's TOTP seed on demand (never part of `VaultState`).
    /// `None` means the entry has no seed configured.
    pub fn get_entry_totp(&self, uuid: &str) -> Result<Option<String>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        Ok(entry.get_raw_otp_value().map(str::to_owned))
    }

    /// Fetch one custom field's value on demand. Protected custom fields are
    /// never part of `VaultState`/`VaultEntry` — the value crosses the IPC only
    /// on an explicit reveal/copy/edit action. `None` when the field does not
    /// exist or is a reserved standard column.
    pub fn get_custom_field_value(&self, uuid: &str, name: &str) -> Result<Option<String>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let trimmed = name.trim();
        if trimmed.is_empty() || RESERVED_FIELDS.contains(&trimmed) {
            return Ok(None);
        }
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        super::linked_fields::value(&entry, trimmed)
    }

    /// Analyze all entries server-side; no passwords leave the session.
    pub fn security_report(&self) -> Result<SecurityReport, String> {
        let db = self.require_db()?;
        let bin_id = recycle_bin_id(db);
        let mut total = 0usize;
        let mut empty: Vec<String> = Vec::new();
        let mut weak: Vec<WeakEntry> = Vec::new();
        let mut by_password: HashMap<SecurityReportPassword, Vec<String>> = HashMap::new();

        fn scan(
            group: &keepass::db::GroupRef<'_>,
            bin_id: Option<GroupId>,
            total: &mut usize,
            empty: &mut Vec<String>,
            weak: &mut Vec<WeakEntry>,
            by_password: &mut HashMap<SecurityReportPassword, Vec<String>>,
        ) {
            // Recycled entries are excluded like every other maintenance
            // view (expired/similar/timeline): deleted junk must not inflate
            // the weak-password alarm list.
            if Some(group.id()) == bin_id {
                return;
            }
            for entry in group.entries() {
                *total += 1;
                let password = entry.get(FIELD_PASSWORD).unwrap_or_default();
                by_password
                    .entry(SecurityReportPassword(Zeroizing::new(password.to_owned())))
                    .or_default()
                    .push(entry.id().uuid().to_string());
                // `QualityCheck=false` opts the entry out of password-quality
                // evaluation entirely (KeePass semantics): neither empty nor
                // weak passwords are flagged. Duplicate detection is a separate
                // reuse concern and still applies.
                if !entry.quality_check {
                    continue;
                }
                if password.is_empty() {
                    empty.push(entry.id().uuid().to_string());
                    continue;
                }
                let bits = estimate_entropy(password);
                if bits < 72 {
                    weak.push(WeakEntry {
                        uuid: entry.id().uuid().to_string(),
                        bits,
                    });
                }
            }
            for child in group.groups() {
                scan(&child, bin_id, total, empty, weak, by_password);
            }
        }
        scan(
            &db.root(),
            bin_id,
            &mut total,
            &mut empty,
            &mut weak,
            &mut by_password,
        );

        weak.sort_by_key(|w| w.bits);
        let mut duplicates: Vec<DuplicatePasswords> = by_password
            .into_iter()
            .filter(|(_, uuids)| uuids.len() > 1)
            .map(|(_, uuids)| {
                let count = uuids.len();
                DuplicatePasswords { count, uuids }
            })
            .collect();
        duplicates.sort_by_key(|d| std::cmp::Reverse(d.count));

        Ok(SecurityReport {
            total,
            empty,
            weak,
            duplicates,
        })
    }

    /// Group entries whose passwords are similar (at most two edits apart).
    /// Passwords never leave the session — groups carry only uuid/title/
    /// username. Exact duplicates are excluded (see `security_report`), the
    /// recycle bin is skipped, and the analysis is capped so huge databases
    /// stay responsive.
    pub fn similar_passwords(&self) -> Result<Vec<SimilarPasswordGroup>, String> {
        const MAX_ANALYZED: usize = 2000;
        const MAX_EDITS: usize = 2;
        let db = self.require_db()?;
        let bin_id = recycle_bin_id(db);

        let mut entries: Vec<(String, String, String, Zeroizing<String>)> = Vec::new();
        fn collect(
            group: &keepass::db::GroupRef<'_>,
            bin_id: Option<GroupId>,
            entries: &mut Vec<(String, String, String, Zeroizing<String>)>,
        ) {
            if Some(group.id()) == bin_id {
                return;
            }
            for entry in group.entries() {
                let password = entry.get(FIELD_PASSWORD).unwrap_or_default();
                if password.is_empty() {
                    continue;
                }
                entries.push((
                    entry.id().uuid().to_string(),
                    entry.get_title().unwrap_or_default().to_owned(),
                    entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                    Zeroizing::new(password.to_owned()),
                ));
            }
            for child in group.groups() {
                collect(&child, bin_id, entries);
            }
        }
        collect(&db.root(), bin_id, &mut entries);
        entries.truncate(MAX_ANALYZED);

        let mut parent: Vec<usize> = (0..entries.len()).collect();
        fn find(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        fn union(parent: &mut [usize], a: usize, b: usize) {
            let ra = find(parent, a);
            let rb = find(parent, b);
            if ra != rb {
                parent[rb] = ra;
            }
        }

        for (i, (_, _, _, a)) in entries.iter().enumerate() {
            for (j, (_, _, _, b)) in entries.iter().enumerate().skip(i + 1) {
                let len_diff = a.len().abs_diff(b.len());
                if len_diff > MAX_EDITS {
                    continue;
                }
                if a == b {
                    continue;
                }
                if levenshtein_at_most(a, b, MAX_EDITS) {
                    union(&mut parent, i, j);
                }
            }
        }

        let mut clusters: HashMap<usize, Vec<usize>> = HashMap::new();
        for (index, _) in entries.iter().enumerate() {
            let root = find(&mut parent, index);
            clusters.entry(root).or_default().push(index);
        }
        let mut groups: Vec<SimilarPasswordGroup> = clusters
            .into_values()
            .filter(|indices| indices.len() > 1)
            .map(|indices| {
                let mut members: Vec<SimilarEntry> = indices
                    .iter()
                    .map(|&index| {
                        let (uuid, title, username, _) = &entries[index];
                        SimilarEntry {
                            uuid: uuid.clone(),
                            title: title.clone(),
                            username: username.clone(),
                        }
                    })
                    .collect();
                members.sort_by(|a, b| a.title.cmp(&b.title));
                SimilarPasswordGroup { entries: members }
            })
            .collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.entries.len()));
        Ok(groups)
    }

    /// List entries whose expiry is in the past (recycle bin excluded), for
    /// the maintenance view. No secrets are included.
    pub fn expired_entries(&self) -> Result<Vec<ExpiredEntry>, String> {
        let db = self.require_db()?;
        let bin_id = recycle_bin_id(db);
        let now = chrono::Utc::now().naive_utc();
        let mut out = Vec::new();

        fn walk(
            group: &keepass::db::GroupRef<'_>,
            bin_id: Option<GroupId>,
            now: chrono::NaiveDateTime,
            out: &mut Vec<ExpiredEntry>,
        ) {
            if Some(group.id()) == bin_id {
                return;
            }
            for entry in group.entries() {
                let expired = entry.times.expires == Some(true)
                    && entry.times.expiry.is_some_and(|expiry| expiry < now);
                if expired {
                    out.push(ExpiredEntry {
                        uuid: entry.id().uuid().to_string(),
                        title: entry.get_title().unwrap_or_default().to_owned(),
                        username: entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                        url: entry.get(FIELD_URL).unwrap_or_default().to_owned(),
                        expires: entry.times.expiry.map(format_iso).unwrap_or_default(),
                    });
                }
            }
            for child in group.groups() {
                walk(&child, bin_id, now, out);
            }
        }
        walk(&db.root(), bin_id, now, &mut out);
        out.sort_by(|a, b| a.expires.cmp(&b.expires));
        Ok(out)
    }

    /// Vault-wide change timeline: every transition between consecutive
    /// snapshots of an entry (and each newest snapshot → current state) as one
    /// event, newest first. Recycle-bin entries are excluded and the result is
    /// capped so huge databases stay responsive; no secrets cross the wire.
    pub fn change_timeline(&self) -> Result<Vec<ChangeTimelineEvent>, String> {
        const MAX_EVENTS: usize = 500;
        let db = self.require_db()?;
        let bin_id = recycle_bin_id(db);
        let mut events: Vec<ChangeTimelineEvent> = Vec::new();

        fn walk(
            group: &keepass::db::GroupRef<'_>,
            bin_id: Option<GroupId>,
            events: &mut Vec<ChangeTimelineEvent>,
        ) {
            if Some(group.id()) == bin_id {
                return;
            }
            for entry in group.entries() {
                let count = entry
                    .history
                    .as_ref()
                    .map(|history| history.get_entries().len())
                    .unwrap_or(0);
                // History snapshots are stored newest first: transition t
                // pairs snapshot t (older) with the current entry for t == 0,
                // or with snapshot t-1 (newer) otherwise. The event time is
                // the newer side's last modification — when either side lacks
                // a timestamp the event cannot be placed on a timeline and is
                // skipped.
                for t in 0..count {
                    let Some(older) = entry.historical(t) else {
                        continue;
                    };
                    let (diff, title, username, time) = if t == 0 {
                        let Some(time) = entry.times.last_modification else {
                            continue;
                        };
                        (
                            history_diff(&older, &entry),
                            entry.get_title().unwrap_or_default().to_owned(),
                            entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                            format_iso(time),
                        )
                    } else {
                        let Some(newer) = entry.historical(t - 1) else {
                            continue;
                        };
                        let Some(time) = newer.times.last_modification else {
                            continue;
                        };
                        (
                            history_diff(&older, &newer),
                            newer.get_title().unwrap_or_default().to_owned(),
                            newer.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                            format_iso(time),
                        )
                    };
                    events.push(ChangeTimelineEvent {
                        uuid: entry.id().uuid().to_string(),
                        title,
                        username,
                        time,
                        diff,
                    });
                }
            }
            for child in group.groups() {
                walk(&child, bin_id, events);
            }
        }
        walk(&db.root(), bin_id, &mut events);
        events.sort_by(|a, b| b.time.cmp(&a.time));
        events.truncate(MAX_EVENTS);
        Ok(events)
    }

    /// Export all entries as CSV (passwords included) straight to a file.
    pub fn export_csv(&self, path: &str) -> Result<(), String> {
        let content = self.export_csv_content()?;
        write_csv_file(path, &content)
    }

    /// Build the CSV payload under the lock; the caller writes it outside
    /// the lock (see `write_csv_file`).
    pub(crate) fn export_csv_content(&self) -> Result<String, String> {
        let db = self.require_db()?;
        let mut lines = vec!["Group,Title,Username,Password,URL,Notes,TOTP,Favorite".to_owned()];

        fn walk(group: &keepass::db::GroupRef<'_>, group_path: &str, lines: &mut Vec<String>) {
            for entry in group.entries() {
                let favorite = if entry.get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE) {
                    "true"
                } else {
                    "false"
                };
                let row = [
                    escape_csv(group_path),
                    escape_csv(entry.get_title().unwrap_or_default()),
                    escape_csv(entry.get(FIELD_USERNAME).unwrap_or_default()),
                    escape_csv(entry.get(FIELD_PASSWORD).unwrap_or_default()),
                    escape_csv(entry.get(FIELD_URL).unwrap_or_default()),
                    escape_csv(entry.get(FIELD_NOTES).unwrap_or_default()),
                    escape_csv(entry.get_raw_otp_value().unwrap_or_default()),
                    escape_csv(favorite),
                ];
                lines.push(row.join(","));
            }
            for child in group.groups() {
                let child_path = if group_path.is_empty() {
                    child.name.clone()
                } else {
                    format!("{group_path} / {}", child.name)
                };
                walk(&child, &child_path, lines);
            }
        }
        walk(&db.root(), "", &mut lines);

        Ok(format!("\u{FEFF}{}\r\n", lines.join("\r\n")))
    }

    /// Export a self-contained, print-friendly HTML emergency sheet. When
    /// `include_passwords` is set, entry passwords are embedded and the sheet
    /// carries a visible plaintext warning.
    pub fn export_emergency_sheet(
        &self,
        path: &str,
        include_passwords: bool,
    ) -> Result<(), String> {
        let content = self.emergency_sheet_content(include_passwords)?;
        write_csv_file(path, &content)
    }

    /// Build the HTML payload under the lock; the caller writes it outside
    /// the lock (same pattern as `export_csv_content`).
    pub(crate) fn emergency_sheet_content(
        &self,
        include_passwords: bool,
    ) -> Result<String, String> {
        let db = self.require_db()?;
        type SheetRow = (String, String, String, String, String);
        type SheetSection = (String, Vec<SheetRow>);
        let mut sections: Vec<SheetSection> = Vec::new();

        fn walk(
            group: &keepass::db::GroupRef<'_>,
            group_path: &str,
            sections: &mut Vec<SheetSection>,
        ) {
            let rows = group
                .entries()
                .map(|entry| {
                    (
                        entry.get_title().unwrap_or_default().to_owned(),
                        entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                        entry.get(FIELD_PASSWORD).unwrap_or_default().to_owned(),
                        entry.get(FIELD_URL).unwrap_or_default().to_owned(),
                        entry.get(FIELD_NOTES).unwrap_or_default().to_owned(),
                    )
                })
                .collect::<Vec<_>>();
            if !rows.is_empty() {
                sections.push((group_path.to_owned(), rows));
            }
            for child in group.groups() {
                let child_path = if group_path.is_empty() {
                    child.name.clone()
                } else {
                    format!("{group_path} / {}", child.name)
                };
                walk(&child, &child_path, sections);
            }
        }
        walk(&db.root(), "", &mut sections);

        let mut html = String::from(
            "<!doctype html>\n<html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
             <title>SecPivot 应急表</title><style>\
             body{font-family:system-ui,-apple-system,'Segoe UI',sans-serif;margin:24px;color:#1a1a1a;}\
             h1{font-size:20px;margin:0 0 4px;} .meta{color:#666;font-size:12px;margin:0 0 16px;}\
             .warning{color:#b00020;border:1px solid #b00020;padding:8px 10px;border-radius:6px;margin:0 0 16px;font-size:13px;}\
             h2{font-size:15px;border-bottom:1px solid #ddd;padding-bottom:4px;margin:20px 0 8px;}\
             table{border-collapse:collapse;width:100%;margin-bottom:8px;}\
             th,td{border:1px solid #ddd;padding:5px 8px;font-size:12px;text-align:left;vertical-align:top;}\
             th{background:#f5f5f5;} .mono{font-family:Consolas,monospace;word-break:break-all;}\
             @media print{body{margin:10mm;} .warning{border-color:#b00020;color:#b00020;} a{color:inherit;}}\
             </style></head><body>",
        );
        html.push_str("<h1>SecPivot 应急表</h1>");
        html.push_str("<p class=\"meta\">导出时间：");
        html.push_str(&chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
        html.push_str(" · 共 ");
        let total: usize = sections.iter().map(|(_, rows)| rows.len()).sum();
        html.push_str(&total.to_string());
        html.push_str(" 个条目</p>");
        if include_passwords {
            html.push_str(
                "<p class=\"warning\">本文件包含明文密码！请妥善保管，使用后立即删除。</p>",
            );
        }
        for (group_path, rows) in &sections {
            let heading = if group_path.is_empty() {
                "根分组"
            } else {
                group_path
            };
            html.push_str("<h2>");
            html.push_str(&escape_html(heading));
            html.push_str("</h2><table><thead><tr><th>标题</th><th>用户名</th>");
            if include_passwords {
                html.push_str("<th>密码</th>");
            }
            html.push_str("<th>网址</th><th>备注</th></tr></thead><tbody>");
            for (title, username, password, url, notes) in rows {
                html.push_str("<tr><td>");
                html.push_str(&escape_html(title));
                html.push_str("</td><td>");
                html.push_str(&escape_html(username));
                html.push_str("</td>");
                if include_passwords {
                    html.push_str("<td class=\"mono\">");
                    html.push_str(&escape_html(password));
                    html.push_str("</td>");
                }
                html.push_str("<td>");
                if url.is_empty() {
                    html.push_str("<span></span>");
                } else {
                    html.push_str("<a href=\"");
                    html.push_str(&escape_html(url));
                    html.push_str("\">");
                    html.push_str(&escape_html(url));
                    html.push_str("</a>");
                }
                html.push_str("</td><td>");
                html.push_str(&escape_html(notes));
                html.push_str("</td></tr>");
            }
            html.push_str("</tbody></table>");
        }
        html.push_str("</body></html>\n");
        Ok(html)
    }

    /// Export all entries as a KeePass 2.x XML file (passwords included).
    pub fn export_xml(&self, path: &str) -> Result<(), String> {
        let content = zeroize::Zeroizing::new(self.export_xml_content()?);
        write_csv_file(path, &content)
    }

    /// Complete PlainXml export stays native; the existing command writes only
    /// after this succeeds, outside the session lock and after UI consent.
    pub(crate) fn export_xml_content(&self) -> Result<String, String> {
        let bytes = self
            .require_db()?
            .export_plain_xml()
            .map_err(|_| "无法导出 XML：内容、日期或附件无法完整表示，原值已保留。".to_owned())?;
        String::from_utf8(bytes).map_err(|_| "无法导出 XML：编码无效。".to_owned())
    }
}

/// HTML-escape text for the emergency sheet (never inject markup).
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Whether `a` and `b` are at most `k` edits apart (Levenshtein with early
/// exit; `None` when the DP exceeds the bound).
fn levenshtein_at_most(a: &str, b: &str, k: usize) -> bool {
    let a: Zeroizing<Vec<char>> = Zeroizing::new(a.chars().collect());
    let b: Zeroizing<Vec<char>> = Zeroizing::new(b.chars().collect());
    if a.len().abs_diff(b.len()) > k {
        return false;
    }
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut curr = vec![0usize; b.len() + 1];
    for i in 1..=a.len() {
        curr[0] = i;
        let mut row_min = usize::MAX;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let value = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
            curr[j] = value;
            row_min = row_min.min(value);
        }
        if row_min > k {
            return false;
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b.len()] <= k
}

/// MIME type for raster image attachments that can preview in memory.
fn preview_image_mime(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    match lower.rsplit('.').next() {
        Some("png") => Some("image/png"),
        Some("jpg") | Some("jpeg") => Some("image/jpeg"),
        Some("gif") => Some("image/gif"),
        Some("webp") => Some("image/webp"),
        Some("bmp") => Some("image/bmp"),
        _ => None,
    }
}

/// Extensions whose content is previewed as text (never executed).
fn is_preview_text_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    matches!(
        ext,
        "txt"
            | "md"
            | "log"
            | "json"
            | "xml"
            | "csv"
            | "yml"
            | "yaml"
            | "toml"
            | "ini"
            | "cfg"
            | "conf"
            | "html"
            | "htm"
            | "css"
            | "js"
            | "ts"
            | "rs"
            | "py"
            | "sh"
            | "bat"
            | "ps1"
    )
}
