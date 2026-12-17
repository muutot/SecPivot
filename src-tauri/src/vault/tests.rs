use super::helpers::{save_database, wipe_secret_bytes, wipe_secret_string};
use crate::crypto::otp;
use crate::util::url_host;
use crate::vault::helpers::otp_kind_name;
use keepass::config::OuterCipherConfig;
use keepass::db::Icon;
use keepass::DatabaseKey;

#[path = "merge_history_tests.rs"]
mod merge_history_tests;

#[path = "merge_times_tests.rs"]
mod merge_times_tests;

#[path = "history_metadata_tests.rs"]
mod history_metadata_tests;

#[path = "history_attachment_diff_tests.rs"]
mod history_attachment_diff_tests;

fn kdf_overflow_fixtures() -> [&'static [u8]; 2] {
    [
        include_bytes!("../../../tests/fixtures/kdf-overflow-iterations.kdbx"),
        include_bytes!("../../../tests/fixtures/kdf-overflow-memory.kdbx"),
    ]
}

#[test]
fn kdf_overflow_local_open_refuses_unrepresentable_parameters_without_replacing_session() {
    for bytes in kdf_overflow_fixtures() {
        let dir = TempDir::new().unwrap();
        let (mut session, _) = create_session(&dir);
        let before = session.require_db().unwrap().clone();
        let state = session.state().unwrap().unwrap();
        let path = dir.path().join("overflow.kdbx");
        std::fs::write(&path, bytes).unwrap();
        assert!(
            session.open(&path, "synthetic-only", None).is_err(),
            "unrepresentable KDF parameters were accepted by local open"
        );
        assert_eq!(session.require_db().unwrap(), &before);
        let after = session.state().unwrap().unwrap();
        assert_eq!(
            (after.path, after.dirty, after.revision),
            (state.path, state.dirty, state.revision)
        );
    }
}

#[test]
fn kdf_overflow_remote_open_refuses_parameters_before_mirror_or_session_replacement() {
    for bytes in kdf_overflow_fixtures() {
        let dir = TempDir::new().unwrap();
        let (mut session, _) = create_session(&dir);
        let before = session.require_db().unwrap().clone();
        let state = session.state().unwrap().unwrap();
        let storage = crate::remote::MemoryStorage::default();
        storage.put("overflow.kdbx", bytes).unwrap();
        let mirror = dir.path().join("mirror");
        assert!(
            session
                .open_remote(
                    Arc::new(storage.clone()),
                    "overflow.kdbx",
                    "synthetic-only",
                    None,
                    RemoteMode::SaveLocal,
                    &mirror,
                    3,
                    DEFAULT_BACKUP_TEMPLATE
                )
                .is_err(),
            "unrepresentable KDF parameters were accepted by remote open"
        );
        assert_eq!(session.require_db().unwrap(), &before);
        let after = session.state().unwrap().unwrap();
        assert_eq!(
            (after.path, after.dirty, after.revision),
            (state.path, state.dirty, state.revision)
        );
        assert!(!mirror.exists());
        assert_eq!(storage.get("overflow.kdbx").unwrap(), bytes);
    }
}

#[test]
fn kdf_overflow_save_refuses_parameters_without_publishing_a_reduced_cost_file() {
    for memory_overflow in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let saved = std::fs::read(&path).unwrap();
        session.require_db_mut().unwrap().config.kdf_config =
            keepass::config::KdfConfig::Argon2id {
                iterations: if memory_overflow { 1 } else { (1u64 << 32) + 1 },
                memory: if memory_overflow {
                    ((1u64 << 32) + 64) * 1024
                } else {
                    64 * 1024
                },
                parallelism: 1,
                version: argon2::Version::Version13,
            };
        assert!(
            session.save().is_err(),
            "unrepresentable KDF cost was silently reduced and published"
        );
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        let mut reopened = VaultSession::default();
        reopened.open(&path, "master-password", None).unwrap();
        assert!(matches!(
            reopened.require_db().unwrap().config.kdf_config,
            keepass::config::KdfConfig::Aes { .. }
        ));
    }
}

fn compute_totp_at(seed: &str, unix_time: u64) -> Result<TotpCode, String> {
    let spec = otp::parse_totp_seed(seed)?;
    let code = otp::compute(&spec, unix_time)?;
    Ok(TotpCode {
        code: code.code,
        kind: otp_kind_name(code.kind).to_owned(),
        valid_for: code.valid_for,
        period: code.period,
        counter: code.counter,
    })
}
use super::serialize::{icon_to_data_url, parse_expiry};
use super::*;
use crate::bridge::BridgeHost;
use crate::rpc::{RpcError, RpcHost, RpcLoginWrite};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use tempfile::TempDir;

#[cfg(desktop)]
include!("rpc_owned_fields_tests.rs");

fn create_session(dir: &TempDir) -> (VaultSession, std::path::PathBuf) {
    let path = dir.path().join("test.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "master-password", "Aes", "Aes256", "None", None)
        .unwrap();
    (session, path)
}

/// KeePass `Entry → Data Exchange`: copying entries to the clipboard and
/// pasting them back into a group creates **new** entries with fresh UUIDs
/// (KeePass `AddEntry(…, bAllowNewUuid)`), carrying the fields, the protected
/// flag and the attachment. Uses the crate-wide clipboard guard and the
/// usability probe shared with the platform/command tests: a private lock
/// left this test free to interleave with them, and a headless station has
/// no clipboard to assert against at all. Requires explicit live opt-in before
/// any shared clipboard I/O, like the other native clipboard tests.
#[test]
#[cfg(target_os = "windows")]
fn entry_exchange_copy_then_paste_creates_a_new_entry() {
    if std::env::var("SECPIVOT_CLIPBOARD_LIVE").as_deref() != Ok("1") {
        eprintln!("skip: live clipboard requires SECPIVOT_CLIPBOARD_LIVE=1");
        return;
    }
    use crate::platform::clipboard::tests::{
        clipboard_is_usable, lock_clipboard, restore_clipboard,
    };
    let _guard = lock_clipboard();
    let saved = crate::platform::clipboard::read_clipboard_text()
        .ok()
        .flatten();
    if !clipboard_is_usable("secpivot-exchange-probe") {
        eprintln!("no interactive clipboard on this station; skipping exchange assertions");
        restore_clipboard(saved);
        return;
    }
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "GitHub".into(),
            username: "octocat".into(),
            password: "s3cret".into(),
            url: "https://github.com".into(),
            notes: "note".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: Some("work".into()),
            custom_fields: vec![CustomField {
                name: "PIN".into(),
                value: "1234".into(),
                protected: false,
            }],
            attachments: vec![AttachmentInput {
                name: "a.txt".into(),
                data: Some(BASE64.encode(b"body")),
            }],
        })
        .unwrap();
    let before = session.state().unwrap().expect("open session");
    let source_uuid = before
        .root
        .entries
        .last()
        .expect("entry added")
        .uuid
        .clone();

    assert_eq!(
        session.copy_entries_to_exchange(std::slice::from_ref(&source_uuid), false),
        Ok(1)
    );

    // Paste into a fresh group so the new entry is unambiguously ours.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: None,
            name: "Pasted".into(),
            icon: None,
        })
        .unwrap();
    let group_uuid = state
        .root
        .children
        .iter()
        .find(|group| group.name == "Pasted")
        .expect("new group present in the snapshot")
        .uuid
        .clone();
    let (uuids, _state) = session.paste_entries_from_exchange(&group_uuid).unwrap();
    assert_eq!(uuids.len(), 1, "one copied entry yields one pasted entry");
    assert_ne!(
        uuids[0], source_uuid,
        "a paste must not reuse the source UUID"
    );

    let after = session.state().unwrap().expect("open session");
    let pasted = after
        .root
        .children
        .iter()
        .find(|group| group.name == "Pasted")
        .and_then(|group| group.entries.iter().find(|entry| entry.uuid == uuids[0]))
        .expect("pasted entry present in the snapshot");
    assert_eq!(pasted.title, "GitHub");
    assert_eq!(pasted.username, "octocat");
    assert_eq!(pasted.url, "https://github.com");
    assert_eq!(pasted.notes, "note");
    assert!(pasted.has_password, "the password is never in the snapshot");
    assert!(!pasted.has_totp);
    assert_eq!(pasted.tags.as_deref(), Some("work"));
    assert_eq!(pasted.attachments.len(), 1);
    assert_eq!(pasted.attachments[0].name, "a.txt");
    // The protected password survives the round-trip and is still protected.
    assert_eq!(session.get_entry_password(&uuids[0]), Ok("s3cret".into()));
    assert!(after.dirty, "a paste is an unsaved change");
    restore_clipboard(saved);
}

/// KeePass "Download Favicons": jobs are grouped by URL host, fetched
/// bytes land in the database as custom icons on every entry of that
/// host, and survive a save + reopen round-trip.
#[test]
fn apply_favicons_persists_custom_icon_across_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    for (title, url) in [
        ("Login", "https://example.com/login"),
        ("Other", "https://example.com/other"),
    ] {
        session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: title.into(),
                username: "u".into(),
                password: "p".into(),
                url: url.into(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();
    }
    let jobs = session.favicon_jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].host, "example.com");
    assert_eq!(jobs[0].entry_uuids.len(), 2);

    let bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    session
        .apply_favicons(
            &jobs,
            vec![FaviconFetch {
                host: "example.com".into(),
                bytes: bytes.clone(),
            }],
        )
        .unwrap();
    session.save().unwrap();
    drop(session);

    let mut session = VaultSession::default();
    session.open(&path, "master-password", None).unwrap();
    let db = session.require_db().unwrap();
    let mut icon_datas = Vec::new();
    for entry in db.root().entries() {
        match entry.icon().cloned() {
            Some(Icon::Custom(id)) => icon_datas.push(db.custom_icon(id).unwrap().data.clone()),
            _ => panic!("entry should reference a custom icon"),
        }
    }
    assert_eq!(icon_datas, vec![bytes.clone(), bytes.clone()]);
}

/// Applying favicon bytes writes real database content, so the session must
/// be marked dirty: with auto-save off the change is only persisted by an
/// explicit save, and the UI shows the unsaved state until then.
#[test]
fn apply_favicons_marks_session_dirty_until_saved() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com/login".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    // The entry was just added; make sure the dirty flag reflects the
    // favicon application, not the add.
    session.save().unwrap();
    assert!(!session.state().unwrap().unwrap().dirty);

    let jobs = session.favicon_jobs().unwrap();
    session
        .apply_favicons(
            &jobs,
            vec![FaviconFetch {
                host: "example.com".into(),
                bytes: vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A],
            }],
        )
        .unwrap();
    assert!(session.state().unwrap().unwrap().dirty);

    session.save().unwrap();
    assert!(!session.state().unwrap().unwrap().dirty);
}

/// A no-op download (nothing fetched / nothing matched) must not dirty the
/// session, so manual-save mode never shows a phantom unsaved state.
#[test]
fn apply_favicons_without_changes_keeps_session_clean() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com/login".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    session.save().unwrap();
    assert!(!session.state().unwrap().unwrap().dirty);

    let jobs = session.favicon_jobs().unwrap();
    // Fetched bytes for a host with no job and bytes identical to nothing:
    // neither case may mark the session dirty.
    session.apply_favicons(&jobs, vec![]).unwrap();
    assert!(!session.state().unwrap().unwrap().dirty);
    session
        .apply_favicons(
            &jobs,
            vec![FaviconFetch {
                host: "other-host.example".into(),
                bytes: vec![1, 2, 3],
            }],
        )
        .unwrap();
    assert!(!session.state().unwrap().unwrap().dirty);
}

/// Full snapshots carry the authoritative custom-icon map (including a
/// non-empty one), while mutation results omit it so favorites/expansion/CRUD
/// no longer re-transmit every favicon over IPC.
#[test]
fn light_mutation_snapshots_omit_custom_icons() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com/login".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let jobs = session.favicon_jobs().unwrap();
    session
        .apply_favicons(
            &jobs,
            vec![FaviconFetch {
                host: "example.com".into(),
                bytes: vec![1, 2, 3],
            }],
        )
        .unwrap();
    let full = session.state().unwrap().unwrap();
    assert!(full
        .custom_icons
        .as_ref()
        .is_some_and(|icons| !icons.is_empty()));
    let uuid = full.root.entries.last().unwrap().uuid.clone();
    let mutated = session.toggle_favorite(&uuid).unwrap();
    assert!(mutated.custom_icons.is_none());
    assert!(mutated.revision > full.revision);
}

/// Favorite toggling returns only the delta (revision + affected entry) and
/// never rebuilds/serializes the tree; the next full snapshot reflects it.
#[test]
fn favorite_delta_skips_tree_rebuild() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com/login".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();
    let before = state.revision;
    let delta = session.toggle_favorite_delta(&uuid).unwrap();
    match delta {
        MutationDelta::Favorite {
            revision,
            uuid: delta_uuid,
            favorite,
            ..
        } => {
            assert_eq!(delta_uuid, uuid);
            assert!(favorite);
            assert!(revision > before);
        }
        other => panic!("expected favorite delta, got {other:?}"),
    }
    let state = session.state().unwrap().unwrap();
    assert!(state.root.entries.last().unwrap().favorite);
}

/// Group expansion returns a uuid→expanded map delta; unknown uuids abort
/// atomically without marking the vault dirty.
#[test]
fn group_expand_delta_maps_uuids_and_bumps_revision() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: None,
        })
        .unwrap();
    let mail_uuid = state.root.children[0].uuid.clone();
    let before = state.revision;
    let delta = session
        .set_groups_expanded_delta(std::slice::from_ref(&mail_uuid), false)
        .unwrap();
    match delta {
        MutationDelta::GroupsExpanded {
            revision, groups, ..
        } => {
            assert!(revision > before);
            assert_eq!(groups.get(&mail_uuid), Some(&false));
        }
        other => panic!("expected groups-expanded delta, got {other:?}"),
    }
    let state_after_ok = session.state().unwrap().unwrap();
    assert!(!state_after_ok.root.children[0].is_expanded);
    let revision_after_ok = state_after_ok.revision;

    let unknown = "00000000-0000-0000-0000-000000000000".to_owned();
    assert!(session
        .set_groups_expanded_delta(&[mail_uuid, unknown], true)
        .is_err());
    let state_after_fail = session.state().unwrap().unwrap();
    assert_eq!(state_after_fail.revision, revision_after_ok);
    assert_eq!(state_after_fail.dirty, state_after_ok.dirty);
}

/// Entry Auto-Type config (enabled/default sequence/window associations)
/// round-trips through save + reopen.
#[test]
fn entry_autotype_round_trips_save_and_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com/login".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();
    session
        .update_entry_autotype(
            &uuid,
            &EntryAutoTypeInput {
                enabled: true,
                default_sequence: Some("{USERNAME}{ENTER}{PASSWORD}{ENTER}".into()),
                associations: vec![AutoTypeAssociationDto {
                    window: "GitHub*".into(),
                    sequence: "{TAB}{PASSWORD}{ENTER}".into(),
                }],
            },
        )
        .unwrap();
    let state = session.state().unwrap().unwrap();
    let autotype = state
        .root
        .entries
        .last()
        .unwrap()
        .autotype
        .as_ref()
        .unwrap();
    assert!(autotype.enabled);
    assert_eq!(
        autotype.default_sequence.as_deref(),
        Some("{USERNAME}{ENTER}{PASSWORD}{ENTER}")
    );
    assert_eq!(autotype.associations.len(), 1);
    assert_eq!(autotype.associations[0].window, "GitHub*");

    session.save().unwrap();
    drop(session);
    let mut session = VaultSession::default();
    session.open(&path, "master-password", None).unwrap();
    let state = session.state().unwrap().unwrap();
    let autotype = state
        .root
        .entries
        .last()
        .unwrap()
        .autotype
        .as_ref()
        .unwrap();
    assert_eq!(
        autotype.default_sequence.as_deref(),
        Some("{USERNAME}{ENTER}{PASSWORD}{ENTER}")
    );
    assert_eq!(autotype.associations[0].sequence, "{TAB}{PASSWORD}{ENTER}");
}

/// Group Auto-Type settings persist and gate descendants via the existing
/// inheritance resolution.
#[test]
fn group_autotype_round_trip_and_inheritance() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: None,
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    session
        .update_group_autotype(
            &group_uuid,
            &GroupAutoTypeInput {
                enabled: Some(false),
                default_sequence: Some("{USERNAME}{TAB}{PASSWORD}{ENTER}".into()),
            },
        )
        .unwrap();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "Mail Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://mail.example.com".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let entry_uuid = state.root.children[0].entries.last().unwrap().uuid.clone();
    assert_eq!(
        session.resolve_autotype_sequence(&entry_uuid).unwrap(),
        None,
        "group-disabled AutoType must disable descendants"
    );
    session
        .update_group_autotype(
            &group_uuid,
            &GroupAutoTypeInput {
                enabled: Some(true),
                default_sequence: None,
            },
        )
        .unwrap();
    assert_eq!(
        session
            .resolve_autotype_sequence(&entry_uuid)
            .unwrap()
            .as_deref(),
        Some("{USERNAME}{TAB}{PASSWORD}{ENTER}")
    );
}

#[test]
fn group_autotype_missing_or_null_enabled_restores_inheritance_after_reopen() {
    for root in [false, true] {
        for input in [
            serde_json::json!({"defaultSequence":"{USERNAME}{ENTER}"}),
            serde_json::json!({"enabled":null,"defaultSequence":"{USERNAME}{ENTER}"}),
        ] {
            let dir = TempDir::new().unwrap();
            let (mut session, path) = create_session(&dir);
            let state = session
                .add_group(&GroupInput {
                    parent_uuid: Some(ROOT_GROUP_UUID.into()),
                    name: "Synthetic inheritance".into(),
                    icon: None,
                })
                .unwrap();
            let child = state.root.children[0].uuid.clone();
            let uuid = if root {
                ROOT_GROUP_UUID.to_owned()
            } else {
                child.clone()
            };
            let state = session
                .add_entry(&entry_input(&child, "Synthetic child", "", "", ""))
                .unwrap();
            let entry_uuid = state.root.children[0].entries[0].uuid.clone();
            session
                .update_group_autotype(
                    &uuid,
                    &GroupAutoTypeInput {
                        enabled: Some(false),
                        default_sequence: None,
                    },
                )
                .unwrap();
            assert!(session
                .resolve_autotype_sequence(&entry_uuid)
                .unwrap()
                .is_none());
            let patch: GroupAutoTypeInput = serde_json::from_value(input).unwrap();
            session.update_group_autotype(&uuid, &patch).unwrap();
            session.save().unwrap();
            session.close();
            session.open(&path, "master-password", None).unwrap();
            let db = session.require_db().unwrap();
            let group = if root {
                db.root()
            } else {
                db.group(super::helpers::parse_group_id(&uuid).unwrap())
                    .unwrap()
            };
            assert_eq!(group.enable_autotype, None);
            assert_eq!(
                session
                    .resolve_autotype_sequence(&entry_uuid)
                    .unwrap()
                    .as_deref(),
                Some("{USERNAME}{ENTER}")
            );
        }
    }
}

#[derive(Clone, Copy)]
enum SyntheticGroupEdit {
    Rename,
    Icon,
    Meta,
    AutoType,
    Tags,
}

#[test]
fn group_rename_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Rename, false, true);
}

#[test]
fn group_icon_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Icon, false, true);
}

#[test]
fn group_metadata_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Meta, false, true);
}

#[test]
fn root_metadata_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Meta, true, true);
}

#[test]
fn group_autotype_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::AutoType, false, true);
}

#[test]
fn root_autotype_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::AutoType, true, true);
}

#[test]
fn group_tags_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Tags, false, true);
}

#[test]
fn root_tags_updates_time_and_merges_after_reopen() {
    assert_group_edit_time(SyntheticGroupEdit::Tags, true, true);
}

#[test]
fn group_tags_clear_merges_after_reopen() {
    for root in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let state = session
            .add_group(&GroupInput {
                parent_uuid: Some(ROOT_GROUP_UUID.into()),
                name: "Synthetic tagged".into(),
                icon: None,
            })
            .unwrap();
        let uuid = if root {
            ROOT_GROUP_UUID.to_owned()
        } else {
            state.root.children[0].uuid.clone()
        };
        let id = if root {
            session.require_db().unwrap().root().id()
        } else {
            super::helpers::parse_group_id(&uuid).unwrap()
        };
        session
            .update_group_meta(&uuid, None, Some("old-tag".into()), None)
            .unwrap();
        session
            .require_db_mut()
            .unwrap()
            .group_mut(id)
            .unwrap()
            .times
            .last_modification = Some(merge_ts(10));
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let baseline = session.require_db().unwrap().clone();
        session
            .update_group_meta(&uuid, None, Some(String::new()), None)
            .unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let current = session.require_db().unwrap();
        assert!(current.group(id).unwrap().tags.is_empty());
        for (local, remote) in [(&baseline, current), (current, &baseline)] {
            let merged = merge_databases(local, remote).unwrap();
            assert_merged_group_tags_reopen(&merged, current, &[id]);
        }
    }
}

#[test]
fn group_tags_new_subtree_merges_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let baseline = session.require_db().unwrap().clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.into()),
            name: "Synthetic parent".into(),
            icon: None,
        })
        .unwrap();
    let parent = state.root.children[0].uuid.clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(parent.clone()),
            name: "Synthetic child".into(),
            icon: None,
        })
        .unwrap();
    let child = state.root.children[0].children[0].uuid.clone();
    for (uuid, tags) in [(&parent, "parent-tag"), (&child, "child-tag,second-tag")] {
        session
            .update_group_meta(uuid, None, Some(tags.into()), None)
            .unwrap();
    }
    let ids = [
        super::helpers::parse_group_id(&parent).unwrap(),
        super::helpers::parse_group_id(&child).unwrap(),
    ];
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let current = session.require_db().unwrap();
    for (local, remote) in [(&baseline, current), (current, &baseline)] {
        let merged = merge_databases(local, remote).unwrap();
        assert_merged_group_tags_reopen(&merged, current, &ids);
        assert_eq!(merged.group(ids[1]).unwrap().parent().unwrap().id(), ids[0]);
    }
}

#[test]
fn group_tags_equal_time_divergence_remains_a_merge_error() {
    let (base, _) = merge_base_db();
    let mut source = base.clone();
    source.root_mut().tags = vec!["synthetic-divergence".into()];
    assert!(merge_databases(&base, &source).is_err());
    assert!(merge_databases(&source, &base).is_err());
}

#[test]
fn group_tags_deleted_group_is_not_recreated() {
    let (mut base, _) = merge_base_db();
    let id = {
        let mut root = base.root_mut();
        let mut group = root.add_group();
        group.tags = vec!["synthetic-deleted".into()];
        group.times.last_modification = Some(merge_ts(20));
        group.id()
    };
    let mut deleted = base.clone();
    deleted.group_mut(id).unwrap().remove();
    deleted
        .deleted_objects
        .insert(id.uuid(), Some(merge_ts(40)));
    for (local, remote) in [(&deleted, &base), (&base, &deleted)] {
        let merged = merge_databases(local, remote).unwrap();
        assert!(merged.group(id).is_none());
        assert_eq!(
            merged.deleted_objects.get(&id.uuid()),
            Some(&Some(merge_ts(40)))
        );
    }
}

fn assert_merged_group_tags_reopen(
    merged: &Database,
    expected: &Database,
    ids: &[keepass::db::GroupId],
) {
    for id in ids {
        assert_eq!(
            merged.group(*id).unwrap().tags,
            expected.group(*id).unwrap().tags
        );
    }
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("merged.kdbx");
    save_database(
        merged,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    let reopened = session.require_db().unwrap();
    for id in ids {
        assert_eq!(
            reopened.group(*id).unwrap().tags,
            expected.group(*id).unwrap().tags
        );
        assert_eq!(
            reopened.group(*id).unwrap().times.last_modification,
            expected.group(*id).unwrap().times.last_modification
        );
    }
}

fn apply_synthetic_group_edit(session: &mut VaultSession, uuid: &str, edit: SyntheticGroupEdit) {
    match edit {
        SyntheticGroupEdit::Rename => {
            session.rename_group(uuid, " Synthetic renamed ").unwrap();
        }
        SyntheticGroupEdit::Icon => {
            session.set_group_icon(uuid, Some(4)).unwrap();
        }
        SyntheticGroupEdit::Meta => {
            session
                .update_group_meta(uuid, Some(" Synthetic note ".into()), None, Some(false))
                .unwrap();
        }
        SyntheticGroupEdit::AutoType => {
            session
                .update_group_autotype(
                    uuid,
                    &GroupAutoTypeInput {
                        enabled: Some(false),
                        default_sequence: Some(" {USERNAME}{ENTER} ".into()),
                    },
                )
                .unwrap();
        }
        SyntheticGroupEdit::Tags => {
            session
                .update_group_meta(uuid, None, Some(" alpha, beta ".into()), None)
                .unwrap();
        }
    }
}

fn assert_group_edit_time(edit: SyntheticGroupEdit, root: bool, check_merge: bool) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.into()),
            name: "Synthetic parent".into(),
            icon: None,
        })
        .unwrap();
    let parent = state.root.children[0].uuid.clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(parent),
            name: "Synthetic child".into(),
            icon: None,
        })
        .unwrap();
    let uuid = if root {
        ROOT_GROUP_UUID.to_owned()
    } else {
        state.root.children[0].children[0].uuid.clone()
    };
    let id = if root {
        session.require_db().unwrap().root().id()
    } else {
        super::helpers::parse_group_id(&uuid).unwrap()
    };
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db.group_mut(id).unwrap();
        group.times.creation = Some(merge_ts(0));
        group.times.last_access = Some(merge_ts(0));
        group.times.last_modification = Some(merge_ts(10));
        group.times.location_changed = None;
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let baseline = session.require_db().unwrap().clone();
    apply_synthetic_group_edit(&mut session, &uuid, edit);
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let current = session.require_db().unwrap();
    if check_merge {
        for (local, remote) in [(&baseline, current), (current, &baseline)] {
            let result = merge_databases(local, remote);
            assert!(result.is_ok(), "one-sided group edit must merge");
            let merged = result.unwrap();
            let group = merged.group(id).unwrap();
            let expected = current.group(id).unwrap();
            assert!(group.name == expected.name);
            assert!(group.notes == expected.notes);
            assert!(group.icon() == expected.icon());
            assert!(group.tags == expected.tags);
            if matches!(edit, SyntheticGroupEdit::Tags) {
                assert_merged_group_tags_reopen(&merged, current, &[id]);
            }
            assert_eq!(group.enable_searching, expected.enable_searching);
            assert_eq!(group.enable_autotype, expected.enable_autotype);
            assert!(group.default_autotype_sequence == expected.default_autotype_sequence);
        }
    } else {
        assert_eq!(
            current.group(id).unwrap().tags,
            vec!["alpha".to_owned(), "beta".to_owned()]
        );
    }
    assert!(
        current.group(id).unwrap().times.last_modification > Some(merge_ts(10)),
        "group edit must refresh its modification time"
    );
    // Normalize the same input against persisted values; a fixed old time
    // prevents clock precision from masking an unconditional timestamp write.
    session
        .require_db_mut()
        .unwrap()
        .group_mut(id)
        .unwrap()
        .times
        .last_modification = Some(merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    apply_synthetic_group_edit(&mut session, &uuid, edit);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(id)
            .unwrap()
            .times
            .last_modification,
        Some(merge_ts(20))
    );
}

#[test]
fn group_meta_notes_tags_search_round_trip() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Work".into(),
            icon: None,
        })
        .unwrap();
    let uuid = state.root.children[0].uuid.clone();

    // Set notes/tags and exclude the group from search.
    let updated = session
        .update_group_meta(
            &uuid,
            Some("shared vault".into()),
            Some("dev, web".into()),
            Some(false),
        )
        .unwrap();
    let group = updated
        .root
        .children
        .iter()
        .find(|g| g.uuid == uuid)
        .unwrap();
    assert_eq!(group.notes.as_deref(), Some("shared vault"));
    assert_eq!(group.tags.as_deref(), Some("dev, web"));
    assert!(!group.enable_searching);

    // Clear notes/tags and re-enable search; absent fields keep values.
    let updated = session
        .update_group_meta(&uuid, Some(String::new()), Some(String::new()), Some(true))
        .unwrap();
    let group = updated
        .root
        .children
        .iter()
        .find(|g| g.uuid == uuid)
        .unwrap();
    assert!(group.notes.is_none());
    assert!(group.tags.is_none());
    assert!(group.enable_searching);

    // The root group accepts meta too.
    let updated = session
        .update_group_meta(ROOT_GROUP_UUID, Some("root note".into()), None, None)
        .unwrap();
    assert_eq!(updated.root.notes.as_deref(), Some("root note"));

    // Save + reopen keeps the group meta.
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let group = state.root.children.iter().find(|g| g.uuid == uuid).unwrap();
    assert!(group.notes.is_none());
    assert!(group.tags.is_none());
    assert!(group.enable_searching);
    assert_eq!(state.root.notes.as_deref(), Some("root note"));
}

/// Global-hotkey resolution picks the first matching window association
/// before falling back to the entry/group default sequence.
#[test]
fn window_association_picks_sequence() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();
    session
        .update_entry_autotype(
            &uuid,
            &EntryAutoTypeInput {
                enabled: true,
                default_sequence: Some("{USERNAME}{ENTER}".into()),
                associations: vec![
                    AutoTypeAssociationDto {
                        window: "GitHub*".into(),
                        sequence: "{TAB}{PASSWORD}{ENTER}".into(),
                    },
                    AutoTypeAssociationDto {
                        window: "*Mail*".into(),
                        sequence: "{PASSWORD}{ENTER}".into(),
                    },
                ],
            },
        )
        .unwrap();

    assert!(VaultSession::window_title_matches(
        "GitHub*",
        "GitHub - Home"
    ));
    assert!(VaultSession::window_title_matches(
        "*Mail*",
        "Inbox - Mail Client"
    ));
    assert!(!VaultSession::window_title_matches(
        "GitHub*",
        "Mail Client"
    ));

    assert_eq!(
        session
            .resolve_autotype_sequence_for_window(&uuid, "GitHub - Home")
            .unwrap()
            .as_deref(),
        Some("{TAB}{PASSWORD}{ENTER}")
    );
    assert_eq!(
        session
            .resolve_autotype_sequence_for_window(&uuid, "Mail Client")
            .unwrap()
            .as_deref(),
        Some("{PASSWORD}{ENTER}")
    );
    assert_eq!(
        session
            .resolve_autotype_sequence_for_window(&uuid, "Other Window")
            .unwrap()
            .as_deref(),
        Some("{USERNAME}{ENTER}")
    );
}

/// Global-hotkey multi-match returns every scoring entry (recycle-bin
/// entries excluded), best first.
#[test]
fn autotype_match_candidates_returns_sorted_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    for (title, url) in [
        ("GitHub", "https://github.com"),
        ("GitHub", "https://github.com"),
        ("Mail", "https://mail.example.com"),
    ] {
        session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: title.into(),
                username: "u".into(),
                password: "p".into(),
                url: url.into(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();
    }
    // A matching entry inside the recycle bin must never be offered.
    let state = session.state().unwrap().unwrap();
    let entry_uuid = state.root.entries[1].uuid.clone();
    session.delete_entry(&entry_uuid).unwrap();

    let candidates = session.autotype_match_candidates("GitHub - Home").unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].title, "GitHub");
    assert!(!candidates.iter().any(|c| c.uuid == entry_uuid));
}

/// Database settings read the current KDF/cipher/compression/history/recycle
/// flags, including the closed-session `None` case.
#[test]
fn database_settings_reports_current_config() {
    assert!(VaultSession::default()
        .database_settings()
        .unwrap()
        .is_none());

    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.kdf, "Aes");
    assert_eq!(settings.cipher, "Aes256");
    assert_eq!(settings.compression, "None");
    assert!(settings.recycle_bin_enabled);
    assert_eq!(settings.history_max_items, None);

    {
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_items = Some(3);
        db.meta.recyclebin_enabled = Some(false);
    }
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_items, Some(3));
    assert!(!settings.recycle_bin_enabled);

    session.require_db_mut().unwrap().config.outer_cipher_config = OuterCipherConfig::Twofish;
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.cipher, "Twofish");

    let path = dir.path().join("argon.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "master-password", "Argon2", "ChaCha20", "Gzip", None)
        .unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.kdf, "Argon2");
    assert_eq!(settings.cipher, "ChaCha20");
    assert_eq!(settings.compression, "Gzip");
}

/// Existing Twofish databases remain writable when a settings patch omits
/// the cipher, so compatibility does not force an implicit migration.
#[test]
fn existing_twofish_database_survives_meta_update_and_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session.require_db_mut().unwrap().config.outer_cipher_config = OuterCipherConfig::Twofish;
    session.mark_dirty();
    session.save().unwrap();

    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_items: Some(Some(4)),
            ..Default::default()
        })
        .unwrap();
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    let settings = reopened.database_settings().unwrap().unwrap();
    assert_eq!(settings.cipher, "Twofish");
    assert_eq!(settings.history_max_items, Some(4));
}

/// Database-setting writes persist through save/reopen and explicit `null`
/// resets history/recycle flags to KeePass defaults.
#[test]
fn update_database_settings_persists_history_and_recycle_flag() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_items: Some(Some(5)),
            recycle_bin_enabled: Some(Some(false)),
            ..Default::default()
        })
        .unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_items, Some(5));
    assert!(!settings.recycle_bin_enabled);

    session.save().unwrap();
    drop(session);
    let mut session = VaultSession::default();
    session.open(&path, "master-password", None).unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_items, Some(5));
    assert!(!settings.recycle_bin_enabled);

    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_items: Some(None),
            recycle_bin_enabled: Some(None),
            ..Default::default()
        })
        .unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_items, None);
    assert!(settings.recycle_bin_enabled);
}

/// KDF/cipher/compression changes re-encrypt the database with the same
/// master key and survive save + reopen.
#[test]
fn update_database_settings_reencrypts_storage_config() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let before = session.snapshot_without_icons().unwrap();
    let updated = session
        .update_database_settings(&DatabaseSettingsPatch {
            kdf: Some("Argon2".into()),
            cipher: Some(WritableDatabaseCipher::ChaCha20),
            compression: Some("Gzip".into()),
            ..Default::default()
        })
        .unwrap();
    assert!(updated.revision > before.revision);
    assert!(!updated.dirty);
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.kdf, "Argon2");
    assert_eq!(settings.cipher, "ChaCha20");
    assert_eq!(settings.compression, "Gzip");

    drop(session);
    let mut session = VaultSession::default();
    session.open(&path, "master-password", None).unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.kdf, "Argon2");
    assert_eq!(settings.cipher, "ChaCha20");
    assert_eq!(settings.compression, "Gzip");
}

#[test]
fn database_settings_reencrypt_completion_preserves_concurrent_edits() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let patch = DatabaseSettingsPatch {
        kdf: Some("Argon2".into()),
        cipher: Some(WritableDatabaseCipher::ChaCha20),
        compression: Some("Gzip".into()),
        history_max_items: Some(Some(5)),
        ..Default::default()
    };

    let job = session.prepare_database_settings_update(&patch).unwrap();
    let revision = job.revision;
    let (persisted_db, new_hash) = persist_save_with_db(job).unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "ConcurrentEdit".into(),
            username: "u".into(),
            password: "p".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let completed = session
        .complete_database_settings_update(&patch, revision, persisted_db, new_hash)
        .unwrap();
    assert!(completed.dirty);
    assert!(completed
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentEdit"));
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.kdf, "Argon2");
    assert_eq!(settings.cipher, "ChaCha20");
    assert_eq!(settings.compression, "Gzip");
    assert_eq!(settings.history_max_items, Some(5));

    // The persisted snapshot contains the settings rewrite but not the later
    // edit; a normal save writes that retained edit with the new config.
    let mut persisted = VaultSession::default();
    persisted.open(&path, "master-password", None).unwrap();
    assert!(!persisted
        .state()
        .unwrap()
        .unwrap()
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentEdit"));
    drop(persisted);
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    assert!(reopened
        .state()
        .unwrap()
        .unwrap()
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentEdit"));
}

/// History-size cap and templates-group UUID persist through save/reopen,
/// `null` clears them, and an invalid UUID is rejected.
#[test]
fn update_database_settings_persists_history_size_and_template_group() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Templates".into(),
            icon: None,
        })
        .unwrap();
    let templates_uuid = state.root.children[0].uuid.clone();
    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_size: Some(Some(4096)),
            entry_templates_group: Some(Some(templates_uuid.clone())),
            ..Default::default()
        })
        .unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_size, Some(4096));
    assert_eq!(
        settings.entry_templates_group.as_deref(),
        Some(templates_uuid.as_str())
    );
    // The snapshot exposes the templates group so the renderer can offer
    // template prefill without a separate settings query.
    assert_eq!(
        session
            .state()
            .unwrap()
            .unwrap()
            .entry_templates_group
            .as_deref(),
        Some(templates_uuid.as_str())
    );

    session.save().unwrap();
    drop(session);
    let mut session = VaultSession::default();
    session.open(&path, "master-password", None).unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_size, Some(4096));
    assert_eq!(
        settings.entry_templates_group.as_deref(),
        Some(templates_uuid.as_str())
    );

    assert!(session
        .update_database_settings(&DatabaseSettingsPatch {
            entry_templates_group: Some(Some("not-a-uuid".into())),
            ..Default::default()
        })
        .is_err());
    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_size: Some(None),
            entry_templates_group: Some(None),
            ..Default::default()
        })
        .unwrap();
    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_size, None);
    assert_eq!(settings.entry_templates_group, None);
    assert!(session
        .state()
        .unwrap()
        .unwrap()
        .entry_templates_group
        .is_none());
}

/// A content-only edit (icon omitted) must keep the entry's icon — both a
/// built-in icon and a downloaded favicon custom icon — while an explicit
/// `icon: null` still clears it.
#[test]
fn update_without_icon_keeps_existing_icon() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let input = || EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: "Login".into(),
        username: "u".into(),
        password: "p".into(),
        url: "https://example.com/login".into(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: None,
        color: None,
        tags: None,
        custom_fields: Vec::new(),
        attachments: Vec::new(),
    };
    let state = session.add_entry(&input()).unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();

    // Built-in icon survives a content-only update.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(Some(5)),
                ..input()
            },
        )
        .unwrap();
    let state = session.update_entry(&uuid, &input()).unwrap();
    let entry = state.root.entries.last().unwrap();
    assert_eq!(entry.icon, Some(5));
    assert_eq!(entry.custom_icon, None);

    // A downloaded favicon (custom icon) also survives a content-only update.
    let jobs = session.favicon_jobs().unwrap();
    session
        .apply_favicons(
            &jobs,
            vec![FaviconFetch {
                host: "example.com".into(),
                bytes: vec![0x89, 0x50, 0x4E, 0x47],
            }],
        )
        .unwrap();
    let state = session.update_entry(&uuid, &input()).unwrap();
    let entry = state.root.entries.last().unwrap();
    assert_eq!(entry.icon, None);
    assert!(entry.custom_icon.is_some(), "custom favicon must be kept");

    // An explicit `icon: null` clears both kinds.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                ..input()
            },
        )
        .unwrap();
    let state = session.update_entry(&uuid, &input()).unwrap();
    let entry = state.root.entries.last().unwrap();
    assert_eq!(entry.icon, None);
    assert_eq!(entry.custom_icon, None);
}

/// Multi-select "Download Favicons": `favicon_jobs_selected` scopes jobs
/// to the given entries only — same-host entries outside the selection
/// never share the icon, and URL-less entries are skipped.
#[test]
fn favicon_jobs_selected_scopes_to_given_entries() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let mut uuids = Vec::new();
    for (title, url) in [
        ("Login", "https://example.com/login"),
        ("Other", "https://example.com/other"),
        ("Elsewhere", "https://elsewhere.test"),
        ("NoUrl", ""),
    ] {
        let state = session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: title.into(),
                username: "u".into(),
                password: "p".into(),
                url: url.into(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();
        uuids.push(state.root.entries.last().unwrap().uuid.clone());
    }

    let jobs = session.favicon_jobs_selected(&[uuids[1].clone()]).unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].host, "example.com");
    assert_eq!(jobs[0].entry_uuids, vec![uuids[1].clone()]);

    let jobs = session
        .favicon_jobs_selected(&[uuids[0].clone(), uuids[1].clone()])
        .unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].entry_uuids.len(), 2);

    let jobs = session.favicon_jobs_selected(&[uuids[3].clone()]).unwrap();
    assert!(jobs.is_empty(), "URL-less entry yields no job");

    let jobs = session
        .favicon_jobs_selected(&[
            "00000000-0000-0000-0000-000000000000".to_owned(),
            uuids[2].clone(),
        ])
        .unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].host, "elsewhere.test");
}

/// The plugin tree served through GetAllDatabases must actually contain
/// the vault's entries — an empty `childLightEntries` made the Kee browser
/// extension show nothing, so adds/edits could not be seen either.
#[test]
fn plugin_tree_includes_root_and_subgroup_entries() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let group_uuid = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap()
        .root
        .children[0]
        .uuid
        .clone();
    session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Webmail".into(),
            username: "alice".into(),
            password: "s3cret".into(),
            url: "https://webmail.example.com".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .expect("group entry added");
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "RootEntry".into(),
            username: "bob".into(),
            password: "pw".into(),
            url: "https://root.example".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .expect("root entry added");

    use crate::rpc::RpcHost;
    let db = session
        .database()
        .expect("open session exposes plugin tree");
    assert!(
        db.root.entries.iter().any(|e| e.title == "RootEntry"),
        "root-level entries must appear in the plugin tree"
    );
    let mail = db
        .root
        .children
        .iter()
        .find(|g| g.title == "Mail")
        .expect("Mail group must appear in the plugin tree");
    assert!(
        mail.entries.iter().any(|e| e.title == "Webmail"),
        "sub-group entries must appear in the plugin tree"
    );
    assert!(
        db.root.entries.iter().all(|e| e.password.is_empty()),
        "plugin tree light entries must never carry credentials"
    );
}

#[test]
fn icon_to_data_url_guesses_media_types() {
    let png = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
    let url = icon_to_data_url(&png);
    assert!(url.starts_with("data:image/png;base64,"));
    assert_eq!(BASE64.decode(url.split_once(',').unwrap().1).unwrap(), png,);

    assert!(icon_to_data_url(&[0x00, 0x00, 0x01, 0x00, 1]).starts_with("data:image/x-icon;base64,"));
    assert!(icon_to_data_url(&[0xFF, 0xD8, 0xFF]).starts_with("data:image/jpeg;base64,"));
    assert!(icon_to_data_url(b"GIF89a").starts_with("data:image/gif;base64,"));
    assert!(icon_to_data_url(b"BMXXXX").starts_with("data:image/bmp;base64,"));
    assert!(
        icon_to_data_url(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>")
            .starts_with("data:image/svg+xml;base64,")
    );
    let unknown = b"binary payload";
    assert!(icon_to_data_url(unknown).starts_with("data:image/png;base64,"));
}

/// Write a KeePass-style binary keyfile and return its path.
fn write_keyfile(dir: &TempDir) -> std::path::PathBuf {
    let keyfile = dir.path().join("test.key");
    let mut bytes = Vec::new();
    for i in 0..64u8 {
        bytes.push(i.wrapping_mul(7).wrapping_add(3));
    }
    std::fs::write(&keyfile, bytes).unwrap();
    keyfile
}

#[test]
fn create_then_reopen_round_trip() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session.state().unwrap().unwrap();
    assert_eq!(state.root.name, "Root");
    assert_eq!(state.root.uuid, ROOT_GROUP_UUID);
    assert_eq!(state.file_name, "test.kdbx");
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 0);
    assert!(reopened.is_open());
}

#[test]
fn wrong_password_is_rejected() {
    let dir = TempDir::new().unwrap();
    let (session, path) = create_session(&dir);
    drop(session);
    let mut reopened = VaultSession::default();
    let err = reopened.open(&path, "wrong", None).unwrap_err();
    assert!(err.contains("密码"), "unexpected error: {err}");
}

#[test]
fn empty_password_is_rejected() {
    let dir = TempDir::new().unwrap();
    let (_session, path) = create_session(&dir);
    let err = VaultSession::default().open(&path, "", None).unwrap_err();
    assert!(err.contains("主密码"));
    assert!(!VaultSession::default().is_open());
}

#[test]
fn group_and_entry_crud_flow() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "  Web  ".into(),
        })
        .unwrap();
    let group = &state.root.children[0];
    assert_eq!(group.name, "Web");
    assert_eq!(group.parent_uuid.as_deref(), Some(ROOT_GROUP_UUID));

    let state = session
        .add_entry(&EntryInput {
            group_uuid: group.uuid.clone(),
            title: "GitHub".into(),
            username: "alice".into(),
            password: "s3cret".into(),
            url: "https://github.com".into(),
            notes: "work".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let group = &state.root.children[0];
    assert_eq!(group.entries.len(), 1);
    let entry = &group.entries[0];
    assert_eq!(entry.title, "GitHub");
    assert_eq!(session.get_entry_password(&entry.uuid).unwrap(), "s3cret");
    assert!(entry.has_totp);
    assert_eq!(
        session.get_entry_totp(&entry.uuid).unwrap().as_deref(),
        Some("JBSWY3DPEHPK3PXP")
    );
    let entry_uuid = entry.uuid.clone();
    assert!(entry.created.is_some());
    assert!(entry.modified.is_some());
    assert!(state.dirty);

    let state = session
        .update_entry(
            &entry_uuid,
            &EntryInput {
                group_uuid: group.uuid.clone(),
                title: "GitHub (work)".into(),
                username: "alice".into(),
                password: "s3cret2".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.title, "GitHub (work)");
    assert_eq!(session.get_entry_password(&entry_uuid).unwrap(), "s3cret2");
    assert!(!entry.has_totp);
    assert_eq!(session.get_entry_totp(&entry_uuid).unwrap(), None);

    let state = session.rename_group(&group.uuid, "Accounts").unwrap();
    assert_eq!(state.root.children[0].name, "Accounts");

    let state = session.delete_entry(&entry_uuid).unwrap();
    assert_eq!(state.root.children[0].entries.len(), 0);
}

#[test]
fn entry_history_tracks_versions_and_restores() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "A".into(),
            username: "u".into(),
            password: "p1".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    let input = |title: &str, password: &str, attachments: Vec<AttachmentInput>| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: password.into(),
        url: "".into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments,
    };

    assert!(session.get_entry_history(&uuid).unwrap().is_empty());
    session
        .update_entry(&uuid, &input("B", "p2", vec![]))
        .unwrap();
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].title, "A");
    // Passwords never leave the backend in history payloads.
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "p2");

    session
        .update_entry(
            &uuid,
            &input(
                "C",
                "p3",
                vec![AttachmentInput {
                    name: "note.txt".into(),
                    data: Some(BASE64.encode(b"hello attachment")),
                }],
            ),
        )
        .unwrap();
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].title, "B");
    assert!(history[0].attachments.is_empty());
    assert_eq!(history[1].title, "A");
    assert!(history[1].attachments.is_empty());
    // The current state carries the attachment, not the history snapshots.
    let current = session.snapshot().unwrap();
    let current_entry = current
        .root
        .entries
        .iter()
        .find(|e| e.uuid == uuid)
        .unwrap();
    assert_eq!(current_entry.attachments.len(), 1);
    assert_eq!(current_entry.attachments[0].name, "note.txt");
    assert_eq!(current_entry.attachments[0].size, b"hello attachment".len());

    // Restoring the snapshot replaces fields and pushes the pre-restore
    // state into the history itself.
    let state = session.restore_history_fixture(&uuid, 0).unwrap();
    assert_eq!(state.root.entries[0].title, "B");
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "p2");
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].title, "C");
    assert_eq!(history[0].attachments.len(), 1);
    // The selected version had no attachments; restoring it removes later
    // attachments while the pre-restore snapshot still permits an undo.
    assert!(state.root.entries[0].attachments.is_empty());

    assert!(session
        .restore_history_fixture(&uuid, 99)
        .is_err_and(|err| err.contains("历史版本不存在")));
}

#[test]
fn restore_history_attachment_set_survives_reopen_undo_and_retention() {
    for cap in [10, 1, 0] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic old", "", "", "");
        input.attachments = vec![
            AttachmentInput {
                name: "shared.txt".into(),
                data: Some(BASE64.encode(b"synthetic old")),
            },
            AttachmentInput {
                name: "旧的空附件.txt".into(),
                data: Some(BASE64.encode(b"")),
            },
        ];
        let state = session.add_entry(&input).unwrap();
        let uuid = state.root.entries[0].uuid.clone();
        // A source vault can contain both protection flags, unlike the
        // ordinary app editor's always-protected payloads.
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(parse_entry_id(&uuid).unwrap())
            .unwrap()
            .attachment_by_name_mut("旧的空附件.txt")
            .unwrap()
            .data = keepass::db::Value::unprotected(Vec::new());
        input.title = "Synthetic new".into();
        input.attachments = vec![
            AttachmentInput {
                name: "shared.txt".into(),
                data: Some(BASE64.encode(b"synthetic new")),
            },
            AttachmentInput {
                name: "new-only.txt".into(),
                data: Some(BASE64.encode(b"new only")),
            },
        ];
        session.update_entry(&uuid, &input).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        session.require_db_mut().unwrap().meta.history_max_items = Some(cap);
        session.restore_history_fixture(&uuid, 0).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let entry = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(&uuid).unwrap())
            .unwrap();
        assert_eq!(entry.get_title(), Some("Synthetic old"));
        let restored = entry.attachment_by_name("shared.txt").unwrap();
        assert!(restored.get().as_slice() == b"synthetic old");
        assert!(restored.is_protected());
        assert!(entry.attachment_by_name("new-only.txt").is_none());
        let empty = entry.attachment_by_name("旧的空附件.txt").unwrap();
        assert!(empty.get().is_empty());
        assert!(!empty.is_protected());
        let history = session.get_entry_history(&uuid).unwrap();
        if cap == 0 {
            assert!(history.is_empty(), "restore must obey disabled history");
            continue;
        }
        assert_eq!(history.len(), if cap == 1 { 1 } else { 2 });
        assert_eq!(history[0].title, "Synthetic new");
        session.restore_history_fixture(&uuid, 0).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        assert!(session.attachment_data(&uuid, "shared.txt").unwrap() == b"synthetic new");
        assert!(session.attachment_data(&uuid, "new-only.txt").unwrap() == b"new only");
        assert!(session.attachment_data(&uuid, "旧的空附件.txt").is_err());
    }
}

#[test]
fn historical_attachment_bytes_survive_entry_replacement() {
    assert_historical_attachment_survives_mutation("update");
}

#[test]
fn historical_attachment_bytes_survive_entry_removal() {
    assert_historical_attachment_survives_mutation("remove");
}

#[test]
fn historical_attachment_bytes_survive_detail_replacement() {
    assert_historical_attachment_survives_mutation("add");
}

#[test]
fn attachment_history_reindex_reclaims_only_deleted_versions() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic versions", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"version-1")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for bytes in [b"version-2", b"version-3"] {
        input.attachments[0].data = Some(BASE64.encode(bytes));
        session.update_entry(&uuid, &input).unwrap();
    }
    assert_eq!(session.require_db().unwrap().num_attachments(), 3);
    session.delete_history_fixture(&uuid, 0).unwrap();
    let db = session.require_db().unwrap();
    assert_eq!(db.num_attachments(), 2);
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    let historical = entry.historical(0).unwrap();
    let old = historical.attachment_by_name("synthetic.txt").unwrap();
    assert_eq!(old.get().as_slice(), b"version-1");
    assert_eq!(old.entries(true).count(), 1);
    assert_eq!(
        old.entries(true).next().unwrap().get_title(),
        Some("Synthetic versions")
    );
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    session.clear_all_history().unwrap();
    assert_eq!(session.require_db().unwrap().num_attachments(), 1);
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.require_db().unwrap().num_attachments(), 1);
}

#[test]
fn sparse_attachment_ids_preserve_other_entries_after_recycle_bin_cleanup() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut ids = Vec::new();
    for title in ["First synthetic", "Delete synthetic", "Last synthetic"] {
        let mut input = entry_input(ROOT_GROUP_UUID, title, "", "", "");
        input.attachments = vec![AttachmentInput {
            name: "synthetic.txt".into(),
            data: Some(BASE64.encode(title.as_bytes())),
        }];
        let state = session.add_entry(&input).unwrap();
        ids.push(
            state
                .root
                .entries
                .iter()
                .find(|entry| entry.title == title)
                .unwrap()
                .uuid
                .clone(),
        );
    }
    session.delete_entries(&[ids[1].clone()]).unwrap();
    session.empty_recycle_bin().unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let entry = session
        .require_db()
        .unwrap()
        .entry(parse_entry_id(&ids[2]).unwrap())
        .unwrap();
    let attachment = entry.attachment_by_name("synthetic.txt");
    assert!(
        attachment.is_some(),
        "cleanup of another entry lost this attachment after reopen"
    );
    assert_eq!(attachment.unwrap().get().as_slice(), b"Last synthetic");
}

#[test]
fn missing_attachment_reference_rejects_save_without_replacing_the_old_file() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic missing ref", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"synthetic bytes")),
    }];
    let state = session.add_entry(&input).unwrap();
    let id = parse_entry_id(&state.root.entries[0].uuid).unwrap();
    session.save().unwrap();
    let before = std::fs::read(&path).unwrap();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        let snapshot = (*entry).clone();
        entry.remove_attachment_by_name("synthetic.txt");
        // A corrupt imported/legacy record can retain a reference to missing data.
        *entry = snapshot;
    }
    let error = session.save().unwrap_err();
    assert!(error.contains("missing attachment"));
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn unreferenced_header_attachment_survives_open_and_unrelated_edit() {
    let mut db = keepass::Database::new();
    let id = {
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.add_attachment(
            "synthetic.txt",
            keepass::db::Value::protected(b"synthetic orphan".to_vec()),
        );
        entry.id()
    };
    let mut clone = {
        let mut entry = db.entry_mut(id).unwrap();
        let mut tracked = entry.track_changes();
        let mut current = tracked.as_mut();
        current.remove_attachment_by_name("synthetic.txt");
        current.database_mut().clone()
    };
    let key = || DatabaseKey::new().with_password("synthetic-only");
    let mut bytes = Vec::new();
    clone.save(&mut bytes, key()).unwrap();
    clone = keepass::Database::open(&mut std::io::Cursor::new(bytes), key()).unwrap();
    assert_eq!(
        clone.num_attachments(),
        1,
        "open must not silently sweep orphan header content"
    );
    clone
        .entry_mut(id)
        .unwrap()
        .edit_tracking(|tracked| tracked.set_unprotected(FIELD_TITLE, "Synthetic edit"));
    assert_eq!(
        clone.num_attachments(),
        1,
        "unrelated edit must not sweep another payload"
    );
}

#[test]
fn attachment_history_count_limit_keeps_latest_snapshot_bytes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    session.require_db_mut().unwrap().meta.history_max_items = Some(1);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic cap", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"version-1")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for bytes in [b"version-2", b"version-3"] {
        input.attachments[0].data = Some(BASE64.encode(bytes));
        session.update_entry(&uuid, &input).unwrap();
    }
    let db = session.require_db().unwrap();
    assert_eq!(db.num_attachments(), 2);
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
    let historical = entry.historical(0).unwrap();
    let old = historical.attachment_by_name("synthetic.txt").unwrap();
    assert_eq!(old.get().as_slice(), b"version-2");
    assert_eq!(old.entries(true).count(), 1);
}

#[test]
fn attachment_history_lease_survives_reindex_and_does_not_transfer_to_a_clone() {
    let mut db = keepass::Database::new();
    let id = {
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.add_attachment(
            "synthetic.txt",
            keepass::db::Value::protected(b"synthetic-old".to_vec()),
        );
        entry.id()
    };
    {
        let mut entry = db.entry_mut(id).unwrap();
        let mut tracked = entry.track_changes();
        let mut current = tracked.as_mut();
        current.remove_attachment_by_name("synthetic.txt");
        current.reindex_attachment_history();
        assert_eq!(
            current.as_ref().database().num_attachments(),
            1,
            "pending snapshot must keep old binary alive"
        );
        let mut clone = current.database_mut().clone();
        clone.reindex_attachment_history();
        assert_eq!(clone.num_attachments(), 0, "clone owns no original guard");
    }
    assert_eq!(db.num_attachments(), 1);
    let entry = db.entry(id).unwrap();
    let history = entry.historical(0).unwrap();
    assert_eq!(
        history
            .attachment_by_name("synthetic.txt")
            .unwrap()
            .get()
            .as_slice(),
        b"synthetic-old"
    );
    let mut entry = db.entry_mut(id).unwrap();
    entry.history = None;
    entry.reindex_attachment_history();
    assert_eq!(db.num_attachments(), 0, "lease released after drop");
}

fn assert_historical_attachment_survives_mutation(operation: &str) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic old", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"synthetic old attachment")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    input.title = "Synthetic new".into();
    input.attachments = if operation == "remove" {
        Vec::new()
    } else {
        vec![AttachmentInput {
            name: "synthetic.txt".into(),
            data: Some(BASE64.encode(b"synthetic new attachment")),
        }]
    };
    if operation == "add" {
        session.add_attachments(&uuid, &input.attachments).unwrap();
    } else {
        session.update_entry(&uuid, &input).unwrap();
    }
    let old_data_present = |session: &VaultSession| {
        let entry = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(&uuid).unwrap())
            .unwrap();
        let history = entry.historical(0).unwrap();
        history
            .attachment_by_name("synthetic.txt")
            .is_some_and(|data| data.get().as_slice() == b"synthetic old attachment")
    };
    let memory_ok = old_data_present(&session);
    let saved = session.save().is_ok();
    let reopened_ok = if saved {
        session.close();
        session.open(&path, "master-password", None).is_ok() && old_data_present(&session)
    } else {
        false
    };
    assert_eq!(
        (memory_ok, saved, reopened_ok),
        (true, true, true),
        "history attachment lost in {operation}: memory/save/reopen"
    );
}

#[test]
fn entry_history_covers_all_snapshot_fields() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    // v1 carries tags, color, a TOTP seed, the favorite marker and custom data.
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v1".into(),
            username: "u".into(),
            password: "p1".into(),
            url: "https://example.com".into(),
            notes: "n1".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(Some(3)),
            color: Some("#336699".into()),
            tags: Some("work, 高优".into()),
            custom_fields: vec![CustomField {
                name: "Note".into(),
                value: "x".into(),
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // v2 strips the TOTP, tags and color so the snapshots diverge on them.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "v2".into(),
                username: "u".into(),
                password: "p2".into(),
                url: "https://example.com".into(),
                notes: "n1".into(),
                totp: Some("".into()),
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(Some(3)),
                color: None,
                tags: Some("".into()),
                custom_fields: vec![CustomField {
                    name: "Note".into(),
                    value: "y".into(),
                    protected: false,
                }],
                attachments: vec![],
            },
        )
        .unwrap();

    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 1);
    let snapshot = &history[0];
    assert_eq!(snapshot.title, "v1");
    assert!(snapshot.has_totp, "v1 carried a TOTP seed");
    assert_eq!(snapshot.tags.as_deref(), Some("work, 高优"));
    assert_eq!(snapshot.color.as_deref(), Some("#336699"));
    assert_eq!(snapshot.icon, Some(3));
    assert!(!snapshot.favorite);
    assert!(snapshot.quality_check);
    assert!(snapshot.custom_fields.iter().any(|f| f.name == "Note"));
}

#[test]
fn entry_history_diff_reports_backend_authoritative_changes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    // v1: baseline with a protected custom field whose value never leaves the
    // backend in snapshots — only the backend diff can see its changes.
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v1".into(),
            username: "u".into(),
            password: "p1".into(),
            url: "https://example.com".into(),
            notes: "n1".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![
                CustomField {
                    name: "Note".into(),
                    value: "x".into(),
                    protected: false,
                },
                CustomField {
                    name: "Secret".into(),
                    value: "top".into(),
                    protected: true,
                },
            ],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // v2 changes title + password, edits Note, removes Secret, adds Added.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "v2".into(),
                username: "u".into(),
                password: "p2".into(),
                url: "https://example.com".into(),
                notes: "n1".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![
                    CustomField {
                        name: "Note".into(),
                        value: "y".into(),
                        protected: false,
                    },
                    CustomField {
                        name: "Added".into(),
                        value: "new".into(),
                        protected: false,
                    },
                ],
                attachments: vec![],
            },
        )
        .unwrap();

    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 1);
    let diff = &history[0].diff;
    assert!(diff.title);
    // The password change is detected even though passwords are never
    // serialized into history payloads.
    assert!(diff.password);
    assert!(!diff.username);
    assert!(!diff.url);
    assert!(!diff.notes);
    assert!(!diff.expires);
    assert!(!diff.has_totp);
    assert!(!diff.icon);
    assert!(!diff.color);
    assert!(!diff.tags);
    assert!(!diff.favorite);
    assert!(!diff.quality_check);

    let change_of = |name: &str| {
        diff.custom_fields
            .iter()
            .find(|c| c.name == name)
            .map(|c| c.change.as_str())
    };
    assert_eq!(change_of("Note"), Some("modified"));
    assert_eq!(change_of("Secret"), Some("removed"));
    assert_eq!(change_of("Added"), Some("added"));
    assert!(diff.custom_data.is_empty());
    assert!(diff.attachments.is_empty());
}

#[test]
fn update_custom_field_edits_one_field_and_keeps_protection() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "acct".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![
                CustomField {
                    name: "API Key".into(),
                    value: "plain".into(),
                    protected: false,
                },
                CustomField {
                    name: "Secret".into(),
                    value: "top".into(),
                    protected: true,
                },
            ],
            attachments: Vec::new(),
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // Edit the unprotected field; flag stays false, other fields untouched.
    let updated = session
        .update_custom_field(&uuid, "API Key", "plain-v2", false)
        .unwrap();
    let entry = &updated.root.entries[0];
    let api = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "API Key")
        .unwrap();
    assert_eq!(api.value, "plain-v2");
    assert!(!api.protected);
    let secret = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "Secret")
        .unwrap();
    // Protected values are redacted in snapshots; the flag must survive.
    assert_eq!(secret.value, "");
    assert!(secret.protected);
    assert_eq!(entry.username, "u");

    // Edit the protected field; flag stays true.
    session
        .update_custom_field(&uuid, "Secret", "top-v2", true)
        .unwrap();
    let fetched_secret = session.get_custom_field_value(&uuid, "Secret").unwrap();
    assert_eq!(fetched_secret.as_deref(), Some("top-v2"));

    // Reserved/standard names are rejected.
    assert!(session
        .update_custom_field(&uuid, "UserName", "x", false)
        .is_err());
    assert!(session
        .update_custom_field(&uuid, "  ", "x", false)
        .is_err());

    // History captured the two custom-field edits.
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 2);

    // Save + reopen keeps values and the protection flag.
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    let api = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "API Key")
        .unwrap();
    assert_eq!(api.value, "plain-v2");
    assert!(!api.protected);
    let secret = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "Secret")
        .unwrap();
    assert!(secret.protected);
    assert_eq!(
        reopened
            .get_custom_field_value(&uuid, "Secret")
            .unwrap()
            .as_deref(),
        Some("top-v2")
    );
}

#[test]
fn entry_history_supports_manual_delete() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v1".into(),
            username: "u".into(),
            password: "p1".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    let input = |title: &str, password: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: password.into(),
        url: "".into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };

    // Two updates create two snapshots: [v1, v2] (newest first).
    session.update_entry(&uuid, &input("v2", "p2")).unwrap();
    session.update_entry(&uuid, &input("v3", "p3")).unwrap();
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].title, "v2");
    assert_eq!(history[1].title, "v1");

    // Deleting the newest snapshot leaves only the older one, reordered.
    let state = session.delete_history_fixture(&uuid, 0).unwrap();
    assert_eq!(state.root.entries[0].title, "v3");
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "p3");
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].title, "v1");

    // Deleting the remaining snapshot empties the history.
    session.delete_history_fixture(&uuid, 0).unwrap();
    assert!(session.get_entry_history(&uuid).unwrap().is_empty());

    // Out-of-range and nonexistent indices error out.
    session.update_entry(&uuid, &input("v4", "p4")).unwrap();
    assert!(session
        .delete_history_fixture(&uuid, 99)
        .is_err_and(|err| err.contains("历史版本不存在")));
    assert!(session
        .delete_history_fixture(&uuid, 99)
        .is_err_and(|err| err.contains("历史版本不存在")));
    let _ = session.add_entry(&EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: "fresh".into(),
        username: "".into(),
        password: "p".into(),
        url: "".into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    });
    let fresh_uuid = session.snapshot().unwrap().root.entries[1].uuid.clone();
    assert!(session
        .delete_history_fixture(&fresh_uuid, 0)
        .is_err_and(|err| err.contains("历史版本不存在")));
}

#[test]
fn entry_storage_counts_fields_attachments_and_history() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "storage".into(),
            username: "user".into(),
            password: "pass".into(),
            url: "https://example.com".into(),
            notes: "notes".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: "custom".into(),
                value: "value".into(),
                protected: false,
            }],
            attachments: vec![AttachmentInput {
                name: "payload.bin".into(),
                data: Some(BASE64.encode(vec![0u8; 128])),
            }],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    let storage = session.get_entry_storage(&uuid).unwrap();
    // KeePass GetSize accounting: fields include the fixed base overhead;
    // ("payload.bin" = 11 chars).
    assert!(storage.fields >= 248);
    assert_eq!(storage.attachments, 65 + 11 * 2 + 128);
    assert_eq!(storage.history, 0);
    assert_eq!(
        storage.total,
        storage.fields + storage.attachments + storage.history
    );

    // A second update adds one historical snapshot; its fields count toward
    // history while the current attachment stays.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "storage2".into(),
                username: "user".into(),
                password: "pass2".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    let storage = session.get_entry_storage(&uuid).unwrap();
    assert!(storage.history > 0);
    assert_eq!(storage.attachments, 0);
    assert_eq!(
        storage.total,
        storage.fields + storage.attachments + storage.history
    );
}

#[test]
fn entry_snapshot_size_matches_storage_total() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "sized".into(),
            username: "user".into(),
            password: "pass".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![AttachmentInput {
                name: "payload.bin".into(),
                data: Some(BASE64.encode(vec![0u8; 64])),
            }],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // The snapshot column value equals the on-demand storage breakdown.
    let entry = &session.snapshot().unwrap().root.entries[0];
    assert_eq!(entry.size, session.get_entry_storage(&uuid).unwrap().total);
    assert!(entry.size >= 64);

    // An edit snapshots history, which counts toward the reported size.
    session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "sized2".into(),
                username: "user".into(),
                password: "pass".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    let entry = &session.snapshot().unwrap().root.entries[0];
    assert_eq!(entry.size, session.get_entry_storage(&uuid).unwrap().total);
}

#[test]
fn entry_history_caps_at_ten_versions() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v0".into(),
            username: "".into(),
            password: "p0".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for i in 1..=14 {
        session
            .update_entry(
                &uuid,
                &EntryInput {
                    group_uuid: ROOT_GROUP_UUID.to_owned(),
                    title: format!("v{i}"),
                    username: "".into(),
                    password: format!("p{i}"),
                    url: "".into(),
                    notes: "".into(),
                    totp: None,
                    expires: None,
                    custom_icon: None,
                    custom_icon_fallback: None,
                    icon: Some(None),
                    color: None,
                    tags: None,
                    custom_fields: vec![],
                    attachments: vec![],
                },
            )
            .unwrap();
    }
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 10);
    assert_eq!(history[0].title, "v13");
    assert_eq!(history[9].title, "v4");
}

#[test]
fn custom_field_edits_respect_history_cap() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    {
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_items = Some(3);
    }
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v0".into(),
            username: "".into(),
            password: "p0".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    // Repeated single-field edits via update_custom_field must trim the
    // snapshot appended by the tracking scope, keeping history at the cap.
    for i in 1..=8 {
        session
            .update_custom_field(&uuid, "Pin", &format!("{i}"), false)
            .unwrap();
    }
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 3, "meta cap of 3 must bound the history");
}

#[test]
fn entry_history_cap_reads_database_meta() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    // A cap of 3 snapshots comes from the DB meta (KeePass HistoryMaxItems).
    {
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_items = Some(3);
    }
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "v0".into(),
            username: "".into(),
            password: "p0".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for i in 1..=8 {
        session
            .update_entry(
                &uuid,
                &EntryInput {
                    group_uuid: ROOT_GROUP_UUID.to_owned(),
                    title: format!("v{i}"),
                    username: "".into(),
                    password: format!("p{i}"),
                    url: "".into(),
                    notes: "".into(),
                    totp: None,
                    expires: None,
                    custom_icon: None,
                    custom_icon_fallback: None,
                    icon: Some(None),
                    color: None,
                    tags: None,
                    custom_fields: vec![],
                    attachments: vec![],
                },
            )
            .unwrap();
    }
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 3, "meta cap of 3 must bound the history");
    assert_eq!(history[0].title, "v7");
    assert_eq!(history[2].title, "v5");
    // A negative limit means unlimited; zero disables history instead.
    {
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_items = Some(-1);
    }
    for i in 9..=12 {
        session
            .update_entry(
                &uuid,
                &EntryInput {
                    group_uuid: ROOT_GROUP_UUID.to_owned(),
                    title: format!("v{i}"),
                    username: "".into(),
                    password: format!("p{i}"),
                    url: "".into(),
                    notes: "".into(),
                    totp: None,
                    expires: None,
                    custom_icon: None,
                    custom_icon_fallback: None,
                    icon: Some(None),
                    color: None,
                    tags: None,
                    custom_fields: vec![],
                    attachments: vec![],
                },
            )
            .unwrap();
    }
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(history.len(), 7, "negative cap must keep every snapshot");
    // The cap is read from the database meta after a save + reopen too.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let _state = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    {
        let db = reopened.require_db_mut().unwrap();
        assert_eq!(db.meta.history_max_items, Some(-1));
    }
}

#[test]
fn history_limit_zero_count_releases_superseded_data() {
    assert_history_limit_releases_superseded_data(DatabaseSettingsPatch {
        history_max_items: Some(Some(0)),
        ..Default::default()
    });
}

#[test]
fn history_limit_zero_size_releases_superseded_data() {
    assert_history_limit_releases_superseded_data(DatabaseSettingsPatch {
        history_max_size: Some(Some(0)),
        ..Default::default()
    });
}

#[test]
fn history_limit_small_positive_size_releases_oversized_snapshot() {
    assert_history_limit_releases_superseded_data(DatabaseSettingsPatch {
        history_max_size: Some(Some(1)),
        ..Default::default()
    });
}

#[test]
fn history_limits_negative_values_preserve_multiple_versions_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .update_database_settings(&DatabaseSettingsPatch {
            history_max_items: Some(Some(-1)),
            history_max_size: Some(Some(-1)),
            ..Default::default()
        })
        .unwrap();
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic unlimited", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"version-1")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for bytes in [b"version-2", b"version-3", b"version-4"] {
        input.attachments[0].data = Some(BASE64.encode(bytes));
        session.update_entry(&uuid, &input).unwrap();
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.get_entry_history(&uuid).unwrap().len(), 3);
    let db = session.require_db().unwrap();
    assert_eq!(db.num_attachments(), 4);
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    let oldest = entry.historical(2).unwrap();
    assert!(
        oldest
            .attachment_by_name("synthetic.txt")
            .unwrap()
            .get()
            .as_slice()
            == b"version-1"
    );
}

#[test]
fn history_default_size_trims_oldest_after_json_reset_and_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let unlimited: DatabaseSettingsPatch =
        serde_json::from_str(r#"{"historyMaxSize":-1}"#).unwrap();
    session.update_database_settings(&unlimited).unwrap();
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic default budget", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "synthetic.bin".into(),
        data: Some(BASE64.encode(vec![1; 4 * 1024 * 1024])),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    drop(input);
    session
        .import_attachment_bytes(&uuid, "synthetic.bin", vec![2; 4 * 1024 * 1024])
        .unwrap();
    let reset: DatabaseSettingsPatch = serde_json::from_str(r#"{"historyMaxSize":null}"#).unwrap();
    session.update_database_settings(&reset).unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(
        session
            .database_settings()
            .unwrap()
            .unwrap()
            .history_max_size,
        None
    );
    assert_eq!(session.get_entry_history(&uuid).unwrap().len(), 1);
    // The two 4 MiB snapshots together exceed the KeePass default 6 MiB
    // budget, even though their count is below the default ten versions.
    session
        .import_attachment_bytes(&uuid, "synthetic.bin", vec![3; 4 * 1024 * 1024])
        .unwrap();
    assert_eq!(session.get_entry_history(&uuid).unwrap().len(), 1);
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.get_entry_history(&uuid).unwrap().len(), 1);
    let db = session.require_db().unwrap();
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    assert!(super::entries::snapshot_sizes(&entry).iter().sum::<u64>() <= 6 * 1024 * 1024);
    assert_eq!(db.num_attachments(), 2);
    let historical = entry.historical(0).unwrap();
    let attachment = historical.attachment_by_name("synthetic.bin").unwrap();
    let bytes = attachment.get();
    assert_eq!(bytes.len(), 4 * 1024 * 1024);
    assert!(bytes.iter().all(|&byte| byte == 2));
    let bytes = session.attachment_data(&uuid, "synthetic.bin").unwrap();
    assert_eq!(bytes.len(), 4 * 1024 * 1024);
    assert!(bytes.iter().all(|&byte| byte == 3));
}

#[test]
fn history_default_size_drops_oversized_snapshot_but_negative_keeps_it() {
    for unlimited in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        if unlimited {
            session
                .update_database_settings(&DatabaseSettingsPatch {
                    history_max_size: Some(Some(-1)),
                    ..Default::default()
                })
                .unwrap();
        }
        let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic oversized", "", "", "");
        input.attachments = vec![AttachmentInput {
            name: "synthetic.bin".into(),
            data: Some(BASE64.encode(vec![4; 6 * 1024 * 1024 + 1])),
        }];
        let state = session.add_entry(&input).unwrap();
        let uuid = state.root.entries[0].uuid.clone();
        drop(input);
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        session
            .update_custom_field(&uuid, "Note", "changed", false)
            .unwrap();
        let expected = usize::from(unlimited);
        assert_eq!(session.get_entry_history(&uuid).unwrap().len(), expected);
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        assert_eq!(session.get_entry_history(&uuid).unwrap().len(), expected);
        assert_eq!(session.require_db().unwrap().num_attachments(), 1);
        let bytes = session.attachment_data(&uuid, "synthetic.bin").unwrap();
        assert_eq!(bytes.len(), 6 * 1024 * 1024 + 1);
        assert!(bytes.iter().all(|&byte| byte == 4));
    }
}

fn assert_history_limit_releases_superseded_data(patch: DatabaseSettingsPatch) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(
        ROOT_GROUP_UUID,
        "Synthetic retained",
        "",
        "synthetic-old",
        "",
    );
    input.attachments = vec![AttachmentInput {
        name: "synthetic.txt".into(),
        data: Some(BASE64.encode(b"synthetic old attachment")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.update_database_settings(&patch).unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    input.password = "synthetic-new".into();
    input.attachments[0].data = Some(BASE64.encode(b"synthetic new attachment"));
    session.update_entry(&uuid, &input).unwrap();
    assert!(session.get_entry_history(&uuid).unwrap().is_empty());
    assert_eq!(session.require_db().unwrap().num_attachments(), 1);
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert!(session.get_entry_history(&uuid).unwrap().is_empty());
    assert_eq!(session.require_db().unwrap().num_attachments(), 1);
    assert!(session.get_entry_password(&uuid).unwrap() == "synthetic-new");
    assert!(
        session.attachment_data(&uuid, "synthetic.txt").unwrap() == b"synthetic new attachment"
    );
}

#[test]
fn entry_icon_and_color_round_trip_and_clear() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Iconic".into(),
            username: "".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(Some(1)),
            color: Some("#FF8800".into()),
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry = &state.root.entries[0];
    assert_eq!(entry.icon, Some(1));
    assert_eq!(entry.color.as_deref(), Some("#FF8800"));

    // Clearing icon/color reverts to defaults.
    let state = session
        .update_entry(
            &entry.uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Iconic".into(),
                username: "".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    assert_eq!(state.root.entries[0].icon, None);
    assert_eq!(state.root.entries[0].color, None);

    // Icon survives a save/reopen round trip.
    let state = session
        .update_entry(
            &entry.uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Iconic".into(),
                username: "".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(Some(3)),
                color: Some("#2288FF".into()),
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    assert_eq!(state.root.entries[0].icon, Some(3));
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.entries[0].icon, Some(3));
    assert_eq!(state.root.entries[0].color.as_deref(), Some("#2288FF"));
}

#[test]
fn foreground_color_survives_edits_from_other_clients() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    // A foreign KeePass client set both a foreground and background color.
    {
        let db = session.require_db_mut().unwrap();
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.set_unprotected("Title", "Colored");
        entry.background_color = Some("#112233".parse().unwrap());
        entry.foreground_color = Some("#AABBCC".parse().unwrap());
    }
    // SecPivot edits the entry (background managed, foreground untouched).
    let uuid = {
        let db = session.require_db().unwrap();
        let root = db.root();
        let entry = root.entries().next().unwrap();
        entry.id().uuid().to_string()
    };
    let state = session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Colored".into(),
                username: "u".into(),
                password: "pw".into(),
                url: "https://example.com".into(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: None,
                color: Some("#FF8800".into()),
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            },
        )
        .unwrap();
    assert_eq!(state.root.entries[0].color.as_deref(), Some("#FF8800"));
    {
        let db = session.require_db().unwrap();
        let entry = db
            .entry(parse_entry_id(&state.root.entries[0].uuid).unwrap())
            .unwrap();
        assert_eq!(
            entry.foreground_color.as_ref().map(ToString::to_string),
            Some("#AABBCC".to_owned()),
            "foreground color must survive an edit that only touches background"
        );
    }
    // Batch edit likewise preserves the foreground color.
    let state = session
        .update_entries(
            &[state.root.entries[0].uuid.clone()],
            &EntryPatch {
                color: Some("#00CC66".into()),
                tags: None,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(state.root.entries[0].color.as_deref(), Some("#00CC66"));
    {
        let db = session.require_db().unwrap();
        let entry = db
            .entry(parse_entry_id(&state.root.entries[0].uuid).unwrap())
            .unwrap();
        assert_eq!(
            entry.foreground_color.as_ref().map(ToString::to_string),
            Some("#AABBCC".to_owned()),
            "batch color edit must also preserve the foreground color"
        );
    }
    // Save + reopen keeps the foreground color too.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let _state = reopened.open(&path, "master-password", None).unwrap();
    let db = reopened.require_db().unwrap();
    let root = db.root();
    let entry = root.entries().next().unwrap();
    assert_eq!(
        entry.foreground_color.as_ref().map(ToString::to_string),
        Some("#AABBCC".to_owned()),
        "foreground color survives save/reopen"
    );
}

#[test]
fn entry_tags_round_trip_and_batch_edit() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    // Create with tags.
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Tagged".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: None,
            color: None,
            tags: Some("work,  email ,,".into()),
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    assert_eq!(state.root.entries[0].tags.as_deref(), Some("work, email"));

    // Single edit rewrites tags; empty string clears them.
    let uuid = state.root.entries[0].uuid.clone();
    let state = session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Tagged".into(),
                username: "u".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: None,
                color: None,
                tags: Some("  ".into()),
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    assert_eq!(state.root.entries[0].tags, None);

    // Batch edit sets tags on the target.
    let state = session
        .update_entries(
            std::slice::from_ref(&uuid),
            &EntryPatch {
                tags: Some("personal, bank".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        state.root.entries[0].tags.as_deref(),
        Some("personal, bank")
    );

    // Untouched tags survive a batch patch that touches other fields.
    let state = session
        .update_entries(
            std::slice::from_ref(&uuid),
            &EntryPatch {
                notes: Some("note".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        state.root.entries[0].tags.as_deref(),
        Some("personal, bank")
    );

    // Tags survive save + reopen.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(
        state.root.entries[0].tags.as_deref(),
        Some("personal, bank")
    );
}

#[test]
fn group_icon_round_trip() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: Some(4),
        })
        .unwrap();
    assert_eq!(state.root.children[0].icon, Some(4));
}

#[test]
fn set_group_icon_updates_and_resets() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let group = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: None,
        })
        .unwrap()
        .root
        .children
        .remove(0);
    // Update to a built-in index.
    let state = session.set_group_icon(&group.uuid, Some(7)).unwrap();
    assert_eq!(state.root.children[0].icon, Some(7));
    assert_eq!(state.root.children[0].name, "Mail");
    // `None` resets to the default icon.
    let state = session.set_group_icon(&group.uuid, None).unwrap();
    assert_eq!(state.root.children[0].icon, None);
    // Unknown group id still errors.
    assert!(session
        .set_group_icon("00000000-0000-0000-0000-000000000000", Some(1))
        .is_err());
}

#[test]
fn group_expand_state_persists_and_survives_reopen() {
    use keepass::db::{CustomDataItem, CustomDataValue};
    use std::collections::HashMap as StdHashMap;

    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: None,
        })
        .unwrap();
    let group = state.root.children[0].clone();
    let group_id = super::helpers::parse_group_id(&group.uuid).unwrap();

    // New groups default to expanded; a collapse writes `is_expanded=false`.
    assert!(group.is_expanded);
    let state = session.set_group_expanded(&group.uuid, false).unwrap();
    assert!(!state.root.children[0].is_expanded);

    // Notes/tags authored by another KeePass client are exposed read-only.
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db.group_mut(group_id).expect("group must exist");
        group.notes = Some("内部账号".into());
        group.tags = vec!["工作".into(), "紧急".into()];
        let mut map = StdHashMap::new();
        map.insert(
            "grp.key".into(),
            CustomDataItem {
                value: Some(CustomDataValue::String("v".into())),
                last_modification_time: None,
            },
        );
        group.custom_data = map;
    }
    // A write op bumps the revision so the snapshot is rebuilt.
    let state = session.set_group_expanded(&group.uuid, true).unwrap();
    let group = &state.root.children[0];
    assert_eq!(group.notes.as_deref(), Some("内部账号"));
    assert_eq!(group.tags.as_deref(), Some("工作, 紧急"));
    assert!(group.is_expanded);
    assert_eq!(group.custom_data.len(), 1);

    // Unknown group id still errors.
    assert!(session
        .set_group_expanded("00000000-0000-0000-0000-000000000000", true)
        .is_err());

    // Save + reopen: expansion, notes, tags, and CustomData all survive.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let _ = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let group = &reopened.snapshot().unwrap().root.children[0];
    assert!(group.is_expanded);
    assert_eq!(group.notes.as_deref(), Some("内部账号"));
    assert_eq!(group.tags.as_deref(), Some("工作, 紧急"));
    assert_eq!(group.custom_data.len(), 1);
}

#[test]
fn group_expand_batch_is_atomic_and_persists() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Mail".into(),
            icon: None,
        })
        .unwrap();
    let mail_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Work".into(),
            icon: None,
        })
        .unwrap();
    let work_uuid = state
        .root
        .children
        .iter()
        .find(|group| group.name == "Work")
        .unwrap()
        .uuid
        .clone();
    session.save().unwrap();

    let unknown = "00000000-0000-0000-0000-000000000000".to_owned();
    assert!(session
        .set_groups_expanded(&[mail_uuid.clone(), unknown, work_uuid.clone()], false,)
        .is_err());
    let state = session.snapshot().unwrap();
    assert!(!state.dirty, "failed batch must not mark the vault dirty");
    assert!(state.root.children.iter().all(|group| group.is_expanded));

    let state = session
        .set_groups_expanded(&[mail_uuid.clone(), work_uuid.clone()], false)
        .unwrap();
    assert!(!state.dirty, "expansion must not mark the vault dirty");
    assert!(state.root.children.iter().all(|group| !group.is_expanded));
    session.save().unwrap();

    let state = session.set_groups_expanded(&[], true).unwrap();
    assert!(!state.dirty, "empty batch must remain a no-op");
    assert!(state.root.children.iter().all(|group| !group.is_expanded));

    drop(session);
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    let state = reopened.snapshot().unwrap();
    assert!(state.root.children.iter().all(|group| !group.is_expanded));
}

#[test]
fn db_meta_name_and_description_round_trip() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    // Fresh database: no name/description set.
    let state = session.snapshot().unwrap();
    assert_eq!(state.database_name, None);
    assert_eq!(state.database_description, None);

    // Set both.
    let state = session
        .update_db_meta(Some("工作库".into()), Some("团队共享".into()))
        .unwrap();
    assert_eq!(state.database_name.as_deref(), Some("工作库"));
    assert_eq!(state.database_description.as_deref(), Some("团队共享"));

    // Update name only; description is untouched (absent field).
    let state = session.update_db_meta(Some("个人库".into()), None).unwrap();
    assert_eq!(state.database_name.as_deref(), Some("个人库"));
    assert_eq!(state.database_description.as_deref(), Some("团队共享"));

    // Empty string clears a field.
    let state = session.update_db_meta(Some("".into()), None).unwrap();
    assert_eq!(state.database_name, None);
    assert_eq!(state.database_description.as_deref(), Some("团队共享"));

    // Save + reopen: the meta persists.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let _ = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let state = reopened.snapshot().unwrap();
    assert_eq!(state.database_name, None);
    assert_eq!(state.database_description.as_deref(), Some("团队共享"));
}

#[test]
fn move_entry_between_groups() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "A".into(),
            icon: None,
        })
        .unwrap();
    let group_a = state.root.children[0].uuid.clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "B".into(),
            icon: None,
        })
        .unwrap();
    let group_b = state.root.children[1].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_a.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = state.root.children[0].entries[0].uuid.clone();

    let state = session.move_entry(&entry_uuid, &group_b).unwrap();
    assert_eq!(state.root.children[0].entries.len(), 0);
    assert_eq!(state.root.children[1].entries.len(), 1);
    assert_eq!(state.root.children[1].entries[0].uuid, entry_uuid);
    assert_eq!(state.root.children[1].entries[0].group_uuid, group_b);

    // Moving into the same group is a no-op.
    let state = session.move_entry(&entry_uuid, &group_b).unwrap();
    assert_eq!(state.root.children[1].entries.len(), 1);
}

#[test]
fn history_size_budget_drops_oldest_snapshots() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(ROOT_GROUP_UUID, "v0", "u", "p0", ""))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for i in 1..=6 {
        session
            .update_entry(
                &uuid,
                &entry_input(
                    ROOT_GROUP_UUID,
                    &format!("v{i}"),
                    "u",
                    &format!("p{i}{}", "x".repeat(200)),
                    "",
                ),
            )
            .unwrap();
    }
    // A tiny byte budget can remove every snapshot when even the newest
    // cannot fit. Verify the actual stored total, not a minimum-one policy.
    {
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_size = Some(600);
    }
    // Trigger one more edit so trimming runs with the new budget.
    session
        .update_entry(&uuid, &entry_input(ROOT_GROUP_UUID, "v7", "u", "p7", ""))
        .unwrap();
    let history = session.get_entry_history(&uuid).unwrap();
    assert!(
        history.len() < 7,
        "byte budget must trim history below the unbounded count (got {})",
        history.len()
    );
    let db = session.require_db().unwrap();
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    let total: u64 = super::entries::snapshot_sizes(&entry).iter().sum();
    assert!(total <= 600, "stored history must fit its byte ceiling");
    if let Some(newest) = history.first() {
        assert_eq!(newest.title, "v6");
    }
}

#[test]
fn delete_with_recycle_bin_disabled_permanently_removes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(ROOT_GROUP_UUID, "Doomed", "u", "p", ""))
        .unwrap();
    let entry_uuid = state.root.entries[0].uuid.clone();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "DoomedGroup".into(),
            icon: None,
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    // KeePass: recyclebin_enabled == Some(false) disables the recycle bin.
    {
        let db = session.require_db_mut().unwrap();
        db.meta.recyclebin_enabled = Some(false);
    }
    session.delete_entry(&entry_uuid).unwrap();
    assert!(
        session.snapshot().unwrap().root.entries.is_empty(),
        "disabled recycle bin deletes the entry permanently"
    );
    session.delete_group(&group_uuid).unwrap();
    assert!(
        session.snapshot().unwrap().root.children.is_empty(),
        "disabled recycle bin deletes the group permanently"
    );
}

/// Exercise actual permanent-delete paths, then synchronize with a stale
/// saved copy. Visible removal alone is insufficient without KDBX tombstones.
fn assert_permanent_delete_propagates(path_kind: u8) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let group_subject = matches!(path_kind, 2 | 4 | 5);
    let mut groups = Vec::new();
    if group_subject {
        let mut parent = ROOT_GROUP_UUID.to_owned();
        for name in [
            "Synthetic deleted parent",
            "Synthetic child",
            "Synthetic grandchild",
        ] {
            session
                .add_group(&GroupInput {
                    parent_uuid: Some(parent.clone()),
                    name: name.into(),
                    icon: None,
                })
                .unwrap();
            parent = session
                .require_db()
                .unwrap()
                .iter_all_groups()
                .find(|group| group.name == name)
                .unwrap()
                .id()
                .uuid()
                .to_string();
            groups.push(parent.clone());
        }
    }
    let root_entry = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic root deletion",
            "",
            "",
            "",
        ))
        .unwrap()
        .root
        .entries[0]
        .uuid
        .clone();
    let mut entries = vec![root_entry.clone()];
    if path_kind == 1 {
        entries.push(
            session
                .add_entry(&entry_input(
                    ROOT_GROUP_UUID,
                    "Synthetic second batch deletion",
                    "",
                    "",
                    "",
                ))
                .unwrap()
                .root
                .entries
                .iter()
                .find(|entry| entry.title == "Synthetic second batch deletion")
                .unwrap()
                .uuid
                .clone(),
        );
    }
    if group_subject {
        for group in [groups[0].clone(), groups[2].clone()] {
            session
                .add_entry(&entry_input(
                    &group,
                    "Synthetic subtree deletion",
                    "",
                    "",
                    "",
                ))
                .unwrap();
            let id = super::helpers::parse_group_id(&group).unwrap();
            entries.push(
                session
                    .require_db()
                    .unwrap()
                    .group(id)
                    .unwrap()
                    .entries()
                    .next()
                    .unwrap()
                    .id()
                    .uuid()
                    .to_string(),
            );
        }
    }
    let unaffected = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic survivor",
            "",
            "",
            "",
        ))
        .unwrap()
        .root
        .entries
        .iter()
        .find(|entry| entry.title == "Synthetic survivor")
        .unwrap()
        .uuid
        .clone();
    let prior_tombstone = uuid::Uuid::new_v4();
    let attachment_owner_count = entries.len() + 1;
    for uuid in entries.iter().chain(std::iter::once(&unaffected)) {
        let parent = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(uuid).unwrap())
            .unwrap()
            .parent()
            .id()
            .uuid()
            .to_string();
        for version in ["old", "current"] {
            let mut input = entry_input(&parent, "Synthetic attachment holder", "", "", "");
            input.attachments = vec![AttachmentInput {
                name: "synthetic.txt".into(),
                data: Some(BASE64.encode(format!("synthetic {uuid} {version}"))),
            }];
            session.update_entry(uuid, &input).unwrap();
        }
    }
    {
        let db = session.require_db_mut().unwrap();
        db.deleted_objects
            .insert(prior_tombstone, Some(merge_ts(20)));
        if path_kind <= 2 {
            db.meta.recyclebin_enabled = Some(false);
        }
        let group_ids: Vec<_> = db.iter_all_groups().map(|g| g.id()).collect();
        for id in group_ids {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_modification = Some(merge_ts(10));
            group.times.location_changed = Some(merge_ts(10));
        }
        for uuid in entries.iter().chain(std::iter::once(&unaffected)) {
            let id = parse_entry_id(uuid).unwrap();
            pin_times(db, id, merge_ts(10));
            db.entry_mut(id).unwrap().times.location_changed = Some(merge_ts(10));
        }
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let stale = session.require_db().unwrap().clone();
    assert_eq!(stale.num_attachments(), 2 * attachment_owner_count);
    if matches!(path_kind, 3 | 5) {
        session.delete_entry(&root_entry).unwrap();
    }
    if matches!(path_kind, 4 | 5) {
        session.delete_group(&groups[0]).unwrap();
    }
    if path_kind >= 3 {
        let db = session.require_db().unwrap();
        for uuid in entries.iter().chain(groups.iter()) {
            assert!(
                !db.deleted_objects
                    .contains_key(&uuid::Uuid::parse_str(uuid).unwrap()),
                "ordinary recycling must not create a permanent deletion marker"
            );
        }
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
    }
    match path_kind {
        0 | 3 => {
            session.delete_entry(&root_entry).unwrap();
        }
        1 => {
            session.delete_entries(&entries).unwrap();
        }
        2 | 4 => {
            session.delete_group(&groups[0]).unwrap();
            entries.remove(0);
        }
        5 => {
            session.empty_recycle_bin().unwrap();
        }
        _ => unreachable!(),
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(
        session.require_db().unwrap().num_attachments(),
        2 * (attachment_owner_count - entries.len()),
        "permanent deletion must remove its current/history payloads and preserve other owners"
    );
    let survivor = session
        .require_db()
        .unwrap()
        .entry(parse_entry_id(&unaffected).unwrap())
        .unwrap();
    assert_eq!(
        survivor
            .attachment_by_name("synthetic.txt")
            .unwrap()
            .get()
            .as_slice(),
        format!("synthetic {unaffected} current").as_bytes()
    );
    assert!(
        (0..survivor.history.as_ref().unwrap().get_entries().len()).any(|index| {
            survivor
                .historical(index)
                .unwrap()
                .attachment_by_name("synthetic.txt")
                .is_some_and(|attachment| {
                    attachment.get().as_slice() == format!("synthetic {unaffected} old").as_bytes()
                })
        })
    );
    let inspect = |db: &Database| {
        for uuid in &entries {
            assert!(
                db.entry(parse_entry_id(uuid).unwrap()).is_none(),
                "a permanent deletion must not be reintroduced by a stale saved copy"
            );
        }
        for uuid in &groups {
            assert!(
                db.group(super::helpers::parse_group_id(uuid).unwrap())
                    .is_none(),
                "a permanently deleted subtree must not return"
            );
        }
        assert!(db.entry(parse_entry_id(&unaffected).unwrap()).is_some());
        if matches!(path_kind, 2 | 4) {
            assert!(db.entry(parse_entry_id(&root_entry).unwrap()).is_some());
        }
        assert_eq!(
            db.deleted_objects.get(&prior_tombstone),
            Some(&Some(merge_ts(20)))
        );
    };
    inspect(session.require_db().unwrap());
    for (a, b) in [
        (session.require_db().unwrap(), &stale),
        (&stale, session.require_db().unwrap()),
    ] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        inspect(&merged);
        let merged_path = dir.path().join("deletion-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        inspect(reopened.require_db().unwrap());
        inspect(&super::merge::merge_databases(reopened.require_db().unwrap(), &stale).unwrap());
    }
    let deleted = session.require_db().unwrap();
    for uuid in entries.iter().chain(groups.iter()) {
        let id = uuid::Uuid::parse_str(uuid).unwrap();
        assert!(
            deleted
                .deleted_objects
                .get(&id)
                .is_some_and(|time| time.is_some_and(|time| time > merge_ts(10))),
            "permanent deletion must persist a concrete KDBX deletion time"
        );
    }
}

#[test]
fn permanent_delete_single_without_bin_survives_stale_merge() {
    assert_permanent_delete_propagates(0);
}
#[test]
fn permanent_delete_batch_without_bin_survives_stale_merge() {
    assert_permanent_delete_propagates(1);
}
#[test]
fn permanent_delete_group_without_bin_survives_stale_merge() {
    assert_permanent_delete_propagates(2);
}
#[test]
fn permanent_delete_recycled_entry_survives_stale_merge() {
    assert_permanent_delete_propagates(3);
}
#[test]
fn permanent_delete_recycled_group_survives_stale_merge() {
    assert_permanent_delete_propagates(4);
}
#[test]
fn permanent_delete_empty_bin_survives_stale_merge() {
    assert_permanent_delete_propagates(5);
}

#[test]
fn permanent_delete_invalid_batch_keeps_objects_and_tombstones() {
    for recycled in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, _) = create_session(&dir);
        let uuid = session
            .add_entry(&entry_input(
                ROOT_GROUP_UUID,
                "Synthetic rejected delete",
                "",
                "",
                "",
            ))
            .unwrap()
            .root
            .entries[0]
            .uuid
            .clone();
        if recycled {
            session.delete_entry(&uuid).unwrap();
        } else {
            session.require_db_mut().unwrap().meta.recyclebin_enabled = Some(false);
        }
        session.save().unwrap();
        let before = session.require_db().unwrap().clone();
        let state = session.state().unwrap().unwrap();
        assert!(session
            .delete_entries(&[uuid, "00000000-0000-0000-0000-000000000000".into()])
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        let after = session.state().unwrap().unwrap();
        assert_eq!((after.revision, after.dirty), (state.revision, state.dirty));
        assert!(session.delete_group(ROOT_GROUP_UUID).is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
}

#[test]
fn permanent_delete_still_allows_a_genuinely_newer_remote_edit() {
    let dir = TempDir::new().unwrap();
    let (mut local, _) = create_session(&dir);
    let uuid = local
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic later edit",
            "",
            "",
            "",
        ))
        .unwrap()
        .root
        .entries[0]
        .uuid
        .clone();
    local.require_db_mut().unwrap().meta.recyclebin_enabled = Some(false);
    local.save().unwrap();
    let stale = local.require_db().unwrap().clone();
    local.delete_entry(&uuid).unwrap();
    local.save().unwrap();
    let id = parse_entry_id(&uuid).unwrap();
    let deleted_at = local.require_db().unwrap().deleted_objects[&id.uuid()].unwrap();
    let other_path = dir.path().join("other-edit.kdbx");
    save_database(
        &stale,
        &other_path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut other = VaultSession::default();
    other.open(&other_path, "synthetic-only", None).unwrap();
    other
        .update_entry_flags(&uuid, None, Some(false), None)
        .unwrap();
    other
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .last_modification = Some(deleted_at + chrono::Duration::minutes(1));
    other.save().unwrap();
    other.close();
    other.open(&other_path, "synthetic-only", None).unwrap();
    for (a, b) in [
        (local.require_db().unwrap(), other.require_db().unwrap()),
        (other.require_db().unwrap(), local.require_db().unwrap()),
    ] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        assert!(
            !merged.entry(id).unwrap().quality_check,
            "newer explicit edits retain their existing winner policy"
        );
    }
}

fn deletion_registry_reopen(dir: &TempDir, db: &Database, name: &str) -> Database {
    let path = dir.path().join(name);
    save_database(
        db,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    session.require_db().unwrap().clone()
}

fn deletion_registry_base(
    dir: &TempDir,
    group_delete: bool,
) -> (Database, Vec<String>, EntryId, Database) {
    let (mut session, path) = create_session(dir);
    {
        let db = session.require_db_mut().unwrap();
        db.meta.recyclebin_enabled = Some(false);
        db.root_mut().times.last_modification = Some(merge_ts(10));
        db.root_mut().times.location_changed = Some(merge_ts(10));
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let unseen = session.require_db().unwrap().clone();
    let mut groups = Vec::new();
    let mut parent = ROOT_GROUP_UUID.to_owned();
    if group_delete {
        for name in ["Ledger parent", "Ledger middle", "Ledger leaf"] {
            session
                .add_group(&GroupInput {
                    parent_uuid: Some(parent.clone()),
                    name: name.into(),
                    icon: None,
                })
                .unwrap();
            parent = session
                .require_db()
                .unwrap()
                .iter_all_groups()
                .find(|g| g.name == name)
                .unwrap()
                .id()
                .uuid()
                .to_string();
            groups.push(parent.clone());
        }
    }
    let mut input = entry_input(&parent, "Synthetic ledger record", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "ledger.txt".into(),
        data: Some(BASE64.encode(b"synthetic ledger payload")),
    }];
    session.add_entry(&input).unwrap();
    let entry = session
        .require_db()
        .unwrap()
        .iter_all_entries()
        .next()
        .unwrap()
        .id();
    {
        let db = session.require_db_mut().unwrap();
        db.meta.recyclebin_enabled = Some(false);
        let ids: Vec<_> = db.iter_all_groups().map(|g| g.id()).collect();
        for id in ids {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_modification = Some(merge_ts(10));
            group.times.location_changed = Some(merge_ts(10));
        }
        pin_times(db, entry, merge_ts(10));
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    (session.require_db().unwrap().clone(), groups, entry, unseen)
}

fn deletion_registry_delete(
    dir: &TempDir,
    base: &Database,
    groups: &[String],
    entry: EntryId,
    time: NaiveDateTime,
    name: &str,
) -> Database {
    let path = dir.path().join(name);
    save_database(
        base,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    if let Some(parent) = groups.first() {
        session.delete_group(parent).unwrap();
    } else {
        session.delete_entry(&entry.uuid().to_string()).unwrap();
    }
    let db = session.require_db_mut().unwrap();
    assert_eq!(
        db.deleted_objects.len(),
        groups.len() + 1,
        "actual deletion records each object before fixture times are pinned"
    );
    assert!(db.deleted_objects.values().all(Option::is_some));
    for value in db.deleted_objects.values_mut() {
        *value = Some(time);
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-only", None).unwrap();
    session.require_db().unwrap().clone()
}

fn assert_deletion_registry_latest_time_propagates(group_delete: bool) {
    let dir = TempDir::new().unwrap();
    let (base, groups, entry, _) = deletion_registry_base(&dir, group_delete);
    let early = deletion_registry_delete(
        &dir,
        &base,
        &groups,
        entry,
        merge_ts(20),
        "early-delete.kdbx",
    );
    let late = deletion_registry_delete(
        &dir,
        &base,
        &groups,
        entry,
        merge_ts(40),
        "late-delete.kdbx",
    );
    let edited_path = dir.path().join("between-deletions.kdbx");
    save_database(
        &base,
        &edited_path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut edited = VaultSession::default();
    edited.open(&edited_path, "synthetic-only", None).unwrap();
    edited
        .update_entry_flags(&entry.uuid().to_string(), None, Some(false), None)
        .unwrap();
    edited
        .require_db_mut()
        .unwrap()
        .entry_mut(entry)
        .unwrap()
        .times
        .last_modification = Some(merge_ts(30));
    edited.save().unwrap();
    edited.close();
    edited.open(&edited_path, "synthetic-only", None).unwrap();
    for (a, b) in [(&early, &late), (&late, &early)] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "ledger-merged.kdbx");
        for (x, y) in [
            (&merged, edited.require_db().unwrap()),
            (edited.require_db().unwrap(), &merged),
        ] {
            let third = super::merge::merge_databases(x, y).unwrap();
            let third = deletion_registry_reopen(&dir, &third, "ledger-third.kdbx");
            assert!(
                third.entry(entry).is_none(),
                "an edit between two deletions must not beat the later deletion"
            );
            assert_eq!(third.deleted_objects[&entry.uuid()], Some(merge_ts(40)));
            for group in &groups {
                let id = super::helpers::parse_group_id(group).unwrap();
                assert!(third.group(id).is_none());
                assert_eq!(third.deleted_objects[&id.uuid()], Some(merge_ts(40)));
            }
            // Source attachment retention is a separate merge-ownership audit;
            // record absence does not establish erasure of unreferenced bytes.
            let repeated = super::merge::merge_databases(&third, y).unwrap();
            assert!(repeated.entry(entry).is_none());
        }
        assert_eq!(merged.deleted_objects[&entry.uuid()], Some(merge_ts(40)));
    }
    edited
        .update_entry_flags(&entry.uuid().to_string(), None, Some(true), None)
        .unwrap();
    edited
        .require_db_mut()
        .unwrap()
        .entry_mut(entry)
        .unwrap()
        .times
        .last_modification = Some(merge_ts(50));
    edited.save().unwrap();
    edited.close();
    edited.open(&edited_path, "synthetic-only", None).unwrap();
    let merged = super::merge::merge_databases(&early, &late).unwrap();
    for (a, b) in [
        (&merged, edited.require_db().unwrap()),
        (edited.require_db().unwrap(), &merged),
    ] {
        let future = super::merge::merge_databases(a, b).unwrap();
        let future = deletion_registry_reopen(&dir, &future, "ledger-future-edit.kdbx");
        let record = future
            .entry(entry)
            .expect("an edit after the latest deletion keeps the existing winner policy");
        assert!(record.quality_check);
        assert_eq!(record.times.last_modification, Some(merge_ts(50)));
        assert!(
            record
                .attachment_by_name("ledger.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic ledger payload"
        );
        let repeated = super::merge::merge_databases(&future, b).unwrap();
        assert_eq!(
            repeated.entry(entry).unwrap().times.last_modification,
            Some(merge_ts(50))
        );
    }
    assert_eq!(early.deleted_objects[&entry.uuid()], Some(merge_ts(20)));
    assert_eq!(late.deleted_objects[&entry.uuid()], Some(merge_ts(40)));
    assert!(
        base.entry(entry).is_some(),
        "merge never mutates its original inputs"
    );
}

#[test]
fn deletion_registry_keeps_latest_entry_deletion_for_a_third_replica() {
    assert_deletion_registry_latest_time_propagates(false);
}

#[test]
fn deletion_registry_keeps_latest_subtree_deletion_for_a_third_replica() {
    assert_deletion_registry_latest_time_propagates(true);
}

fn assert_deletion_registry_unseen_objects_propagate(group_delete: bool) {
    let dir = TempDir::new().unwrap();
    let (base, groups, entry, unseen) = deletion_registry_base(&dir, group_delete);
    let deleted = deletion_registry_delete(
        &dir,
        &base,
        &groups,
        entry,
        merge_ts(40),
        "unseen-delete.kdbx",
    );
    // The recipient shares the lineage but never received the creator's records.
    assert!(unseen.entry(entry).is_none());
    assert_eq!(unseen.iter_all_groups().count(), 1);
    assert!(unseen.deleted_objects.is_empty());
    let unseen = deletion_registry_reopen(&dir, &unseen, "unseen-recipient.kdbx");
    for (a, b) in [(&unseen, &deleted), (&deleted, &unseen)] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "unseen-merged.kdbx");
        for (x, y) in [(&merged, &base), (&base, &merged)] {
            let third = super::merge::merge_databases(x, y).unwrap();
            let third = deletion_registry_reopen(&dir, &third, "unseen-third.kdbx");
            assert!(
                third.entry(entry).is_none(),
                "a deletion must propagate even when the recipient never saw the object"
            );
            assert_eq!(third.deleted_objects[&entry.uuid()], Some(merge_ts(40)));
            for group in &groups {
                assert!(third
                    .group(super::helpers::parse_group_id(group).unwrap())
                    .is_none());
            }
        }
    }
}

#[test]
fn deletion_registry_carries_unseen_entry_tombstones() {
    assert_deletion_registry_unseen_objects_propagate(false);
}

#[test]
fn deletion_registry_carries_unseen_subtree_tombstones() {
    assert_deletion_registry_unseen_objects_propagate(true);
}

#[test]
fn deletion_registry_unions_disjoint_and_known_unknown_times_without_regression() {
    let dir = TempDir::new().unwrap();
    let (session, _) = create_session(&dir);
    let mut local = session.require_db().unwrap().clone();
    let mut remote = local.clone();
    let mut expected = std::collections::HashMap::new();
    for (index, (a, b, result)) in [
        (None, Some(Some(merge_ts(40))), Some(merge_ts(40))),
        (Some(Some(merge_ts(50))), None, Some(merge_ts(50))),
        (
            Some(Some(merge_ts(60))),
            Some(Some(merge_ts(30))),
            Some(merge_ts(60)),
        ),
        (
            Some(Some(merge_ts(20))),
            Some(Some(merge_ts(70))),
            Some(merge_ts(70)),
        ),
        (Some(None), Some(Some(merge_ts(80))), Some(merge_ts(80))),
        (Some(Some(merge_ts(90))), Some(None), Some(merge_ts(90))),
        (Some(None), Some(None), None),
        (None, Some(None), None),
    ]
    .into_iter()
    .enumerate()
    {
        let id = uuid::Uuid::from_u128(0x1000 + index as u128);
        if let Some(time) = a {
            local.deleted_objects.insert(id, time);
        }
        if let Some(time) = b {
            remote.deleted_objects.insert(id, time);
        }
        expected.insert(id, result);
    }
    let local = deletion_registry_reopen(&dir, &local, "disjoint-local.kdbx");
    let remote = deletion_registry_reopen(&dir, &remote, "disjoint-remote.kdbx");
    for (a, b) in [(&local, &remote), (&remote, &local)] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "disjoint-merged.kdbx");
        assert_eq!(merged.deleted_objects, expected);
        let repeated = super::merge::merge_databases(&merged, b).unwrap();
        assert_eq!(repeated.deleted_objects, expected);
        assert_eq!(merged.iter_all_groups().count(), 1);
        assert_eq!(merged.iter_all_entries().count(), 0);
    }
}

#[test]
fn deletion_registry_does_not_import_markers_for_final_active_or_bin_objects() {
    for recycled in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut local, groups, entry, _) = deletion_registry_base(&dir, true);
        let icon = local
            .root_mut()
            .set_icon_custom_new(b"synthetic icon payload".to_vec())
            .id();
        if recycled {
            local.meta.recyclebin_enabled = Some(true);
            let bin = add_bin(&mut local);
            local
                .group_mut(super::helpers::parse_group_id(&groups[0]).unwrap())
                .unwrap()
                .move_to(bin)
                .unwrap();
        }
        let local = deletion_registry_reopen(&dir, &local, "present-local.kdbx");
        let mut remote = local.clone();
        remote
            .deleted_objects
            .insert(icon.uuid(), Some(merge_ts(5)));
        remote
            .deleted_objects
            .insert(entry.uuid(), Some(merge_ts(5)));
        for id in local.iter_all_groups().map(|g| g.id().uuid()) {
            remote.deleted_objects.insert(id, Some(merge_ts(5)));
        }
        let remote = deletion_registry_reopen(&dir, &remote, "present-remote.kdbx");
        let merged = super::merge::merge_databases(&local, &remote).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "present-merged.kdbx");
        assert!(merged.entry(entry).is_some());
        assert!(merged.custom_icon(icon).is_some());
        assert_eq!(
            merged.entry(entry).unwrap().parent().id(),
            local.entry(entry).unwrap().parent().id()
        );
        for id in local.iter_all_groups().map(|g| g.id()) {
            assert!(merged.group(id).is_some());
        }
        assert!(
            merged.deleted_objects.is_empty(),
            "temporary bin detachment must not import a permanent marker for a final survivor"
        );
        assert!(
            merged
                .entry(entry)
                .unwrap()
                .attachment_by_name("ledger.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic ledger payload"
        );
    }
}

#[test]
fn deletion_registry_failed_merge_keeps_original_ledgers_and_objects() {
    let dir = TempDir::new().unwrap();
    let (mut local, _, entry, _) = deletion_registry_base(&dir, false);
    let mut remote = local.clone();
    let id = uuid::Uuid::from_u128(0x2000);
    local.deleted_objects.insert(id, Some(merge_ts(20)));
    remote.deleted_objects.insert(id, Some(merge_ts(40)));
    remote.entry_mut(entry).unwrap().quality_check = false;
    let local_before = local.deleted_objects.clone();
    let remote_before = remote.deleted_objects.clone();
    assert!(
        super::merge::merge_databases(&local, &remote).is_err(),
        "a same-time content conflict still fails before final ledger union"
    );
    assert_eq!(local.deleted_objects, local_before);
    assert_eq!(remote.deleted_objects, remote_before);
    assert!(local.entry(entry).unwrap().quality_check);
    assert!(!remote.entry(entry).unwrap().quality_check);
}

fn merge_orphan_fixture(dir: &TempDir, subtree: bool) -> (Database, Vec<String>, EntryId) {
    let (base, groups, entry, _) = deletion_registry_base(dir, subtree);
    let path = dir.path().join("orphan-source.kdbx");
    save_database(
        &base,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    let parent = groups.last().map(String::as_str).unwrap_or(ROOT_GROUP_UUID);
    let mut input = entry_input(parent, "Synthetic ledger record", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "ledger.txt".into(),
        data: Some(BASE64.encode(b"synthetic second payload")),
    }];
    session
        .update_entry(&entry.uuid().to_string(), &input)
        .unwrap();
    pin_times(session.require_db_mut().unwrap(), entry, merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-only", None).unwrap();
    let db = session.require_db().unwrap().clone();
    assert_eq!(db.num_attachments(), 2);
    assert_eq!(
        db.entry(entry)
            .unwrap()
            .historical(0)
            .unwrap()
            .attachment_by_name("ledger.txt")
            .unwrap()
            .get()
            .as_slice(),
        b"synthetic ledger payload"
    );
    (db, groups, entry)
}

fn assert_merge_does_not_reintroduce_orphan_payloads(subtree: bool) {
    let dir = TempDir::new().unwrap();
    let (stale, groups, entry) = merge_orphan_fixture(&dir, subtree);
    let deleted = deletion_registry_delete(
        &dir,
        &stale,
        &groups,
        entry,
        merge_ts(40),
        "orphan-deleted.kdbx",
    );
    assert_eq!(
        deleted.num_attachments(),
        0,
        "actual deletion must succeed before merge is tested"
    );
    for (a, b) in [(&deleted, &stale), (&stale, &deleted)] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "orphan-merged.kdbx");
        assert!(merged.entry(entry).is_none());
        assert!(merged
            .iter_all_attachments()
            .all(|attachment| attachment.entries(true).next().is_none()));
        assert_eq!(
            merged.num_attachments(),
            0,
            "merge must not reintroduce rejected current/history payloads"
        );
        assert_eq!(merged.deleted_objects[&entry.uuid()], Some(merge_ts(40)));
        for group in &groups {
            assert!(merged
                .group(super::helpers::parse_group_id(group).unwrap())
                .is_none());
        }
        let repeated = super::merge::merge_databases(&merged, b).unwrap();
        assert_eq!(
            deletion_registry_reopen(&dir, &repeated, "orphan-repeated.kdbx").num_attachments(),
            0
        );
    }
    assert_eq!(
        stale.num_attachments(),
        2,
        "merge keeps original inputs intact"
    );
}

#[test]
fn merge_orphan_deleted_entry_does_not_restore_current_and_history_bytes() {
    assert_merge_does_not_reintroduce_orphan_payloads(false);
}

#[test]
fn merge_orphan_deleted_subtree_does_not_restore_current_and_history_bytes() {
    assert_merge_does_not_reintroduce_orphan_payloads(true);
}

#[test]
fn merge_orphan_preserves_only_original_local_orphan_headers() {
    let dir = TempDir::new().unwrap();
    let (base, groups, entry) = merge_orphan_fixture(&dir, false);
    let deleted = deletion_registry_delete(
        &dir,
        &base,
        &groups,
        entry,
        merge_ts(40),
        "orphan-empty.kdbx",
    );
    let mut with_orphan = base.clone();
    with_orphan.entry_mut(entry).unwrap().history = None;
    with_orphan.rebuild_attachment_references();
    let with_orphan = deletion_registry_reopen(&dir, &with_orphan, "orphan-original.kdbx");
    assert_eq!(with_orphan.num_attachments(), 2);
    assert_eq!(
        with_orphan
            .iter_all_attachments()
            .filter(|attachment| attachment.entries(true).next().is_none())
            .count(),
        1
    );
    for (a, b, expected) in [(&with_orphan, &deleted, 1), (&deleted, &with_orphan, 0)] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged = deletion_registry_reopen(&dir, &merged, "orphan-original-merged.kdbx");
        assert!(merged.entry(entry).is_none());
        assert_eq!(merged.num_attachments(), expected);
        if expected == 1 {
            assert_eq!(
                merged
                    .iter_all_attachments()
                    .next()
                    .unwrap()
                    .get()
                    .as_slice(),
                b"synthetic ledger payload"
            );
        }
        let repeated = super::merge::merge_databases(&merged, b).unwrap();
        assert_eq!(
            deletion_registry_reopen(&dir, &repeated, "orphan-original-repeated.kdbx")
                .num_attachments(),
            expected
        );
    }
    assert_eq!(with_orphan.num_attachments(), 2);
    assert_eq!(deleted.num_attachments(), 0);
}

fn assert_nested_delete_preserves_newer_descendant(group_edit: bool) {
    let dir = TempDir::new().unwrap();
    let (mut deleted, path) = create_session(&dir);
    let mut groups = Vec::new();
    let mut parent = ROOT_GROUP_UUID.to_owned();
    for name in ["Synthetic parent", "Synthetic middle", "Synthetic leaf"] {
        deleted
            .add_group(&GroupInput {
                parent_uuid: Some(parent.clone()),
                name: name.into(),
                icon: None,
            })
            .unwrap();
        parent = deleted
            .require_db()
            .unwrap()
            .iter_all_groups()
            .find(|group| group.name == name)
            .unwrap()
            .id()
            .uuid()
            .to_string();
        groups.push(parent.clone());
    }
    deleted
        .add_entry(&entry_input(
            &parent,
            "Synthetic newer descendant",
            "",
            "",
            "",
        ))
        .unwrap();
    let entry_id = deleted
        .require_db()
        .unwrap()
        .group(super::helpers::parse_group_id(&parent).unwrap())
        .unwrap()
        .entries()
        .next()
        .unwrap()
        .id();
    deleted
        .add_entry(&entry_input(
            &groups[0],
            "Synthetic old sibling",
            "",
            "",
            "",
        ))
        .unwrap();
    let sibling_id = deleted
        .require_db()
        .unwrap()
        .group(super::helpers::parse_group_id(&groups[0]).unwrap())
        .unwrap()
        .entries()
        .next()
        .unwrap()
        .id();
    let sibling_group = deleted
        .require_db_mut()
        .unwrap()
        .group_mut(super::helpers::parse_group_id(&groups[1]).unwrap())
        .unwrap()
        .add_group()
        .id();
    {
        let db = deleted.require_db_mut().unwrap();
        db.meta.recyclebin_enabled = Some(false);
        let ids: Vec<_> = db.iter_all_groups().map(|group| group.id()).collect();
        for id in ids {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_modification = Some(merge_ts(10));
            group.times.location_changed = Some(merge_ts(10));
        }
        pin_times(db, entry_id, merge_ts(10));
        pin_times(db, sibling_id, merge_ts(10));
    }
    deleted.save().unwrap();
    deleted.close();
    deleted.open(&path, "master-password", None).unwrap();
    let stale = deleted.require_db().unwrap().clone();
    deleted.delete_group(&groups[0]).unwrap();
    deleted.save().unwrap();
    deleted.close();
    deleted.open(&path, "master-password", None).unwrap();
    let deleted_at = deleted.require_db().unwrap().deleted_objects[&entry_id.uuid()].unwrap();
    let newer_at = deleted_at + chrono::Duration::minutes(1);
    let edited_path = dir.path().join("nested-edited.kdbx");
    save_database(
        &stale,
        &edited_path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut edited = VaultSession::default();
    edited.open(&edited_path, "synthetic-only", None).unwrap();
    if group_edit {
        edited
            .rename_group(&groups[2], "Synthetic renamed leaf")
            .unwrap();
        edited
            .require_db_mut()
            .unwrap()
            .group_mut(super::helpers::parse_group_id(&groups[2]).unwrap())
            .unwrap()
            .times
            .last_modification = Some(newer_at);
    } else {
        edited
            .update_entry_flags(&entry_id.uuid().to_string(), None, Some(false), None)
            .unwrap();
        edited
            .require_db_mut()
            .unwrap()
            .entry_mut(entry_id)
            .unwrap()
            .times
            .last_modification = Some(newer_at);
    }
    edited.save().unwrap();
    edited.close();
    edited.open(&edited_path, "synthetic-only", None).unwrap();
    for (a, b) in [
        (edited.require_db().unwrap(), deleted.require_db().unwrap()),
        (deleted.require_db().unwrap(), edited.require_db().unwrap()),
    ] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged_path = dir.path().join("nested-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        let merged = reopened.require_db().unwrap();
        if group_edit {
            let group = merged
                .group(super::helpers::parse_group_id(&groups[2]).unwrap())
                .expect("a newer nested group edit must not be cascaded away");
            assert_eq!(group.name, "Synthetic renamed leaf");
            assert_eq!(group.times.last_modification, Some(newer_at));
        } else {
            let entry = merged
                .entry(entry_id)
                .expect("a newer deep entry edit must survive ancestor deletion");
            assert!(!entry.quality_check);
            assert_eq!(entry.times.last_modification, Some(newer_at));
        }
        for uuid in &groups {
            assert!(
                merged
                    .group(super::helpers::parse_group_id(uuid).unwrap())
                    .is_some(),
                "surviving descendants retain their ancestry"
            );
            assert!(
                !merged
                    .deleted_objects
                    .contains_key(&super::helpers::parse_group_id(uuid).unwrap().uuid()),
                "retained ancestors have no delayed deletion marker"
            );
        }
        assert!(
            merged.entry(sibling_id).is_none(),
            "unchanged siblings must still be deleted"
        );
        assert!(
            merged.group(sibling_group).is_none(),
            "unchanged sibling groups must still be deleted"
        );
        assert!(merged.deleted_objects.contains_key(&sibling_id.uuid()));
        assert!(merged.deleted_objects.contains_key(&sibling_group.uuid()));
        if group_edit {
            assert!(
                merged.entry(entry_id).is_none(),
                "newer group metadata does not veto the entry's deletion"
            );
        }
        let repeated = super::merge::merge_databases(merged, b).unwrap();
        assert_eq!(
            repeated.iter_all_groups().count(),
            merged.iter_all_groups().count()
        );
        assert_eq!(
            repeated.iter_all_entries().count(),
            merged.iter_all_entries().count()
        );
    }
}

#[test]
fn nested_deletion_keeps_a_newer_deep_entry_edit_after_reopen() {
    assert_nested_delete_preserves_newer_descendant(false);
}
#[test]
fn nested_deletion_keeps_a_newer_deep_group_edit_after_reopen() {
    assert_nested_delete_preserves_newer_descendant(true);
}

fn assert_nested_delete_preserves_moved_out_descendant(move_group: bool) {
    let dir = TempDir::new().unwrap();
    let (mut moved, path) = create_session(&dir);
    let parent_id = moved.require_db_mut().unwrap().root_mut().add_group().id();
    let middle_id = moved
        .require_db_mut()
        .unwrap()
        .group_mut(parent_id)
        .unwrap()
        .add_group()
        .id();
    let leaf_id = moved
        .require_db_mut()
        .unwrap()
        .group_mut(middle_id)
        .unwrap()
        .add_group()
        .id();
    let entry_id = moved
        .require_db_mut()
        .unwrap()
        .group_mut(leaf_id)
        .unwrap()
        .add_entry()
        .id();
    {
        let db = moved.require_db_mut().unwrap();
        db.meta.recyclebin_enabled = Some(false);
        for id in [parent_id, middle_id, leaf_id] {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_modification = Some(merge_ts(10));
            group.times.location_changed = Some(merge_ts(10));
        }
        pin_times(db, entry_id, merge_ts(10));
        db.entry_mut(entry_id).unwrap().times.location_changed = Some(merge_ts(10));
    }
    moved.save().unwrap();
    moved.close();
    moved.open(&path, "master-password", None).unwrap();
    let stale = moved.require_db().unwrap().clone();
    if move_group {
        // There is no first-party group-move command. Model a foreign client
        // using the dependency's tracked group relocation contract.
        let db = moved.require_db_mut().unwrap();
        let root = db.root().id();
        db.group_mut(leaf_id)
            .unwrap()
            .track_changes()
            .move_to(root)
            .unwrap();
    } else {
        moved
            .move_entry(&entry_id.uuid().to_string(), ROOT_GROUP_UUID)
            .unwrap();
    }
    moved.delete_group(&parent_id.uuid().to_string()).unwrap();
    moved.save().unwrap();
    moved.close();
    moved.open(&path, "master-password", None).unwrap();
    for (a, b) in [
        (&stale, moved.require_db().unwrap()),
        (moved.require_db().unwrap(), &stale),
    ] {
        let merged = super::merge::merge_databases(a, b).unwrap();
        let merged_path = dir.path().join("moved-out-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        let db = reopened.require_db().unwrap();
        assert!(db.group(parent_id).is_none());
        assert!(db.group(middle_id).is_none());
        let entry = db
            .entry(entry_id)
            .expect("a moved-out descendant is outside the deleted subtree");
        if move_group {
            assert_eq!(entry.parent().id(), leaf_id);
            assert_eq!(
                db.group(leaf_id).unwrap().parent().unwrap().id(),
                db.root().id()
            );
            assert!(!db.deleted_objects.contains_key(&leaf_id.uuid()));
        } else {
            assert_eq!(entry.parent().id(), db.root().id());
            assert!(db.group(leaf_id).is_none());
        }
        assert!(!db.deleted_objects.contains_key(&entry_id.uuid()));
        let repeated = super::merge::merge_databases(db, b).unwrap();
        assert!(repeated.entry(entry_id).is_some());
        assert!(repeated.group(parent_id).is_none());
    }
}

#[test]
fn nested_deletion_keeps_an_entry_moved_out_before_parent_deletion() {
    assert_nested_delete_preserves_moved_out_descendant(false);
}

#[test]
fn nested_deletion_keeps_a_group_moved_out_before_parent_deletion() {
    assert_nested_delete_preserves_moved_out_descendant(true);
}

#[test]
fn delete_entries_moves_all_to_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let mut uuids = Vec::new();
    for i in 0..3 {
        let state = session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: format!("E{i}"),
                username: "".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            })
            .unwrap();
        uuids.push(state.root.entries.last().unwrap().uuid.clone());
    }
    let state = session.delete_entries(&uuids).unwrap();
    assert!(state.root.entries.is_empty());
    assert_eq!(state.root.children[0].entries.len(), 3);
    assert!(state.root.children[0].is_recycle_bin);

    // Second pass permanently deletes the recycled entries; the now-empty
    // recycle bin no longer occupies a slot in the tree.
    let state = session.delete_entries(&uuids).unwrap();
    assert!(state.root.children.iter().all(|g| !g.is_recycle_bin));
}

#[test]
fn ensure_tcato_allowed_rejects_recycle_bin_entries() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Fill me".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();

    // A live entry is fillable.
    assert!(session.ensure_tcato_allowed(&uuid).is_ok());

    // Once deleted into the recycle bin it is rejected (uuids survive the move).
    let binned = session.delete_entries(std::slice::from_ref(&uuid)).unwrap();
    let bin = binned
        .root
        .children
        .iter()
        .find(|g| g.is_recycle_bin)
        .unwrap();
    assert_eq!(bin.entries.last().unwrap().uuid, uuid);
    let err = session.ensure_tcato_allowed(&uuid).unwrap_err();
    assert!(err.contains("回收站"), "unexpected error: {err}");

    // Unknown uuids are rejected as missing, not as recycled.
    assert!(session
        .ensure_tcato_allowed("00000000-0000-0000-0000-000000000000")
        .is_err());
}

#[test]
fn entry_has_totp_reflects_otp_seed_presence() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let with_totp = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "2FA".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: String::new(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let plain = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Plain".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let totp_uuid = with_totp.root.entries.last().unwrap().uuid.clone();
    let plain_uuid = plain.root.entries.last().unwrap().uuid.clone();
    assert!(session.entry_has_totp(&totp_uuid).unwrap());
    assert!(!session.entry_has_totp(&plain_uuid).unwrap());
    assert!(session
        .entry_has_totp("00000000-0000-0000-0000-000000000000")
        .is_err());
}

#[test]
fn tcato_last_window_records_and_reads_per_entry() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    assert_eq!(session.tcato_last_window("uuid-1"), None);
    session.note_tcato_window("uuid-1", "Login - Chrome");
    session.note_tcato_window("uuid-2", "Terminal");
    assert_eq!(
        session.tcato_last_window("uuid-1"),
        Some("Login - Chrome".to_owned())
    );
    assert_eq!(
        session.tcato_last_window("uuid-2"),
        Some("Terminal".to_owned())
    );
    // Re-targeting the same entry overwrites, never duplicates.
    session.note_tcato_window("uuid-1", "Login - Edge");
    assert_eq!(
        session.tcato_last_window("uuid-1"),
        Some("Login - Edge".to_owned())
    );
}

#[test]
fn update_entries_applies_patch_to_all_uuids_and_skips_absent_fields() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let mut uuids = Vec::new();
    for i in 0..3 {
        let state = session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: format!("E{i}"),
                username: format!("user{i}"),
                password: "secret".into(),
                url: format!("https://e{i}.example"),
                notes: "note".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            })
            .unwrap();
        uuids.push(state.root.entries.last().unwrap().uuid.clone());
    }

    let patch = EntryPatch {
        title: Some("Renamed".into()),
        username: Some("shared".into()),
        ..EntryPatch::default()
    };
    let state = session.update_entries(&uuids, &patch).unwrap();
    assert_eq!(state.root.entries.len(), 3);
    for (i, entry) in state.root.entries.iter().enumerate() {
        assert_eq!(entry.title, "Renamed");
        assert_eq!(entry.username, "shared");
        assert_eq!(
            session.get_entry_password(&entry.uuid).unwrap(),
            "secret",
            "untouched password must survive"
        );
        assert_eq!(
            entry.url,
            format!("https://e{i}.example"),
            "absent url field must stay untouched"
        );
    }
    let history = session.get_entry_history(&uuids[0]).unwrap();
    assert!(
        !history.is_empty(),
        "each patched entry gains a history snapshot"
    );
}

#[test]
fn update_entries_empty_strings_and_clear_flags_clear_optional_attributes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "E".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: Some("2026-12-31T23:59:00Z".into()),
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(Some(7)),
            color: Some("#2288FF".into()),
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    assert!(state.root.entries[0].has_totp);

    let patch = EntryPatch {
        totp: Some("".into()),
        clear_expires: true,
        clear_icon: true,
        clear_color: true,
        ..EntryPatch::default()
    };
    let state = session.update_entries(&[uuid], &patch).unwrap();
    let entry = &state.root.entries[0];
    assert!(!entry.has_totp, "empty totp clears the seed");
    assert_eq!(entry.expires, None, "clear_expires removes the expiry");
    assert!(
        entry.icon.is_none(),
        "clear_icon resets to the default icon"
    );
    assert!(entry.color.is_none(), "clear_color removes the tag");
    assert_eq!(entry.title, "E", "absent fields stay untouched");
    assert_eq!(
        session.get_entry_password(&entry.uuid).unwrap(),
        "p",
        "untouched password must survive"
    );
}

#[test]
fn update_entries_sets_expiry_icon_and_color() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "E".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    let patch = EntryPatch {
        expires: Some("2027-06-01T12:00:00Z".into()),
        icon: Some(5),
        color: Some("#00CC66".into()),
        tags: None,
        ..EntryPatch::default()
    };
    let state = session.update_entries(&[uuid], &patch).unwrap();
    let entry = &state.root.entries[0];
    assert_eq!(entry.expires.as_deref(), Some("2027-06-01T12:00:00Z"));
    assert_eq!(entry.icon, Some(5));
    assert_eq!(entry.color.as_deref(), Some("#00CC66"));
}

#[test]
fn update_entries_unknown_uuid_errors_and_empty_list_is_a_noop() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let before = session.state().unwrap().unwrap();
    assert!(!before.dirty, "fresh session is clean");
    let patch = EntryPatch {
        title: Some("X".into()),
        ..EntryPatch::default()
    };
    let err = session
        .update_entries(&["00000000-0000-0000-0000-000000000000".into()], &patch)
        .unwrap_err();
    assert!(err.contains("条目不存在"));
    assert_eq!(
        session.state().unwrap().unwrap().dirty,
        before.dirty,
        "failed batch must not change the dirty flag"
    );

    let state = session.update_entries(&[], &patch).unwrap();
    assert_eq!(
        state.dirty, before.dirty,
        "empty batch must not mark the vault dirty"
    );
}

#[test]
fn update_entries_is_atomic_on_unknown_uuid() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let mut uuids = Vec::new();
    for i in 0..2 {
        let state = session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: format!("E{i}"),
                username: "".into(),
                password: "p".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            })
            .unwrap();
        uuids.push(state.root.entries.last().unwrap().uuid.clone());
    }
    // A batch with a valid entry first and an unknown uuid second must
    // abort the whole batch: no entry may change, no history recorded.
    let patch = EntryPatch {
        title: Some("Batch".into()),
        ..EntryPatch::default()
    };
    let err = session
        .update_entries(
            &[
                uuids[0].clone(),
                "00000000-0000-0000-0000-000000000000".into(),
            ],
            &patch,
        )
        .unwrap_err();
    assert!(err.contains("条目不存在"));
    let state = session.state().unwrap().unwrap();
    assert_eq!(state.root.entries[0].title, "E0", "no partial application");
    assert_eq!(state.root.entries[1].title, "E1");
    let history = session.get_entry_history(&uuids[0]).unwrap();
    assert!(history.is_empty(), "no history snapshot on aborted batch");
}

#[test]
fn save_clears_dirty_and_persists() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Inbox".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let saved = session.save().unwrap();
    assert!(!saved.dirty);
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Mail");
    assert_eq!(state.root.children[0].entries.len(), 1);
}

#[test]
fn save_as_writes_new_file_and_switches_session_target() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let new_path = dir.path().join("copy.kdbx");
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Inbox".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let state = session.save_as(&new_path).unwrap();
    assert_eq!(state.path, new_path.to_string_lossy());
    assert!(!state.dirty, "save as marks the session clean");

    // The new file holds the data; the original file was never touched.
    let mut reopened = VaultSession::default();
    let state = reopened.open(&new_path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Mail");
    assert_eq!(state.root.children[0].entries.len(), 1);
    drop(reopened);
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert!(
        state.root.children.is_empty(),
        "original file must keep its pre-save-as content"
    );
    drop(reopened);

    // Subsequent edits and saves go to the new target.
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "After".into(),
            username: "".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened.open(&new_path, "master-password", None).unwrap();
    assert_eq!(state.root.entries.len(), 1);
    assert_eq!(state.root.entries[0].title, "After");
}

#[test]
fn save_as_failure_keeps_session_untouched() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    let missing_dir = dir.path().join("no-such-dir").join("v.kdbx");

    let err = session.save_as(&missing_dir).unwrap_err();
    assert!(!err.is_empty(), "saving into a missing directory must fail");
    let state = session.state().unwrap().unwrap();
    assert_eq!(
        state.path,
        path.to_string_lossy(),
        "session target unchanged"
    );
    assert_eq!(state.root.children.len(), 1);
    assert!(state.dirty, "unsaved edits remain dirty");
}

#[test]
fn save_as_from_remote_session_switches_to_local() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local_dir = dir.path().join("local");
    let mut session = VaultSession::default();
    let state = session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local_dir,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert!(state.path.starts_with("s3://"));
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Local".into(),
        })
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: state.root.children[0].uuid.clone(),
            title: "Exported".into(),
            username: "".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let local_path = dir.path().join("exported.kdbx");
    let state = session.save_as(&local_path).unwrap();
    assert_eq!(state.path, local_path.to_string_lossy());
    assert!(!state.dirty);

    // Later saves are local: the S3 object must not receive the group.
    session.save().unwrap();
    let remote_db = Database::parse(
        &storage.get("vaults/seed.kdbx").unwrap(),
        DatabaseKey::new().with_password("pw"),
    )
    .unwrap();
    assert_eq!(
        remote_db.root().groups().count(),
        0,
        "remote target must not receive post-save-as changes"
    );
    let mut reopened = VaultSession::default();
    let state = reopened.open(&local_path, "pw", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Local");
}

#[test]
fn snapshot_cache_serves_unchanged_state_without_rebuild() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    // Repeated reads must be consistent even with the cache: same tree,
    // same dirty flag, and edits invalidate the cache.
    let first = session.state().unwrap().unwrap();
    assert_eq!(first.root.children.len(), 1);
    let second = session.state().unwrap().unwrap();
    assert_eq!(second.root.children.len(), 1);
    assert_eq!(second.root.children[0].name, "Mail");
    assert_eq!(second.dirty, first.dirty);

    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Work".into(),
        })
        .unwrap();
    let third = session.state().unwrap().unwrap();
    assert_eq!(third.root.children.len(), 2);
    assert!(third.dirty, "edit must be reflected and keep dirty=true");
}

#[test]
fn concurrent_edit_during_save_keeps_dirty_flag() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: state.root.children[0].uuid.clone(),
            title: "Inbox".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    // An edit lands between the save's prepare (locked) and completion
    // (locked again): the completion must not clear the new dirty state.
    let job = session.prepare_save(false).unwrap();
    let revision = job.revision;
    persist_save(job).unwrap();
    session.mark_dirty();
    let state = session.complete_save(revision, [0u8; 32]).unwrap();
    assert!(state.dirty, "edit during save must stay dirty");
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Mail");
    assert_eq!(state.root.children[0].entries.len(), 1);
}

#[test]
fn empty_group_remains_visible_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);

    // A freshly created empty group is visible so the user can populate it.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "New".into(),
        })
        .unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "New");
    assert!(state.root.children[0].entries.is_empty());

    // Even without saving, re-reading the session keeps it visible.
    let again = session.state().unwrap().unwrap();
    assert_eq!(again.root.children.len(), 1);

    // After persisting and reopening, the still-empty group stays visible.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "New");
    assert!(state.root.children[0].entries.is_empty());
}

#[test]
fn empty_child_group_stays_visible_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let parent = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Parent".into(),
        })
        .unwrap()
        .root
        .children[0]
        .uuid
        .clone();
    // A nested group inside the parent is empty; both levels stay visible.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(parent.clone()),
            icon: None,
            name: "EmptyChild".into(),
        })
        .unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].children.len(), 1);
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].children.len(), 1);
    assert_eq!(state.root.children[0].children[0].name, "EmptyChild");
}

#[test]
fn entry_expiry_roundtrip_and_clear() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Expiring".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: Some("2020-01-01T00:00:00Z".to_owned()),
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry = &state.root.entries[0];
    assert_eq!(entry.expires.as_deref(), Some("2020-01-01T00:00:00Z"));
    assert!(entry.expired, "past expiry should be flagged");

    // Clearing the expiry marks the entry as not expired.
    let state = session
        .update_entry(
            &entry.uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Expiring".into(),
                username: "u".into(),
                password: "p".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    let entry = &state.root.entries[0];
    assert!(entry.expires.is_none());
    assert!(!entry.expired);

    // A future expiry persists across save/reopen.
    session
        .update_entry(
            &entry.uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Expiring".into(),
                username: "u".into(),
                password: "p".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: Some("2099-12-31T23:59:59Z".to_owned()),
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let entry = &state.root.entries[0];
    assert_eq!(entry.expires.as_deref(), Some("2099-12-31T23:59:59Z"));
    assert!(!entry.expired);
}

#[test]
fn disabled_expiry_flag_never_marks_entry_expired() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("official.kdbx");
    let mut db = keepass::Database::new();
    let past = chrono::NaiveDate::from_ymd_opt(2020, 1, 1)
        .unwrap()
        .and_hms_opt(0, 0, 0)
        .unwrap();
    let mut root = db.root_mut();
    // KeePass default: expiry timestamp present, expiry disabled.
    let mut disabled = root.add_entry();
    disabled.set_unprotected(FIELD_TITLE, "Disabled");
    disabled.set_unprotected(FIELD_PASSWORD, "p");
    disabled.times.expiry = Some(past);
    disabled.times.expires = Some(false);
    // Expiry status never set: `expires = None`.
    let mut unset = root.add_entry();
    unset.set_unprotected(FIELD_TITLE, "Unset");
    unset.set_unprotected(FIELD_PASSWORD, "p");
    unset.times.expiry = Some(past);
    unset.times.expires = None;
    save_database(
        &db,
        &path,
        DatabaseKey::new().with_password("master-password"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    let state = session.open(&path, "master-password", None).unwrap();
    assert_eq!(state.root.entries.len(), 2);
    for entry in &state.root.entries {
        assert!(
            entry.expires.is_none(),
            "{} should not expose expiry",
            entry.title
        );
        assert!(
            !entry.expired,
            "{} should not be flagged expired",
            entry.title
        );
    }

    // A genuinely enabled past expiry is still flagged after reopen.
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Genuine".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: Some("2020-01-01T00:00:00Z".to_owned()),
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let state = session.state().unwrap().unwrap();
    let genuine = state
        .root
        .entries
        .iter()
        .find(|e| e.title == "Genuine")
        .expect("added entry should be present");
    assert!(genuine.expired, "enabled past expiry should be flagged");
}

#[test]
fn change_master_key_reencrypts_and_reopens_with_new_credentials() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Loopback".into(),
            username: "root".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let state = session.change_master_key("new-password", None).unwrap();
    assert!(!state.dirty);
    assert_eq!(state.root.entries.len(), 1);
    drop(session);

    // The old password no longer opens the vault.
    let mut wrong = VaultSession::default();
    assert!(wrong.open(&path, "master-password", None).is_err());
    // The new password does, and the entry is intact.
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "new-password", None).unwrap();
    assert_eq!(state.root.entries.len(), 1);
    assert_eq!(state.root.entries[0].title, "Loopback");
}

#[test]
fn change_master_key_refusals_keep_existing_credentials_and_session() {
    let dir = TempDir::new().unwrap();
    let keyfile = dir.path().join("synthetic-new.key");
    std::fs::write(&keyfile, b"0123456789abcdef0123456789abcdef").unwrap();

    let mut closed = VaultSession::default();
    assert!(closed
        .change_master_key("synthetic-new", Some(&keyfile))
        .is_err());
    assert!(closed.password.is_none());
    assert!(closed.keyfile.is_none());

    let (mut session, path) = create_session(&dir);
    let original = std::fs::read(&path).unwrap();
    assert!(session
        .change_master_key("synthetic-new", Some(&dir.path().join("missing.key")))
        .is_err());
    assert!(session.password.as_deref() == Some("master-password"));
    assert!(session.keyfile.is_none());

    // An owned empty directory at the file target forces a write refusal.
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(session
        .change_master_key("synthetic-new", Some(&keyfile))
        .is_err());
    assert!(session.password.as_deref() == Some("master-password"));
    assert!(session.keyfile.is_none());
    assert!(path.is_dir());
    assert!(session.state().unwrap().is_some());
    assert!(!session.is_read_only());

    std::fs::remove_dir(&path).unwrap();
    std::fs::write(&path, original).unwrap();
    assert!(session.save().is_ok());
    session.close();
    let mut reopened = VaultSession::default();
    assert!(reopened
        .open(&path, "synthetic-new", Some(&keyfile))
        .is_err());
    assert!(reopened.open(&path, "master-password", None).is_ok());
}

#[test]
fn change_master_key_supports_keyfile_only_and_keeps_session_alive() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let keyfile = dir.path().join("keyfile.key");
    std::fs::write(&keyfile, b"0123456789abcdef0123456789abcdef").unwrap();

    let state = session
        .change_master_key("", Some(&keyfile))
        .expect("keyfile-only vault should save");
    assert!(!state.dirty);
    // Session continues to work with the new key in memory.
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "After".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    assert_eq!(state.root.entries.len(), 1);
    let saved = session.save().unwrap();
    assert!(!saved.dirty);
    drop(session);

    // Reopens with the keyfile only.
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "", Some(&keyfile)).unwrap();
    assert_eq!(state.root.entries.len(), 1);
    assert_eq!(state.root.entries[0].title, "After");
}

#[derive(Clone, Copy)]
enum KeyfileReplacementBoundary {
    Local,
    Remote,
    Master,
}

fn check_native_keyfile_replacement(boundary: KeyfileReplacementBoundary) {
    for next_has_keyfile in [false, true] {
        let dir = TempDir::new().unwrap();
        let old_keyfile = dir.path().join("old.key");
        let next_keyfile = dir.path().join("next.key");
        std::fs::write(&old_keyfile, [3u8; 32]).unwrap();
        std::fs::write(&next_keyfile, [7u8; 32]).unwrap();
        let old_path = dir.path().join("old.kdbx");
        let next_path = dir.path().join("next.kdbx");
        let storage = crate::remote::MemoryStorage::default();
        let mut session = VaultSession::default();
        session
            .create(
                &old_path,
                "synthetic-old",
                "Aes",
                "Aes256",
                "None",
                Some(&old_keyfile),
            )
            .unwrap();
        let next_file = next_has_keyfile.then_some(next_keyfile.as_path());
        match boundary {
            KeyfileReplacementBoundary::Local => session
                .create(
                    &next_path,
                    "synthetic-new",
                    "Aes",
                    "Aes256",
                    "None",
                    next_file,
                )
                .unwrap(),
            KeyfileReplacementBoundary::Remote => session
                .create_remote(
                    Arc::new(storage.clone()),
                    "next.kdbx",
                    "synthetic-new",
                    "Aes",
                    "Aes256",
                    "None",
                    next_file,
                    RemoteMode::InMemory,
                    dir.path(),
                    3,
                    DEFAULT_BACKUP_TEMPLATE,
                )
                .unwrap(),
            KeyfileReplacementBoundary::Master => session
                .change_master_key("synthetic-new", next_file)
                .unwrap(),
        };
        let next_bytes = next_has_keyfile.then_some(&[7u8; 32][..]);
        assert!(session.keyfile.as_deref() == next_bytes);
        assert!(session.password.as_deref() == Some("synthetic-new"));
        session.require_db_mut().unwrap().meta.database_name = Some("Synthetic retained".into());
        session.mark_dirty();
        assert!(!session.save().unwrap().dirty);
        session.close();

        let persisted = match boundary {
            KeyfileReplacementBoundary::Local => std::fs::read(&next_path).unwrap(),
            KeyfileReplacementBoundary::Remote => storage.get("next.kdbx").unwrap(),
            KeyfileReplacementBoundary::Master => std::fs::read(&old_path).unwrap(),
        };
        let old = super::helpers::build_database_key("synthetic-old", Some(&[3u8; 32])).unwrap();
        assert!(keepass::Database::parse(&persisted, old).is_err());
        let next = super::helpers::build_database_key("synthetic-new", next_bytes).unwrap();
        let reopened = keepass::Database::parse(&persisted, next).unwrap();
        assert!(reopened.meta.database_name.as_deref() == Some("Synthetic retained"));
    }
}

#[test]
fn keyfile_replacement_local_keeps_new_credentials_through_save_and_reopen() {
    check_native_keyfile_replacement(KeyfileReplacementBoundary::Local);
}

#[test]
fn keyfile_replacement_remote_keeps_new_credentials_through_save_and_reopen() {
    check_native_keyfile_replacement(KeyfileReplacementBoundary::Remote);
}

#[test]
fn keyfile_replacement_master_keeps_new_credentials_through_save_and_reopen() {
    check_native_keyfile_replacement(KeyfileReplacementBoundary::Master);
}

#[test]
fn keyfile_preparation_refusals_keep_the_existing_session() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let keyfile = dir.path().join("synthetic-factor.key");
    std::fs::write(&keyfile, [5u8; 32]).unwrap();
    let broken = dir.path().join("broken.kdbx");
    std::fs::write(&broken, b"synthetic invalid database").unwrap();
    let storage = crate::remote::MemoryStorage::default();
    storage.seed("broken.kdbx", b"synthetic invalid database".to_vec());
    let mut refuse = |attempt: &mut dyn FnMut(&mut VaultSession) -> Result<VaultState, String>| {
        let before = session.require_db().unwrap().clone();
        let path = session.path.clone();
        assert!(attempt(&mut session).is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(session.path, path);
        assert!(session.password.as_deref() == Some("master-password"));
        assert!(session.keyfile.is_none());
    };
    refuse(&mut |session| session.open(&broken, "synthetic-new", Some(&keyfile)));
    refuse(&mut |session| {
        session.create(
            &dir.path().join("new.kdbx"),
            "synthetic-new",
            "Aes",
            "invalid-cipher",
            "None",
            Some(&keyfile),
        )
    });
    refuse(&mut |session| {
        session.open_remote(
            Arc::new(storage.clone()),
            "broken.kdbx",
            "synthetic-new",
            Some(&keyfile),
            RemoteMode::InMemory,
            dir.path(),
            0,
            DEFAULT_BACKUP_TEMPLATE,
        )
    });
    refuse(&mut |session| {
        session.create_remote(
            Arc::new(storage.clone()),
            "new.kdbx",
            "synthetic-new",
            "Aes",
            "Aes256",
            "invalid-compression",
            Some(&keyfile),
            RemoteMode::InMemory,
            dir.path(),
            0,
            DEFAULT_BACKUP_TEMPLATE,
        )
    });
    assert!(!dir.path().join("new.kdbx").exists());
    assert!(storage.get("new.kdbx").is_err());
}

#[test]
fn persistence_job_native_local_keyfile_contracts() {
    for factor in [false, true] {
        for boundary in 0..3 {
            let dir = TempDir::new().unwrap();
            let path = dir.path().join("synthetic.kdbx");
            let destination = dir.path().join("synthetic-as.kdbx");
            let keyfile = dir.path().join("synthetic.key");
            std::fs::write(&keyfile, [5u8; 32]).unwrap();
            let keyfile_path = factor.then_some(keyfile.as_path());
            let mut session = VaultSession::default();
            session
                .create(
                    &path,
                    "synthetic-only",
                    "Aes",
                    "Aes256",
                    "None",
                    keyfile_path,
                )
                .unwrap();
            session
                .add_entry(&entry_input(ROOT_GROUP_UUID, "Synthetic job", "", "", ""))
                .unwrap();
            let patch = DatabaseSettingsPatch {
                compression: Some("Gzip".into()),
                ..DatabaseSettingsPatch::default()
            };
            let prepare = |session: &VaultSession| match boundary {
                0 => session.prepare_save(false),
                1 => session.prepare_save_as(&destination),
                _ => session.prepare_database_settings_update(&patch),
            };
            let before = session.require_db().unwrap().clone();
            let bytes = std::fs::read(&path).unwrap();
            let revision = session.revision;
            let job = prepare(&session).unwrap();
            assert!(job.password.as_str() == "synthetic-only");
            assert_eq!(job.keyfile.is_some(), factor);
            drop(job);
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(session.revision, revision);
            assert_eq!(std::fs::read(&path).unwrap(), bytes);
            assert!(!destination.exists());
            let job = prepare(&session).unwrap();
            let (db, outcome) = super::persist::persist_save_with_db(job).unwrap();
            match boundary {
                0 => {
                    session.complete_save(revision, outcome).unwrap();
                }
                1 => {
                    session
                        .complete_save_as(destination.clone(), revision, [0; 32].into())
                        .unwrap();
                }
                _ => {
                    session
                        .complete_database_settings_update(&patch, revision, db, outcome)
                        .unwrap();
                }
            }
            assert!(session.password.as_deref() == Some("synthetic-only"));
            assert_eq!(session.keyfile.is_some(), factor);
            let written = if boundary == 1 { &destination } else { &path };
            session.close();
            session
                .open(written, "synthetic-only", keyfile_path)
                .unwrap();
            assert!(session
                .require_db()
                .unwrap()
                .root()
                .entries()
                .any(|entry| entry.get(FIELD_TITLE) == Some("Synthetic job")));
            if boundary == 2 {
                assert_eq!(
                    session.database_settings().unwrap().unwrap().compression,
                    "Gzip"
                );
            }
            session.close();
        }
    }
}

#[test]
fn persistence_job_native_remote_keyfile_contracts() {
    for factor in [false, true] {
        for merge in [false, true] {
            let dir = TempDir::new().unwrap();
            let path = dir.path().join("synthetic.kdbx");
            let keyfile = dir.path().join("synthetic.key");
            std::fs::write(&keyfile, [5u8; 32]).unwrap();
            let keyfile_path = factor.then_some(keyfile.as_path());
            let mut source = VaultSession::default();
            source
                .create(
                    &path,
                    "synthetic-only",
                    "Aes",
                    "Aes256",
                    "None",
                    keyfile_path,
                )
                .unwrap();
            source
                .add_entry(&entry_input(
                    ROOT_GROUP_UUID,
                    "Synthetic remote job",
                    "",
                    "",
                    "",
                ))
                .unwrap();
            source.save().unwrap();
            source.close();
            let storage = crate::remote::MemoryStorage::default();
            let bytes = std::fs::read(&path).unwrap();
            storage.seed("synthetic.kdbx", bytes.clone());
            let mut session = VaultSession::default();
            session
                .open_remote(
                    Arc::new(storage.clone()),
                    "synthetic.kdbx",
                    "synthetic-only",
                    keyfile_path,
                    RemoteMode::InMemory,
                    dir.path(),
                    0,
                    DEFAULT_BACKUP_TEMPLATE,
                )
                .unwrap();
            let before = session.require_db().unwrap().clone();
            let revision = session.revision;
            if merge {
                drop(session.prepare_remote_merge().unwrap());
            } else {
                drop(session.prepare_remote_refresh().unwrap());
            }
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(session.revision, revision);
            assert_eq!(storage.get("synthetic.kdbx").unwrap(), bytes);
            if merge {
                let result =
                    super::persist::persist_remote_merge(session.prepare_remote_merge().unwrap())
                        .unwrap();
                session.complete_remote_merge(revision, result).unwrap();
            } else {
                let result = super::persist::persist_remote_refresh(
                    session.prepare_remote_refresh().unwrap(),
                )
                .unwrap();
                session.complete_remote_refresh(revision, result).unwrap();
            }
            assert!(session.password.as_deref() == Some("synthetic-only"));
            assert_eq!(session.keyfile.is_some(), factor);
            session.close();
            session
                .open_remote(
                    Arc::new(storage.clone()),
                    "synthetic.kdbx",
                    "synthetic-only",
                    keyfile_path,
                    RemoteMode::InMemory,
                    dir.path(),
                    0,
                    DEFAULT_BACKUP_TEMPLATE,
                )
                .unwrap();
            assert!(session
                .require_db()
                .unwrap()
                .root()
                .entries()
                .any(|entry| entry.get(FIELD_TITLE) == Some("Synthetic remote job")));
            session.close();
        }
    }
}

#[test]
fn delete_group_moves_whole_subtree_to_recycle_bin_and_restores() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Parent".into(),
        })
        .unwrap();
    let parent_uuid = state.root.children[0].uuid.clone();

    session
        .add_group(&GroupInput {
            parent_uuid: Some(parent_uuid.clone()),
            icon: None,
            name: "Child".into(),
        })
        .unwrap();

    session
        .add_entry(&EntryInput {
            group_uuid: parent_uuid.clone(),
            title: "Loopback".into(),
            username: "root".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = session.state().unwrap().unwrap().root.children[0].entries[0]
        .uuid
        .clone();

    session.delete_group(&parent_uuid).unwrap();
    let root = session.state().unwrap().unwrap().root;
    // The whole subtree now lives under the recycle bin.
    let bin = root
        .children
        .iter()
        .find(|g| g.is_recycle_bin)
        .expect("recycle bin should exist");
    assert_eq!(bin.children.len(), 1);
    assert_eq!(bin.children[0].name, "Parent");
    assert_eq!(bin.children[0].children[0].name, "Child");
    assert_eq!(bin.children[0].entries[0].uuid, entry_uuid);
    assert!(!root.children.iter().any(|g| g.uuid == parent_uuid));

    // Restoring brings the group (with its subtree) back to root.
    session.restore_group(&parent_uuid).unwrap();
    let root = session.state().unwrap().unwrap().root;
    let parent = root
        .children
        .iter()
        .find(|g| g.uuid == parent_uuid)
        .unwrap();
    assert_eq!(parent.children[0].name, "Child");
    assert_eq!(parent.entries[0].uuid, entry_uuid);
}

#[test]
fn recycle_bin_deletes_entry_then_restores_and_empties() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Loopback".into(),
            username: "root".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = session.state().unwrap().unwrap().root.entries[0]
        .uuid
        .clone();

    // Deleting an entry moves it to the recycle bin.
    session.delete_entry(&entry_uuid).unwrap();
    let root = session.state().unwrap().unwrap().root;
    assert!(root.entries.is_empty());
    let bin = root.children.iter().find(|g| g.is_recycle_bin).unwrap();
    assert_eq!(bin.entries.len(), 1);
    assert_eq!(bin.entries[0].uuid, entry_uuid);

    // Restoring returns it to its original group.
    session.restore_entry(&entry_uuid).unwrap();
    let root = session.state().unwrap().unwrap().root;
    assert_eq!(root.entries[0].uuid, entry_uuid);

    // Deleting again, then emptying the bin permanently removes it.
    session.delete_entry(&entry_uuid).unwrap();
    session.empty_recycle_bin().unwrap();
    let state = session.state().unwrap().unwrap();
    // The recycle bin now holds nothing, so it is filtered out of the
    // tree like any other empty group.
    assert!(
        !state.root.children.iter().any(|g| g.is_recycle_bin),
        "empty recycle bin should be hidden"
    );
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    assert!(state.root.entries.is_empty());
    assert!(
        !state.root.children.iter().any(|g| g.is_recycle_bin),
        "empty recycle bin should not reappear after reopen"
    );
}

#[test]
fn recycle_bin_is_persisted_across_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Loopback".into(),
            username: "root".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = session.state().unwrap().unwrap().root.entries[0]
        .uuid
        .clone();
    session.delete_entry(&entry_uuid).unwrap();
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let bin = state
        .root
        .children
        .iter()
        .find(|g| g.is_recycle_bin)
        .unwrap();
    assert_eq!(bin.entries.len(), 1);
    // The recycled entry is still restorable after reopen.
    reopened.restore_entry(&entry_uuid).unwrap();
    let state = reopened.state().unwrap().unwrap();
    assert!(state.root.entries.iter().any(|e| e.uuid == entry_uuid));
}

#[test]
fn rejects_invalid_parameters() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let err = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "   ".into(),
        })
        .unwrap_err();
    assert!(err.contains("分组名称"));

    let err = session
        .add_group(&GroupInput {
            parent_uuid: Some("not-a-uuid".into()),
            icon: None,
            name: "X".into(),
        })
        .unwrap_err();
    assert!(err.contains("UUID"));

    let err = session.delete_group(ROOT_GROUP_UUID).unwrap_err();
    assert!(err.contains("根分组"));

    let err = session
        .add_entry(&EntryInput {
            group_uuid: "missing".into(),
            title: "T".into(),
            username: "".into(),
            password: "".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap_err();
    assert!(err.contains("UUID"));

    // Unknown kdf/cipher/compression rejected at create time.
    let path = dir.path().join("bad.kdbx");
    let err = VaultSession::default()
        .create(&path, "pw", "scrypt", "Aes256", "None", None)
        .unwrap_err();
    assert!(err.contains("kdf"));
}

#[test]
fn dto_wire_format_uses_camel_case() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Web".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "GitHub".into(),
            username: "alice".into(),
            password: "s3cret".into(),
            url: "https://github.com".into(),
            notes: "work".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let json = serde_json::to_value(&state).unwrap();
    let obj = json.as_object().unwrap();
    for key in ["path", "fileName", "root", "dirty", "modifiedAt"] {
        assert!(obj.contains_key(key), "missing VaultState key {key}");
    }
    assert!(
        !obj.contains_key("password"),
        "master password leaked in VaultState"
    );
    let root = json["root"].as_object().unwrap();
    for key in ["uuid", "parentUuid", "name", "children", "entries"] {
        assert!(root.contains_key(key), "missing VaultGroup key {key}");
    }
    let group = &json["root"]["children"][0];
    assert_eq!(group["parentUuid"].as_str(), Some(ROOT_GROUP_UUID));
    let entry = &group["entries"][0];
    for key in ["uuid", "groupUuid", "title", "username", "url", "notes"] {
        assert!(entry.get(key).is_some(), "missing VaultEntry key {key}");
    }
    assert!(
        entry.get("password").is_none(),
        "entry password leaked in VaultEntry"
    );
    // The TOTP seed must never leave the backend in a snapshot; only the
    // presence flag is serialized.
    assert!(
        entry.get("totp").is_none(),
        "TOTP seed leaked in VaultEntry"
    );
    assert!(entry["hasTotp"].is_boolean());
    // Optional fields absent on the entry are skipped entirely (not null).
    assert!(entry.get("icon").is_none());
    assert!(entry.get("tags").is_none());
    // Favorite is always present and a boolean.
    assert!(entry["favorite"].is_boolean());
}

#[test]
fn inputs_deserialize_from_camel_case() {
    let entry: EntryInput = serde_json::from_value(serde_json::json!({
        "groupUuid": "g1",
        "title": "T",
        "username": "u",
        "password": "p",
        "url": "https://x",
        "notes": "n",
        "totp": null,
    }))
    .unwrap();
    assert_eq!(entry.group_uuid, "g1");
    assert_eq!(entry.totp, None);

    let group: GroupInput = serde_json::from_value(serde_json::json!({
        "parentUuid": null,
        "name": "Root",
    }))
    .unwrap();
    assert_eq!(group.parent_uuid, None);

    let nested: GroupInput = serde_json::from_value(serde_json::json!({
        "parentUuid": "abc",
        "name": "Web",
    }))
    .unwrap();
    assert_eq!(nested.parent_uuid.as_deref(), Some("abc"));

    let patch: EntryPatch = serde_json::from_value(serde_json::json!({
        "title": "Batch",
        "clearExpires": true,
        "clearIcon": true,
        "clearColor": true,
    }))
    .unwrap();
    assert_eq!(patch.title.as_deref(), Some("Batch"));
    assert_eq!(patch.username, None, "absent fields stay untouched");
    assert!(patch.clear_expires && patch.clear_icon && patch.clear_color);

    let partial: EntryPatch = serde_json::from_value(serde_json::json!({})).unwrap();
    assert!(partial.title.is_none());
    assert!(!partial.clear_expires);
}

#[test]
fn entry_input_icon_tristate_deserializes_absent_null_and_index() {
    let base = |mut value: serde_json::Value| {
        let obj = value.as_object_mut().unwrap();
        obj.insert("groupUuid".into(), "g1".into());
        obj.insert("title".into(), "T".into());
        obj.insert("username".into(), "u".into());
        obj.insert("password".into(), "p".into());
        obj.insert("url".into(), "https://x".into());
        obj.insert("notes".into(), "n".into());
        value
    };
    // Absent icon (content-only edit) keeps the current icon.
    let absent: EntryInput = serde_json::from_value(base(serde_json::json!({}))).unwrap();
    assert_eq!(absent.icon, None);
    // Explicit null resets to the default icon.
    let clear: EntryInput =
        serde_json::from_value(base(serde_json::json!({"icon": null}))).unwrap();
    assert_eq!(clear.icon, Some(None));
    // A number sets the built-in index.
    let set: EntryInput = serde_json::from_value(base(serde_json::json!({"icon": 7}))).unwrap();
    assert_eq!(set.icon, Some(Some(7)));
}

#[test]
fn totp_computes_rfc6238_vector_codes() {
    // RFC 6238 Appendix B: secret = ASCII "12345678901234567890".
    let seed =
        "otpauth://totp/RFC6238:test?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&digits=8&period=30";
    let at_59 = compute_totp_at(seed, 59).unwrap();
    assert_eq!(at_59.code, "94287082");
    assert_eq!(at_59.period, 30);
    assert_eq!(at_59.valid_for, 1);
    let at_2e9 = compute_totp_at(seed, 2_000_000_000).unwrap();
    assert_eq!(at_2e9.code, "69279037");
}

#[test]
fn totp_accepts_raw_base32_seed() {
    // Same secret as above, provided as a raw Base32 key → SHA-1 / 6 digits.
    let at_59 = compute_totp_at("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 59).unwrap();
    assert_eq!(at_59.code, "287082");
    assert_eq!(at_59.period, 30);
    assert_eq!(at_59.valid_for, 1);
}

#[test]
fn totp_uri_without_digits_defaults_to_six() {
    // Google Authenticator exports omit `digits`; keepass 0.13 would
    // default to 8. The RFC 6238 vector secret must still yield the
    // 6-digit code, like KeePass and the raw-seed path above.
    let seed =
            "otpauth://totp/Google:user@example.com?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&issuer=Google";
    let at_59 = compute_totp_at(seed, 59).unwrap();
    assert_eq!(at_59.code, "287082");
    assert_eq!(at_59.valid_for, 1);

    let no_query = compute_totp_at(
        "otpauth://totp/Google:user?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ",
        59,
    )
    .unwrap();
    assert_eq!(no_query.code, "287082");

    // An explicit `digits=8` is respected and unchanged.
    let explicit = compute_totp_at(
        "otpauth://totp/RFC6238:test?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ&digits=8&period=30",
        59,
    )
    .unwrap();
    assert_eq!(explicit.code, "94287082");
}

#[test]
fn totp_accepts_lowercase_secret_in_uri() {
    // keepass decodes secrets with the `base32` crate whose RFC 4648
    // table only accepts A-Z / 2-7; a lowercase secret (typed by hand or
    // scraped from a QR code) must be uppercased before parsing.
    let user_uri =
            "otpauth://totp/Google:m2uyoo@gmail.com?secret=2r23njeqijx7zfia7u2b2ena4lhkkuwt&issuer=Google";
    let code = compute_totp_at(user_uri, 1_700_000_000).expect("lowercase secret must decode");
    assert_eq!(code.code.len(), 6);
    assert_eq!(code.period, 30);

    // The lowercase URI must yield the same code as its uppercased twin.
    let upper_uri =
            "otpauth://totp/Google:m2uyoo@gmail.com?secret=2R23NJEQIJX7ZFIA7U2B2ENA4LHKKUWT&issuer=Google";
    assert_eq!(
        compute_totp_at(upper_uri, 1_700_000_000).unwrap().code,
        code.code,
    );

    // Raw lowercase Base32 keys were already normalized; keep it working.
    let raw = compute_totp_at("2r23njeqijx7zfia7u2b2ena4lhkkuwt", 1_700_000_000)
        .expect("raw lowercase key must decode");
    assert_eq!(raw.code, code.code);
}

#[test]
fn totp_rejects_invalid_seed() {
    let err = compute_totp_at("INVALID!", 59).unwrap_err();
    assert!(err.contains("Base32"), "unexpected error: {err}");
}

#[test]
fn totp_code_requires_totp_field() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Plain".into(),
            username: "".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();
    let err = session.totp_code(&uuid).unwrap_err();
    assert!(err.contains("没有 OTP"), "unexpected error: {err}");
}

#[test]
fn totp_code_session_returns_current_code() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "2FA".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();
    let code = session.totp_code(&uuid).unwrap();
    assert_eq!(code.code.len(), 6);
    assert_eq!(code.period, 30);
    assert_eq!(code.kind, "totp");
    assert!((1..=code.period).contains(&code.valid_for));
}

/// HOTP reads its counter from the `HmacOtp` field and advances it on
/// each request, writing `counter+1` back server-side.
#[test]
fn hotp_code_advances_counter_and_writes_back() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Hotp".into(),
            username: "".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: "HmacOtp".into(),
                value: "JBSWY3DPEHPK3PXP".into(),
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    // Pin the entry clock back so the counter advance must re-stamp it.
    let id = crate::vault::helpers::parse_entry_id(&uuid).unwrap();
    let pinned =
        chrono::NaiveDateTime::parse_from_str("2020-01-01T00:00:00", "%Y-%m-%dT%H:%M:%S").unwrap();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .last_modification = Some(pinned);
    let first = session.totp_code(&uuid).unwrap();
    assert_eq!(first.kind, "hotp");
    assert_eq!(first.period, 0);
    assert_eq!(first.counter, Some(0));
    let second = session.totp_code(&uuid).unwrap();
    assert_eq!(second.counter, Some(1));
    // A third call keeps advancing (no repeat of an earlier code).
    let third = session.totp_code(&uuid).unwrap();
    assert_eq!(third.counter, Some(2));
    // Counter advances stamp last_modification so timestamp-based merge
    // keeps ordering the counter forward instead of tripping the
    // same-timestamp divergence guard.
    let mtime = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .times
        .last_modification
        .unwrap();
    assert!(mtime > pinned);
}

#[test]
fn protected_hotp_counter_advance_keeps_seed_masked_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let input: EntryInput = serde_json::from_value(serde_json::json!({
        "groupUuid": "root", "title": "Protected HOTP", "username": "", "password": "",
        "url": "", "notes": "", "customFields": [{
            "name": "HmacOtp", "value": "JBSWY3DPEHPK3PXP:6:42", "protected": true
        }], "attachments": []
    }))
    .unwrap();
    let state = session.add_entry(&input).unwrap();
    let uuid = &state.root.entries[0].uuid;
    let first = session.totp_code(uuid).unwrap();
    assert_eq!(first.kind, "hotp");
    assert_eq!(first.counter, Some(42));
    let current = session.state().unwrap().unwrap();
    let field = &current.root.entries[0].custom_fields[0];
    assert!(
        field.protected,
        "counter advancement must preserve field protection"
    );
    assert!(
        field.value.is_empty(),
        "a code request must never expose the seed in a snapshot"
    );
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    let current = reopened.state().unwrap().unwrap();
    assert!(current.root.entries[0].custom_fields[0].protected);
    assert!(current.root.entries[0].custom_fields[0].value.is_empty());
    assert_eq!(reopened.totp_code(uuid).unwrap().counter, Some(43));
}

/// A Steam guard entry yields a 5-character code from the Steam alphabet
/// with a live countdown (time-based).
#[test]
fn steam_code_is_five_chars_with_countdown() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Steam".into(),
            username: "".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: "SteamOtp".into(),
                value: "CNBNMZBN".into(),
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();
    let code = session.totp_code(&uuid).unwrap();
    assert_eq!(code.kind, "steam");
    assert_eq!(code.code.len(), 5);
    assert_eq!(code.period, 30);
    assert!((1..=code.period).contains(&code.valid_for));
}

#[test]
fn totp_code_wire_format_uses_camel_case() {
    let code = compute_totp_at("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ", 59).unwrap();
    let json = serde_json::to_value(&code).unwrap();
    let obj = json.as_object().unwrap();
    for key in ["code", "kind", "validFor", "period"] {
        assert!(obj.contains_key(key), "missing TotpCode key {key}");
    }
}

/// TOTP seeds never serialize into `VaultState` snapshots: the renderer
/// learns only `hasTotp` and fetches the seed (or a code) on demand.
#[test]
fn totp_seed_never_serializes_into_snapshot() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let mut input = EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: "2FA".into(),
        username: "u".into(),
        password: "pw".into(),
        url: "".into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    input.totp = Some("JBSWY3DPEHPK3PXP".into());
    let state = session.add_entry(&input).unwrap();
    let entry = &state.root.entries[0];
    assert!(entry.has_totp);
    let json = serde_json::to_value(&state).unwrap();
    let serialized = serde_json::to_string(&json["root"]["entries"][0]).unwrap();
    assert!(
        !serialized.contains("JBSWY3DPEHPK3PXP"),
        "TOTP seed leaked into snapshot JSON: {serialized}"
    );
    assert!(serialized.contains("hasTotp"));
}

#[test]
fn favorite_toggle_updates_time_and_merges_after_reopen() {
    for initially_favorite in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let state = session
            .add_entry(&entry_input(
                ROOT_GROUP_UUID,
                "Synthetic favorite",
                "",
                "",
                "",
            ))
            .unwrap();
        let uuid = state.root.entries[0].uuid.clone();
        let id = super::helpers::parse_entry_id(&uuid).unwrap();
        if initially_favorite {
            session.toggle_favorite_delta(&uuid).unwrap();
        }
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .times
            .last_modification = Some(merge_ts(10));
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let baseline = session.require_db().unwrap().clone();
        session.toggle_favorite_delta(&uuid).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let current = session.require_db().unwrap();
        for (local, remote) in [(&baseline, current), (current, &baseline)] {
            let result = merge_databases(local, remote);
            assert!(result.is_ok(), "one-sided favorite change must merge");
            let merged = result.unwrap();
            assert_eq!(
                merged.entry(id).unwrap().get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE),
                !initially_favorite
            );
            let merged_path = dir.path().join("favorite-merged.kdbx");
            save_database(
                &merged,
                &merged_path,
                DatabaseKey::new().with_password("synthetic-only"),
            )
            .unwrap();
            let mut reopened = VaultSession::default();
            reopened.open(&merged_path, "synthetic-only", None).unwrap();
            assert_eq!(
                reopened
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .get(FIELD_FAVORITE)
                    == Some(FIELD_FAVORITE_TRUE),
                !initially_favorite
            );
        }
        assert!(current.entry(id).unwrap().times.last_modification > Some(merge_ts(10)));
    }
}

#[test]
fn favorite_delta_matches_snapshot_metadata() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic metadata",
            "",
            "",
            "",
        ))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    for expected_favorite in [true, false] {
        let delta = serde_json::to_value(session.toggle_favorite_delta(&uuid).unwrap()).unwrap();
        let snapshot = session.snapshot().unwrap();
        let entry = &snapshot.root.entries[0];
        assert_eq!(delta["favorite"], expected_favorite);
        let expected = serde_json::to_value(entry).unwrap();
        let mismatches: Vec<_> = ["modified", "size"]
            .into_iter()
            .filter(|key| delta.get(*key) != expected.get(*key))
            .collect();
        assert!(
            mismatches.is_empty(),
            "favorite delta metadata mismatch: {mismatches:?}"
        );
        assert_eq!(entry.size, session.get_entry_storage(&uuid).unwrap().total);
    }
}

#[test]
fn toggle_favorite_round_trips_field() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();

    assert!(!session.snapshot().unwrap().root.children[0].entries[0].favorite);
    session.toggle_favorite(&uuid).unwrap();
    assert!(session.snapshot().unwrap().root.children[0].entries[0].favorite);
    // Second toggle removes the marker again.
    session.toggle_favorite(&uuid).unwrap();
    assert!(!session.snapshot().unwrap().root.children[0].entries[0].favorite);
}

#[test]
fn favorite_persists_after_save_and_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();
    session.toggle_favorite(&uuid).unwrap();
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let _ = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let favorite = reopened.snapshot().unwrap().root.children[0].entries[0].favorite;
    assert!(favorite);
}

#[test]
fn custom_fields_and_attachments_round_trip() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    let data = BASE64.encode(b"hello attachment".as_slice());
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![
                CustomField {
                    name: "PIN".into(),
                    value: "1234".into(),
                    protected: false,
                },
                CustomField {
                    name: "Question".into(),
                    value: "Answer".into(),
                    protected: false,
                },
            ],
            attachments: vec![AttachmentInput {
                name: "note.txt".into(),
                data: Some(data),
            }],
        })
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.custom_fields.len(), 2);
    assert_eq!(
        entry
            .custom_fields
            .iter()
            .find(|f| f.name == "PIN")
            .map(|f| f.value.as_str()),
        Some("1234")
    );
    assert_eq!(entry.attachments.len(), 1);
    assert_eq!(entry.attachments[0].name, "note.txt");
    assert_eq!(entry.attachments[0].size, b"hello attachment".len());
    let uuid = entry.uuid.clone();

    // Update: drop one field, keep the attachment untouched (no data), add one.
    let state = session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: group_uuid.clone(),
                title: "E".into(),
                username: "u".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![CustomField {
                    name: "PIN".into(),
                    value: "9999".into(),
                    protected: false,
                }],
                attachments: vec![
                    AttachmentInput {
                        name: "note.txt".into(),
                        data: None,
                    },
                    AttachmentInput {
                        name: "second.bin".into(),
                        data: Some(BASE64.encode([1u8, 2, 3, 4].as_slice())),
                    },
                ],
            },
        )
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.custom_fields.len(), 1);
    assert_eq!(entry.custom_fields[0].name, "PIN");
    assert_eq!(entry.custom_fields[0].value, "9999");
    assert_eq!(entry.attachments.len(), 2);
    let note = entry
        .attachments
        .iter()
        .find(|a| a.name == "note.txt")
        .expect("note.txt attachment present");
    assert_eq!(note.size, b"hello attachment".len());

    // Persist and reopen: everything survives.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.custom_fields.len(), 1);
    assert_eq!(entry.attachments.len(), 2);
}

#[test]
fn add_attachments_appends_without_rewriting_fields() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![AttachmentInput {
                name: "note.txt".into(),
                data: Some(BASE64.encode(b"original".as_slice())),
            }],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // Add two new attachments; the existing one is kept untouched.
    let state = session
        .add_attachments(
            &uuid,
            &[
                AttachmentInput {
                    name: "second.bin".into(),
                    data: Some(BASE64.encode([1u8, 2, 3, 4].as_slice())),
                },
                AttachmentInput {
                    name: "note.txt".into(),
                    data: Some(BASE64.encode(b"replaced".as_slice())),
                },
            ],
        )
        .unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert_eq!(entry.attachments.len(), 2);
    let second = entry
        .attachments
        .iter()
        .find(|a| a.name == "second.bin")
        .expect("second attachment present");
    assert_eq!(second.size, 4);
    let note = entry
        .attachments
        .iter()
        .find(|a| a.name == "note.txt")
        .expect("note.txt attachment present");
    assert_eq!(note.size, b"replaced".len());
    // Fields (including the password) were never touched.
    assert_eq!(entry.title, "E");
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "pw");

    // A bad base64 payload aborts the whole mutation.
    assert!(session
        .add_attachments(
            &uuid,
            &[AttachmentInput {
                name: "bad".into(),
                data: Some("!!!".into())
            }]
        )
        .is_err());
    let state = session.snapshot().unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert_eq!(entry.attachments.len(), 2);
}

#[test]
fn attachment_preview_text_image_and_binary_in_memory() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![
                AttachmentInput {
                    name: "note.txt".into(),
                    data: Some(BASE64.encode(b"hello attachment".as_slice())),
                },
                AttachmentInput {
                    name: "pic.png".into(),
                    data: Some(BASE64.encode([0x89u8, 0x50, 0x4E, 0x47])),
                },
                AttachmentInput {
                    name: "blob.bin".into(),
                    data: Some(BASE64.encode([0u8, 1, 2, 3])),
                },
                AttachmentInput {
                    name: "big.log".into(),
                    data: Some(BASE64.encode(vec![b'x'; 2 * 1024 * 1024 + 4])),
                },
            ],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    let text = session.attachment_preview(&uuid, "note.txt").unwrap();
    assert_eq!(text.kind, "text");
    assert_eq!(text.data, "hello attachment");
    assert!(!text.truncated);
    assert_eq!(text.size, 16);

    let image = session.attachment_preview(&uuid, "pic.png").unwrap();
    assert_eq!(image.kind, "image");
    assert!(image.data.starts_with("data:image/png;base64,"));
    assert!(!image.truncated);

    let binary = session.attachment_preview(&uuid, "blob.bin").unwrap();
    assert_eq!(binary.kind, "binary");
    assert!(binary.data.is_empty());

    let big = session.attachment_preview(&uuid, "big.log").unwrap();
    assert_eq!(big.kind, "text");
    assert!(big.truncated);
    assert_eq!(big.size, 2 * 1024 * 1024 + 4);
}

#[test]
fn oversized_attachment_batch_is_rejected_atomically() {
    // 64 MiB ceiling (mirrors the temp-import limit): one oversized IPC batch
    // must fail before anything is written, never OOM the backend.
    let over = vec![0u8; 64 * 1024 * 1024 + 1];
    let input = vec![AttachmentInput {
        name: "huge.bin".into(),
        data: Some(BASE64.encode(&over)),
    }];
    assert!(super::serialize::decode_attachments(&input).is_err());
}

#[test]
fn oversized_keyfile_is_rejected() {
    let dir = TempDir::new().unwrap();
    let big = dir.path().join("big.key");
    std::fs::write(&big, vec![7u8; 10 * 1024 * 1024 + 1]).unwrap();
    assert!(super::persist::read_keyfile(Some(&big)).is_err());
    let small = dir.path().join("small.key");
    std::fs::write(&small, b"tiny-key-material").unwrap();
    assert!(super::persist::read_keyfile(Some(&small)).is_ok());
}

#[test]
fn oversized_user_regex_never_matches() {
    // Vault-controlled patterns are compile-bounded: normal ones still work,
    // overlong ones fail closed instead of burning CPU per lookup.
    assert!(super::helpers::regex_matches(
        r"example\.com",
        "https://example.com/login"
    ));
    assert!(!super::helpers::regex_matches("([", "https://example.com"));
    let long = format!("a{{{}}}", 300);
    assert!(!super::helpers::regex_matches(&long, "aaa"));
}

#[test]
fn reopening_resets_save_failure_counter() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    session.note_save_failure();
    session.note_save_failure();
    assert!(!session.is_read_only());
    // Opening a different database clears the streak: two old failures plus
    // one new one must not read-only the new vault.
    let other = dir.path().join("other.kdbx");
    session
        .create(&other, "master-password", "Aes", "Aes256", "None", None)
        .unwrap();
    session.note_save_failure();
    assert!(!session.is_read_only());
}

#[test]
fn transient_save_errors_do_not_degrade_to_read_only() {
    use super::{classify_save_error, SaveErrorClass};
    assert_eq!(
        classify_save_error("S3 传输超时，请检查网络与服务地址"),
        SaveErrorClass::Transient
    );
    assert_eq!(
        classify_save_error("request timed out after 120s"),
        SaveErrorClass::Transient
    );
    assert_eq!(
        classify_save_error("REMOTE_CHANGED\nconflict"),
        SaveErrorClass::Conflict
    );
    assert_eq!(
        classify_save_error("无法写入数据库文件: permission denied"),
        SaveErrorClass::Persistent
    );
    // Classification lives here, not re-spelled at each of the 11 counting
    // sites: editing the conflict sentence must not silently misroute
    // conflicts into the degradation counter.
    assert_ne!(
        classify_save_error("REMOTE_CHANGED\nconflict"),
        SaveErrorClass::Persistent
    );
}

#[test]
fn import_attachment_from_temp_replaces_bytes_and_persists() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let store = AttachmentTempStore::default();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![AttachmentInput {
                name: "note.txt".into(),
                data: Some(BASE64.encode(b"original".as_slice())),
            }],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();

    // The external viewer "edited" the registered temp file.
    let (token, _) = store.create("s1", "note.txt", b"edited content").unwrap();
    let data = store.read_for_session(&token, "s1").unwrap();
    let updated = session
        .import_attachment_bytes(&uuid, "note.txt", data)
        .unwrap();
    let entry = updated
        .root
        .entries
        .iter()
        .find(|e| e.uuid == uuid)
        .unwrap();
    assert_eq!(entry.attachments[0].size, b"edited content".len());
    assert_eq!(
        session.attachment_data(&uuid, "note.txt").unwrap(),
        b"edited content"
    );
    let history = session.get_entry_history(&uuid).unwrap();
    assert_eq!(
        history.len(),
        1,
        "external edits must preserve the pre-edit snapshot"
    );
    assert_eq!(history[0].attachments[0].name, "note.txt");

    // Save + reopen keeps the imported bytes.
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert_eq!(entry.attachments[0].size, b"edited content".len());
    let db = reopened.require_db().unwrap();
    let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
    let old = entry.historical(0).unwrap();
    assert!(old.attachment_by_name("note.txt").unwrap().get().as_slice() == b"original");
    reopened.restore_history_fixture(&uuid, 0).unwrap();
    assert!(reopened.attachment_data(&uuid, "note.txt").unwrap() == b"original");

    // Unknown tokens are rejected; arbitrary paths are never accepted.
    assert!(store.read_for_session("nope", "s1").is_err());

    // A valid token cannot be replayed into another open vault session even
    // when that vault happens to contain the same entry UUID.
    let (foreign_token, _) = store.create("s2", "note.txt", b"foreign").unwrap();
    assert_eq!(
        store.read_for_session(&foreign_token, "s1").unwrap_err(),
        "临时附件不属于当前数据库会话"
    );
    assert_eq!(
        session.attachment_data(&uuid, "note.txt").unwrap(),
        b"edited content"
    );
}

#[test]
fn external_attachment_edit_respects_existing_history_and_retention() {
    for (cap, size, expected) in [(10, -1, 2), (1, -1, 1), (0, -1, 0), (10, 1, 0)] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic external", "", "", "");
        input.attachments = vec![AttachmentInput {
            name: "synthetic.txt".into(),
            data: Some(BASE64.encode(b"version-1")),
        }];
        let state = session.add_entry(&input).unwrap();
        let uuid = state.root.entries[0].uuid.clone();
        input.attachments[0].data = Some(BASE64.encode(b"version-2"));
        session.update_entry(&uuid, &input).unwrap();
        let db = session.require_db_mut().unwrap();
        db.meta.history_max_items = Some(cap);
        db.meta.history_max_size = Some(size);
        let old_time = keepass::db::Times::now() - chrono::Duration::days(1);
        db.entry_mut(parse_entry_id(&uuid).unwrap())
            .unwrap()
            .times
            .last_modification = Some(old_time);
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let store = AttachmentTempStore::default();
        let (token, _) = store
            .create("external", "synthetic.txt", b"version-3")
            .unwrap();
        let bytes = store.read_for_session(&token, "external").unwrap();
        session
            .import_attachment_bytes(&uuid, "synthetic.txt", bytes)
            .unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let history = session.get_entry_history(&uuid).unwrap();
        assert_eq!(history.len(), expected, "external edit ignored retention");
        assert!(session.attachment_data(&uuid, "synthetic.txt").unwrap() == b"version-3");
        let db = session.require_db().unwrap();
        let entry = db.entry(parse_entry_id(&uuid).unwrap()).unwrap();
        assert!(entry.times.last_modification.unwrap() > old_time);
        if expected > 0 {
            let old = entry.historical(0).unwrap();
            assert!(
                old.attachment_by_name("synthetic.txt")
                    .unwrap()
                    .get()
                    .as_slice()
                    == b"version-2"
            );
            assert_eq!(old.times.last_modification, Some(old_time));
        }
        if expected == 0 {
            assert_eq!(db.num_attachments(), 1);
        }
    }
}

/// Twofish remains readable for compatibility, but the settings write DTO
/// only accepts ciphers SecPivot intentionally offers for a rewrite.
#[test]
fn database_settings_patch_rejects_twofish_write_cipher() {
    let error = serde_json::from_value::<DatabaseSettingsPatch>(serde_json::json!({
        "cipher": "Twofish"
    }))
    .unwrap_err();
    assert!(error.to_string().contains("unknown variant `Twofish`"));

    let patch = serde_json::from_value::<DatabaseSettingsPatch>(serde_json::json!({
        "cipher": "ChaCha20"
    }))
    .unwrap();
    assert_eq!(patch.cipher, Some(WritableDatabaseCipher::ChaCha20));
}

/// Invalid storage settings must not leave the live database with meta
/// changes from the same rejected patch.
#[test]
fn rejected_database_storage_patch_is_atomic() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let before = session.snapshot_without_icons().unwrap();

    let error = session
        .update_database_settings(&DatabaseSettingsPatch {
            kdf: Some("Unsupported".into()),
            history_max_items: Some(Some(7)),
            recycle_bin_enabled: Some(Some(false)),
            ..Default::default()
        })
        .unwrap_err();
    assert!(error.contains("kdf 取值"));

    let settings = session.database_settings().unwrap().unwrap();
    assert_eq!(settings.history_max_items, None);
    assert!(settings.recycle_bin_enabled);
    let after = session.snapshot_without_icons().unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.dirty, before.dirty);
}

/// An empty partial patch keeps the session unchanged instead of creating a
/// phantom unsaved edit.
#[test]
fn empty_database_settings_patch_is_a_noop() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    let before = session.snapshot_without_icons().unwrap();
    let after = session
        .update_database_settings(&DatabaseSettingsPatch::default())
        .unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.dirty, before.dirty);
}

#[test]
fn database_settings_patch_distinguishes_absent_null_and_values_on_wire() {
    let absent: DatabaseSettingsPatch = serde_json::from_str("{}").unwrap();
    assert!(absent.is_empty());
    let cleared: DatabaseSettingsPatch = serde_json::from_value(serde_json::json!({
        "historyMaxItems": null,
        "historyMaxSize": null,
        "recycleBinEnabled": null,
        "entryTemplatesGroup": null,
    }))
    .unwrap();
    assert_eq!(
        (
            cleared.history_max_items,
            cleared.history_max_size,
            cleared.recycle_bin_enabled,
            cleared.entry_templates_group
        ),
        (Some(None), Some(None), Some(None), Some(None)),
        "present JSON null must remain an explicit reset, not become an absent field"
    );
    let values: DatabaseSettingsPatch = serde_json::from_value(serde_json::json!({
        "historyMaxItems": 0,
        "historyMaxSize": -1,
        "recycleBinEnabled": false,
        "entryTemplatesGroup": "11111111-1111-1111-1111-111111111111",
    }))
    .unwrap();
    assert_eq!(values.history_max_items, Some(Some(0)));
    assert_eq!(values.history_max_size, Some(Some(-1)));
    assert_eq!(values.recycle_bin_enabled, Some(Some(false)));
    assert_eq!(
        values
            .entry_templates_group
            .as_ref()
            .and_then(|s| s.as_deref()),
        Some("11111111-1111-1111-1111-111111111111")
    );
}

#[test]
fn database_settings_null_wire_reset_survives_save_and_reopen() {
    for reencrypt in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let group = session
            .add_group(&GroupInput {
                parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
                icon: None,
                name: "Synthetic templates".into(),
            })
            .unwrap()
            .root
            .children[0]
            .uuid
            .clone();
        let configured: DatabaseSettingsPatch = serde_json::from_value(serde_json::json!({
            "historyMaxItems": 3,
            "historyMaxSize": 4096,
            "recycleBinEnabled": false,
            "entryTemplatesGroup": group,
        }))
        .unwrap();
        session.update_database_settings(&configured).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let mut frame = serde_json::json!({
            "historyMaxItems": null,
            "historyMaxSize": null,
            "recycleBinEnabled": null,
            "entryTemplatesGroup": null,
        });
        if reencrypt {
            frame["compression"] = serde_json::json!("Gzip");
        }
        let reset: DatabaseSettingsPatch = serde_json::from_value(frame).unwrap();
        let updated = session.update_database_settings(&reset).unwrap();
        assert_eq!(updated.dirty, !reencrypt);
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let settings = session.database_settings().unwrap().unwrap();
        assert_eq!(settings.history_max_items, None);
        assert_eq!(settings.history_max_size, None);
        assert!(settings.recycle_bin_enabled);
        assert_eq!(settings.entry_templates_group, None);
        assert_eq!(settings.kdf, "Aes");
        assert_eq!(settings.cipher, "Aes256");
        assert_eq!(
            settings.compression,
            if reencrypt { "Gzip" } else { "None" }
        );
    }
}

#[test]
fn database_settings_patch_rejects_invalid_nullable_wire_types() {
    for frame in [
        serde_json::json!({"historyMaxItems": "3"}),
        serde_json::json!({"historyMaxItems": 1.5}),
        serde_json::json!({"historyMaxItems": true}),
        serde_json::json!({"historyMaxItems": []}),
        serde_json::json!({"historyMaxSize": "4096"}),
        serde_json::json!({"historyMaxSize": 2.5}),
        serde_json::json!({"historyMaxSize": {}}),
        serde_json::json!({"recycleBinEnabled": 0}),
        serde_json::json!({"recycleBinEnabled": "false"}),
        serde_json::json!({"entryTemplatesGroup": 3}),
        serde_json::json!({"entryTemplatesGroup": []}),
        serde_json::json!({"entryTemplatesGroup": false}),
    ] {
        assert!(serde_json::from_value::<DatabaseSettingsPatch>(frame).is_err());
    }
}

#[test]
fn emergency_sheet_includes_passwords_only_when_requested() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "GitHub".into(),
            username: "octocat".into(),
            password: "s3cret".into(),
            url: "https://github.com".into(),
            notes: "note <tag>".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let without = session.emergency_sheet_content(false).unwrap();
    assert!(without.starts_with("<!doctype html>"));
    assert!(without.contains("GitHub"));
    assert!(without.contains("octocat"));
    assert!(!without.contains("s3cret"));
    assert!(!without.contains("本文件包含明文密码"));
    // Notes are HTML-escaped so a `<tag>` can never inject markup.
    assert!(without.contains("note &lt;tag&gt;"));

    let with_passwords = session.emergency_sheet_content(true).unwrap();
    assert!(with_passwords.contains("s3cret"));
    assert!(with_passwords.contains("本文件包含明文密码"));
    assert!(with_passwords.contains("<td class=\"mono\">s3cret</td>"));

    // The file-write path persists the sheet.
    let out = dir.path().join("emergency.html");
    session
        .export_emergency_sheet(&out.to_string_lossy(), true)
        .unwrap();
    let written = std::fs::read_to_string(&out).unwrap();
    assert!(written.contains("s3cret"));
}

#[test]
fn similar_passwords_clusters_edits_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let mk = |title: &str, password: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: password.into(),
        url: String::new(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session
        .add_entries(&[
            mk("A", "Password1!"),
            mk("B", "Password2!"),
            mk("C", "TotallyDifferent9"),
            mk("D", "Password1!"),
        ])
        .unwrap();
    let uuid_of = |title: &str| {
        state
            .root
            .entries
            .iter()
            .find(|e| e.title == title)
            .unwrap()
            .uuid
            .clone()
    };
    let a = uuid_of("A");

    // A~B (one edit), D~B and D==A: transitive clustering joins A/B/D; C
    // stays separate. Passwords never appear in the DTO.
    let groups = session.similar_passwords().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].entries.len(), 3);
    let serialized = format!("{groups:?}");
    assert!(!serialized.contains("Password1!"));
    assert!(!serialized.contains("TotallyDifferent9"));

    // Deleting A moves it to the recycle bin, which is excluded.
    session.delete_entry(&a).unwrap();
    let groups = session.similar_passwords().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].entries.len(), 2);
    assert!(groups[0].entries.iter().all(|e| e.title != "A"));
}

#[test]
fn clear_all_history_wipes_every_snapshot_and_persists() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mk = |password: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: "E".into(),
        username: "u".into(),
        password: password.into(),
        url: String::new(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session.add_entry(&mk("pw1")).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.update_entry(&uuid, &mk("pw2")).unwrap();
    session.update_entry(&uuid, &mk("pw3")).unwrap();
    assert!(!session.get_entry_history(&uuid).unwrap().is_empty());

    let result = session.clear_all_history().unwrap();
    assert!(result.cleared >= 1);
    assert!(session.get_entry_history(&uuid).unwrap().is_empty());

    session.save().unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    assert!(reopened.get_entry_history(&uuid).unwrap().is_empty());
}

#[test]
fn expired_entries_lists_past_expiry_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let mk = |title: &str, expires: Option<&str>| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: "pw".into(),
        url: String::new(),
        notes: String::new(),
        totp: None,
        expires: expires.map(str::to_owned),
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session
        .add_entries(&[
            mk("Old", Some("2020-01-01T00:00:00.000Z")),
            mk("Future", Some("2099-01-01T00:00:00.000Z")),
            mk("NoExpiry", None),
        ])
        .unwrap();
    let old_uuid = state
        .root
        .entries
        .iter()
        .find(|e| e.title == "Old")
        .unwrap()
        .uuid
        .clone();

    let list = session.expired_entries().unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Old");
    assert!(list[0].expires.starts_with("2020-"));

    // Deleting moves the entry to the recycle bin, which is excluded.
    session.delete_entry(&old_uuid).unwrap();
    assert!(session.expired_entries().unwrap().is_empty());
}

#[test]
fn probe_vault_classifies_headers_and_open_rejects_non_kdbx() {
    let dir = TempDir::new().unwrap();
    let garbage = dir.path().join("garbage.kdbx");
    std::fs::write(&garbage, b"this is not a vault").unwrap();

    let probe = super::helpers::probe_vault(&garbage).unwrap();
    assert_eq!(probe.kind, "unknown");
    assert!(probe.note.contains("不是 KeePass"));

    // Opening a non-KDBX file fails fast with the actionable message.
    let err = super::prepare_local_open(&garbage, "pw", None).unwrap_err();
    assert!(
        err.contains("不是 KeePass 数据库"),
        "unexpected error: {err}"
    );

    // A real vault probes as kdbx and still opens normally.
    let (session, path) = create_session(&dir);
    let probe = super::helpers::probe_vault(&path).unwrap();
    assert_eq!(probe.kind, "kdbx");
    assert!(std::fs::metadata(&path).unwrap().len() > 0);
    assert!(session.is_open());
}

#[test]
fn classify_open_error_suggests_xml_recovery_for_parse_failures() {
    let key_err = super::helpers::classify_open_error("invalid HMAC");
    assert!(key_err.contains("密码或密钥文件错误"));
    assert!(!key_err.contains("导入 XML"));

    let parse_err = super::helpers::classify_open_error("unsupported file version");
    assert!(parse_err.contains("无法打开数据库"));
    assert!(parse_err.contains("导入 XML"));
}

#[test]
fn repeated_save_failures_degrade_to_read_only_and_save_as_recovers() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    assert!(!session.is_read_only());

    // Make the save target unwritable by removing its parent directory.
    std::fs::remove_dir_all(dir.path()).unwrap();
    for _ in 0..3 {
        assert!(session.save().is_err());
    }

    assert!(session.is_read_only());
    assert!(session.state().unwrap().unwrap().read_only);
    // Save and master-key changes are refused while read-only.
    assert!(session.save().unwrap_err().contains("只读模式"));
    assert!(session
        .change_master_key("new-master", None)
        .unwrap_err()
        .contains("只读模式"));

    // Save-as stays available as the recovery path and resets the counter.
    std::fs::create_dir_all(dir.path()).unwrap();
    let recovered = dir.path().join("recovered.kdbx");
    session.save_as(&recovered).unwrap();
    assert!(!session.is_read_only());
    assert!(!session.state().unwrap().unwrap().read_only);
    assert!(session.save().is_ok());
}

#[test]
fn protected_custom_fields_never_leak_in_snapshot() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    // Add an entry with a protected PIN plus an unprotected public field.
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![
                CustomField {
                    name: "PIN".into(),
                    value: "s3cret-pin".into(),
                    protected: true,
                },
                CustomField {
                    name: "Tag".into(),
                    value: "public".into(),
                    protected: false,
                },
            ],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();

    // The snapshot must carry the flag but never the protected value.
    let pin = state.root.children[0].entries[0]
        .custom_fields
        .iter()
        .find(|f| f.name == "PIN")
        .expect("PIN present");
    assert!(pin.protected);
    assert!(
        pin.value.is_empty(),
        "protected value must not reach the snapshot"
    );
    let public = state.root.children[0].entries[0]
        .custom_fields
        .iter()
        .find(|f| f.name == "Tag")
        .expect("Tag present");
    assert!(!public.protected);
    assert_eq!(public.value, "public");

    // On-demand access resolves the real value.
    assert_eq!(
        session
            .get_custom_field_value(&uuid, "PIN")
            .unwrap()
            .as_deref(),
        Some("s3cret-pin")
    );
    assert_eq!(
        session
            .get_custom_field_value(&uuid, "Tag")
            .unwrap()
            .as_deref(),
        Some("public")
    );
    assert_eq!(
        session.get_custom_field_value(&uuid, "Missing").unwrap(),
        None,
        "unknown field resolves to None"
    );
    assert_eq!(
        session.get_custom_field_value(&uuid, "Title").unwrap(),
        None,
        "reserved columns are not custom fields"
    );

    // Persist and reopen: the protected flag survives and the value stays
    // out of the snapshot while remaining readable on demand.
    session.save().unwrap();
    drop(session);
    let mut reopened = VaultSession::default();
    let state = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    let pin = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "PIN")
        .unwrap();
    assert!(pin.protected);
    assert!(pin.value.is_empty());
    assert_eq!(
        reopened
            .get_custom_field_value(&entry.uuid, "PIN")
            .unwrap()
            .as_deref(),
        Some("s3cret-pin")
    );
}

#[test]
fn protected_custom_fields_round_trip_and_history() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: "Secret".into(),
                value: "hunter2".into(),
                protected: true,
            }],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();

    // Editing a protected field keeps its value readable on demand and writes
    // it back as protected; unprotected custom fields stay unprotected.
    let state = session
        .update_entry(
            &uuid,
            &EntryInput {
                group_uuid: group_uuid.clone(),
                title: "E".into(),
                username: "u".into(),
                password: "pw".into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![
                    CustomField {
                        name: "Secret".into(),
                        value: "hunter2".into(),
                        protected: true,
                    },
                    CustomField {
                        name: "Public".into(),
                        value: "hello".into(),
                        protected: false,
                    },
                ],
                attachments: vec![],
            },
        )
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.custom_fields.len(), 2);
    assert_eq!(
        session
            .get_custom_field_value(&uuid, "Secret")
            .unwrap()
            .as_deref(),
        Some("hunter2")
    );
    let secret = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "Secret")
        .unwrap();
    assert!(secret.protected && secret.value.is_empty());

    // History snapshots keep the value server-side only: the DTO blanks
    // protected values (same invariant as the snapshot) while a restore —
    // which happens server-side by index — brings the field back intact.
    let history = session.get_entry_history(&uuid).unwrap();
    assert!(!history.is_empty());
    let old_secret = history
        .last()
        .expect("a prior snapshot exists")
        .custom_fields
        .iter()
        .find(|f| f.name == "Secret")
        .expect("history keeps the custom field");
    assert!(old_secret.protected);
    assert_eq!(old_secret.value, "");
    session
        .restore_history_fixture(&uuid, history.len() - 1)
        .unwrap();
    let restored = session.snapshot().unwrap();
    let entry = &restored
        .root
        .children
        .iter()
        .find(|g| g.uuid == group_uuid)
        .unwrap()
        .entries[0];
    let secret = entry
        .custom_fields
        .iter()
        .find(|f| f.name == "Secret")
        .unwrap();
    assert!(secret.protected);
    assert_eq!(
        session
            .get_custom_field_value(&entry.uuid, "Secret")
            .unwrap()
            .as_deref(),
        Some("hunter2")
    );
}

#[test]
fn custom_fields_exclude_reserved_names() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "n".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![
                CustomField {
                    name: FIELD_OTP.to_owned(),
                    value: "should-not-appear".into(),
                    protected: false,
                },
                CustomField {
                    name: FIELD_TITLE.to_owned(),
                    value: "should-not-appear".into(),
                    protected: false,
                },
                CustomField {
                    name: "   ".into(),
                    value: "ignored".into(),
                    protected: false,
                },
                CustomField {
                    name: "Nickname".into(),
                    value: "alice".into(),
                    protected: false,
                },
            ],
            attachments: vec![],
        })
        .unwrap();
    let entry = &state.root.children[0].entries[0];
    assert_eq!(entry.custom_fields.len(), 1);
    assert_eq!(entry.custom_fields[0].name, "Nickname");
}

#[test]
fn save_attachment_writes_file() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let payload = b"\x00\x01binary data\xff".to_vec();
    let state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![AttachmentInput {
                name: "blob.bin".into(),
                data: Some(BASE64.encode(payload.clone())),
            }],
        })
        .unwrap();
    let uuid = state.root.children[0].entries[0].uuid.clone();
    let dest = dir.path().join("out.bin");
    session
        .save_attachment(&uuid, "blob.bin", dest.to_str().unwrap())
        .unwrap();
    assert_eq!(std::fs::read(&dest).unwrap(), payload);
}

#[test]
fn keyfile_round_trip_requires_the_keyfile() {
    let dir = TempDir::new().unwrap();
    let keyfile = write_keyfile(&dir);
    let path = dir.path().join("secured.kdbx");
    let mut session = VaultSession::default();
    session
        .create(
            &path,
            "master-password",
            "Aes",
            "Aes256",
            "None",
            Some(&keyfile),
        )
        .unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let err = reopened.open(&path, "master-password", None).unwrap_err();
    assert!(err.contains("密码"), "unexpected error: {err}");

    let mut reopened = VaultSession::default();
    let state = reopened
        .open(&path, "master-password", Some(&keyfile))
        .unwrap();
    assert!(reopened.is_open());
    assert_eq!(state.root.name, "Root");

    let mut session = reopened;
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: state.root.children[0].uuid.clone(),
            title: "Inbox".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    session.save().unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened
        .open(&path, "master-password", Some(&keyfile))
        .unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Mail");
}

#[test]
fn keyfile_only_database_opens_without_password() {
    let dir = TempDir::new().unwrap();
    let keyfile = write_keyfile(&dir);
    let path = dir.path().join("keyonly.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "", "Aes", "Aes256", "None", Some(&keyfile))
        .unwrap();
    drop(session);

    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "", Some(&keyfile)).unwrap();
    assert!(reopened.is_open());
    assert_eq!(state.root.name, "Root");
    let err = reopened.open(&path, "anything", None).unwrap_err();
    assert!(err.contains("密码"), "unexpected error: {err}");
}

#[test]
fn missing_keyfile_path_is_rejected() {
    let dir = TempDir::new().unwrap();
    let missing = dir.path().join("nope.key");
    let path = dir.path().join("x.kdbx");
    let mut source = VaultSession::default();
    source
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();
    source.close();
    let err = VaultSession::default()
        .open(&path, "pw", Some(&missing))
        .unwrap_err();
    assert!(err.contains("密钥文件"), "unexpected error: {err}");
}

fn add_entry_with_password(
    session: &mut VaultSession,
    group_uuid: &str,
    title: &str,
    password: &str,
) -> String {
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.to_owned(),
            title: title.into(),
            username: "u".into(),
            password: password.into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    state.root.children[0].entries.last().unwrap().uuid.clone()
}

#[test]
fn get_entry_password_returns_field_on_demand() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let uuid = add_entry_with_password(&mut session, &group_uuid, "E", "hunter2");
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "hunter2");
    let err = session.get_entry_password("not-a-uuid").unwrap_err();
    assert!(err.contains("UUID"));
}

#[test]
fn security_report_flags_empty_weak_and_duplicate_passwords() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    let empty_uuid = add_entry_with_password(&mut session, &group_uuid, "Empty", "");
    let weak_uuid = add_entry_with_password(&mut session, &group_uuid, "Weak", "abc");
    let strong_pw = "StrongPass#1!";
    let dup_a = add_entry_with_password(&mut session, &group_uuid, "DupA", strong_pw);
    let dup_b = add_entry_with_password(&mut session, &group_uuid, "DupB", strong_pw);

    let report = session.security_report().unwrap();
    assert_eq!(report.total, 4);
    assert_eq!(report.empty, vec![empty_uuid]);
    assert_eq!(
        report.weak,
        vec![WeakEntry {
            uuid: weak_uuid,
            bits: 14
        }]
    );
    assert_eq!(report.duplicates.len(), 1);
    assert_eq!(report.duplicates[0].count, 2);
    assert!(report.duplicates[0].uuids.contains(&dup_a));
    assert!(report.duplicates[0].uuids.contains(&dup_b));
}

#[test]
fn security_report_skips_entries_with_quality_check_disabled() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    // Same strong password shared by a checked and an unchecked entry so the
    // duplicate finding (reuse is independent of quality checking) still fires.
    let strong_pw = "StrongPass#1!";
    let weak_uuid = add_entry_with_password(&mut session, &group_uuid, "Weak", "abc");
    let empty_uuid = add_entry_with_password(&mut session, &group_uuid, "Empty", "");
    let dup_a = add_entry_with_password(&mut session, &group_uuid, "DupA", strong_pw);
    let dup_b = add_entry_with_password(&mut session, &group_uuid, "DupB", strong_pw);

    // Disable quality checking on the weak, empty, and one duplicate entry.
    for uuid in [&weak_uuid, &empty_uuid, &dup_b] {
        let db = session.require_db_mut().unwrap();
        let mut entry = db
            .entry_mut(parse_entry_id(uuid).unwrap())
            .expect("entry must exist");
        entry.quality_check = false;
    }

    let report = session.security_report().unwrap();
    // total still counts every entry, quality-checked or not.
    assert_eq!(report.total, 4);
    // The unchecked weak + empty entries vanish from their findings...
    assert!(!report.weak.iter().any(|w| w.uuid == weak_uuid));
    assert!(!report.empty.contains(&empty_uuid));
    // ...but duplicates still include the unchecked entry (reuse check stays).
    assert_eq!(report.duplicates.len(), 1);
    assert_eq!(report.duplicates[0].count, 2);
    assert!(report.duplicates[0].uuids.contains(&dup_a));
    assert!(report.duplicates[0].uuids.contains(&dup_b));

    // A write op bumps the revision so the snapshot below is rebuilt.
    session
        .update_entry(
            &dup_a,
            &EntryInput {
                group_uuid: group_uuid.clone(),
                title: "DupA".into(),
                username: "u".into(),
                password: strong_pw.into(),
                url: "".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();

    // The snapshot exposes the per-entry quality-check flag.
    let state = session.snapshot().unwrap();
    let by_uuid: HashMap<_, _> = state.root.children[0]
        .entries
        .iter()
        .map(|e| (e.uuid.clone(), e))
        .collect();
    assert!(!by_uuid[&weak_uuid].quality_check);
    assert!(!by_uuid[&empty_uuid].quality_check);
    assert!(!by_uuid[&dup_b].quality_check);
    assert!(by_uuid[&dup_a].quality_check);
}

#[test]
fn custom_data_round_trips_through_edit_and_save() {
    use keepass::db::{CustomDataItem, CustomDataValue};
    use std::collections::HashMap as StdHashMap;

    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "G".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = state.root.children[0].entries[0].uuid.clone();
    let group_id = super::helpers::parse_group_id(&group_uuid).unwrap();
    let entry_id = parse_entry_id(&entry_uuid).unwrap();

    // Seed plugin-style CustomData on the entry, its group, and the database
    // meta — as another KeePass client (e.g. KeePassRPC) would.
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(entry_id).expect("entry must exist");
        let mut map = StdHashMap::new();
        map.insert(
            "plugin.binary".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![1, 2, 3])),
                last_modification_time: None,
            },
        );
        entry.custom_data = map;
        let mut group = db.group_mut(group_id).expect("group must exist");
        let mut map = StdHashMap::new();
        map.insert(
            "grp.key".into(),
            CustomDataItem {
                value: Some(CustomDataValue::String("v".into())),
                last_modification_time: None,
            },
        );
        group.custom_data = map;
        let mut map = StdHashMap::new();
        map.insert(
            "meta.key".into(),
            CustomDataItem {
                value: Some(CustomDataValue::String("m".into())),
                last_modification_time: None,
            },
        );
        db.meta.custom_data = map;
    }

    // A normal SecPivot edit (bumps the session revision and rebuilds the
    // snapshot) must not clobber the CustomData at any level.
    session
        .update_entry(
            &entry_uuid,
            &EntryInput {
                group_uuid: group_uuid.clone(),
                title: "E2".into(),
                username: "u2".into(),
                password: "pw2".into(),
                url: "https://x.example".into(),
                notes: "n".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();

    // The snapshot exposes all three levels, read-only.
    let state = session.snapshot().unwrap();
    assert_eq!(state.meta_custom_data.len(), 1);
    assert_eq!(state.meta_custom_data[0].key, "meta.key");
    assert_eq!(state.meta_custom_data[0].value.as_deref(), Some("m"));
    let group = &state.root.children[0];
    assert_eq!(group.custom_data.len(), 1);
    assert_eq!(group.custom_data[0].key, "grp.key");
    let entry = &group.entries[0];
    assert_eq!(entry.custom_data.len(), 1);
    assert_eq!(entry.custom_data[0].key, "plugin.binary");
    assert_eq!(
        entry.custom_data[0].binary.as_deref(),
        Some(BASE64.encode([1u8, 2, 3]).as_str())
    );

    session.save().unwrap();
    drop(session);

    // Save + reopen: CustomData survives at every level.
    let mut reopened = VaultSession::default();
    let _ = reopened
        .open(&dir.path().join("test.kdbx"), "master-password", None)
        .unwrap();
    let state = reopened.snapshot().unwrap();
    assert_eq!(state.meta_custom_data.len(), 1);
    assert_eq!(state.meta_custom_data[0].value.as_deref(), Some("m"));
    let group = &state.root.children[0];
    assert_eq!(group.custom_data.len(), 1);
    assert_eq!(group.custom_data[0].value.as_deref(), Some("v"));
    let entry = &group.entries[0];
    assert_eq!(entry.title, "E2");
    assert_eq!(entry.custom_data.len(), 1);
    assert_eq!(
        entry.custom_data[0].binary.as_deref(),
        Some(BASE64.encode([1u8, 2, 3]).as_str())
    );
}

#[test]
fn foreign_attributes_survive_edits_and_flags_round_trip() {
    use keepass::db::{CustomDataItem, CustomDataValue};
    use std::collections::HashMap as StdHashMap;

    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "G".into(),
            icon: None,
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_uuid.clone(),
            title: "E".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "https://stored.example".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let entry_uuid = state.root.children[0].entries[0].uuid.clone();
    let group_id = super::helpers::parse_group_id(&group_uuid).unwrap();
    let entry_id = parse_entry_id(&entry_uuid).unwrap();

    // Seed attributes as another KeePass client would: entry CustomData,
    // OverrideURL, disabled quality check, foreground+background colors,
    // plus group CustomData/notes/tags.
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(entry_id).expect("entry must exist");
        let mut map = StdHashMap::new();
        map.insert(
            "plugin.binary".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![4, 5, 6])),
                last_modification_time: None,
            },
        );
        entry.custom_data = map;
        entry.override_url = Some("https://real.example".into());
        entry.quality_check = false;
        entry.background_color = Some("#00FF00".parse().unwrap());
        entry.foreground_color = Some("#AABBCC".parse().unwrap());
        let mut group = db.group_mut(group_id).expect("group must exist");
        let mut map = StdHashMap::new();
        map.insert(
            "grp.key".into(),
            CustomDataItem {
                value: Some(CustomDataValue::String("v".into())),
                last_modification_time: None,
            },
        );
        group.custom_data = map;
        group.notes = Some("foreign note".into());
        group.tags = vec!["legacy".into()];
    }

    // SecPivot edits the entry fields and then manages the flags/colors.
    session
        .update_entry(
            &entry_uuid,
            &EntryInput {
                group_uuid: group_uuid.clone(),
                title: "E2".into(),
                username: "u2".into(),
                password: "pw2".into(),
                url: "https://stored.example".into(),
                notes: "edited".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: Some("#00FF00".into()),
                tags: Some("work".into()),
                custom_fields: vec![],
                attachments: vec![],
            },
        )
        .unwrap();
    session
        .update_entry_flags(
            &entry_uuid,
            Some("https://real.example".into()),
            Some(true),
            Some("#112233".into()),
        )
        .unwrap();
    session
        .update_group_meta(
            &group_uuid,
            Some("managed note".into()),
            Some("dev".into()),
            Some(false),
        )
        .unwrap();

    session.save().unwrap();
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();

    // Entry: field edits applied, flags/colors persisted, CustomData intact.
    let entry = state.root.children[0].entries[0].clone();
    assert_eq!(entry.title, "E2");
    assert_eq!(entry.notes, "edited");
    assert_eq!(entry.tags.as_deref(), Some("work"));
    assert_eq!(entry.color.as_deref(), Some("#00FF00"));
    assert_eq!(entry.override_url.as_deref(), Some("https://real.example"));
    assert_eq!(entry.foreground_color.as_deref(), Some("#112233"));
    assert!(entry.quality_check);
    let binary = entry
        .custom_data
        .iter()
        .find(|item| item.key == "plugin.binary")
        .unwrap();
    assert_eq!(binary.binary.as_deref(), Some("BAUG"));

    // Group: managed meta persisted and group CustomData survived.
    let group = &state.root.children[0];
    assert_eq!(group.notes.as_deref(), Some("managed note"));
    assert_eq!(group.tags.as_deref(), Some("dev"));
    assert!(!group.enable_searching);
    assert!(group
        .custom_data
        .iter()
        .any(|item| item.key == "grp.key" && item.value.as_deref() == Some("v")));
}

#[test]
fn export_csv_keeps_guarded_cells_inside_rfc_quotes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let values = [
        "=SUM(1,2)",
        "+\"quoted\"",
        "-first\r\nsecond",
        "@one,two",
        "\tone,two",
        "\rone\r\ntwo",
        "plain,\"quoted\"\r\nnext",
        "'literal,apostrophe",
    ];
    for title in values {
        session
            .add_entry(&EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: title.into(),
                username: "user".into(),
                password: "".into(),
                url: "https://synthetic.example".into(),
                notes: "tail".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![],
                attachments: vec![],
            })
            .unwrap();
    }
    let dest = dir.path().join("export.csv");
    session.export_csv(dest.to_str().unwrap()).unwrap();
    let text = std::fs::read_to_string(&dest).unwrap();
    let expected = concat!(
        "\u{FEFF}Group,Title,Username,Password,URL,Notes,TOTP,Favorite\r\n",
        ",\"'=SUM(1,2)\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'+\"\"quoted\"\"\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'-first\r\nsecond\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'@one,two\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'\tone,two\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'\rone\r\ntwo\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"plain,\"\"quoted\"\"\r\nnext\",user,,https://synthetic.example,tail,,false\r\n",
        ",\"'literal,apostrophe\",user,,https://synthetic.example,tail,,false\r\n",
    );
    assert!(
        text == expected,
        "exported cells must preserve guards, quotes and column boundaries"
    );
}

#[test]
fn export_csv_writes_escaped_rows_and_bom() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Web".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Git,Hub".into(),
            username: "alice".into(),
            password: "s3cret".into(),
            url: "https://x".into(),
            notes: "line1\nline2".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    let dest = dir.path().join("export.csv");
    session.export_csv(dest.to_str().unwrap()).unwrap();
    let text = std::fs::read_to_string(&dest).unwrap();

    assert!(text.starts_with('\u{FEFF}'));
    assert!(text.contains("Group,Title,Username,Password,URL,Notes,TOTP,Favorite\r\n"));
    assert!(text.contains("\"Git,Hub\""));
    assert!(text.contains("\"line1\nline2\""));
    assert!(text.contains("Web,\"Git,Hub\",alice,s3cret,https://x"));
    assert!(text.contains("JBSWY3DPEHPK3PXP"));
}

#[test]
fn export_xml_writes_kepass_structure_and_escapes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Web <prod>".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    let entry_state = session
        .add_entry(&EntryInput {
            group_uuid,
            title: "Git&Hub".into(),
            username: "alice".into(),
            password: "s3cret".into(),
            url: "https://x".into(),
            notes: "line1\nline2".into(),
            totp: Some("JBSWY3DPEHPK3PXP".into()),
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: "PIN".into(),
                value: "9999".into(),
                protected: true,
            }],
            attachments: vec![],
        })
        .unwrap();

    let dest = dir.path().join("export.xml");
    session.export_xml(dest.to_str().unwrap()).unwrap();
    let text = std::fs::read_to_string(&dest).unwrap();

    assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\""));
    assert!(text.contains("<KeePassFile><Meta><Generator>SecPivot</Generator>"));
    assert!(text.contains("</Meta><Root>"));
    // Group names are escaped; nested group carries its own element.
    assert!(text.contains("<Name>Web &lt;prod&gt;</Name>"));
    // Standard fields present; text values escaped.
    assert!(text.contains("<Key>Title</Key><Value>Git&amp;Hub</Value>"));
    assert!(text.contains("<Key>UserName</Key><Value>alice</Value>"));
    // KeePass PlainXml writes literal text with ProtectInMemory, while
    // Protected denotes stream-encrypted data inside a KDBX container.
    assert!(text.contains("<Key>Password</Key><Value ProtectInMemory=\"True\">s3cret</Value>"));
    assert!(!text.contains(" Protected=\"True\""));
    assert!(text.contains("<Key>otp</Key><Value>JBSWY3DPEHPK3PXP</Value>"));
    assert!(text.contains("<Key>PIN</Key><Value ProtectInMemory=\"True\">9999</Value>"));
    // Entry UUID is Base64 of the raw 16 bytes and matches the snapshot UUID.
    let entry_uuid = entry_state.root.children[0]
        .entries
        .last()
        .unwrap()
        .uuid
        .clone();
    let expected_b64 = BASE64.encode(uuid::Uuid::parse_str(&entry_uuid).unwrap().as_bytes());
    assert!(text.contains(&format!("<Entry><UUID>{expected_b64}</UUID>")));
    assert!(text.ends_with("</Root></KeePassFile>\n"));
}

#[test]
fn xml_preserves_native_otp_custom_protection_and_expiry() {
    use super::helpers::parse_entry_otp_spec;
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    // This is the EntryInput wire shape produced by the XML import pipeline.
    let input: EntryInput = serde_json::from_value(serde_json::json!({
        "groupUuid": "root", "title": "Synthetic HOTP", "username": "", "password": "",
        "url": "", "notes": "", "expires": "2030-01-02T03:04:05Z",
        "customFields": [{ "name": "HmacOtp", "value": "JBSWY3DPEHPK3PXP:6:42", "protected": true }],
        "attachments": []
    })).unwrap();
    let state = session.add_entries(&[input]).unwrap();
    let uuid = &state.root.entries[0].uuid;
    let field = &state.root.entries[0].custom_fields[0];
    assert!(field.protected);
    assert!(
        field.value.is_empty(),
        "protected OTP must stay out of the snapshot"
    );
    let xml = session.export_xml_content().unwrap();
    assert!(xml.contains(
        "<Key>HmacOtp</Key><Value ProtectInMemory=\"True\">JBSWY3DPEHPK3PXP:6:42</Value>"
    ));
    assert!(
        !xml.contains("<Key>otp</Key>"),
        "native OTP must not be shadowed by a new TOTP field"
    );
    assert!(xml.contains("<Expires>True</Expires>"));
    assert!(xml.contains("<ExpiryTime>2030-01-02T03:04:05Z</ExpiryTime>"));
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    let db = reopened.require_db().unwrap();
    let entry = db
        .entry(super::helpers::parse_entry_id(uuid).unwrap())
        .unwrap();
    let spec = parse_entry_otp_spec(&entry).unwrap();
    assert_eq!(spec.kind, otp::OtpKind::Hotp);
    assert_eq!(spec.counter, 42);
    assert!(entry.fields[FIELD_HMAC_OTP].is_protected());
    assert_eq!(
        entry.times.expiry,
        parse_expiry(Some("2030-01-02T03:04:05Z"))
    );
    assert_eq!(entry.times.expires, Some(true));
}

#[test]
fn export_xml_round_trips_carriage_returns_from_saved_credentials() {
    #[derive(serde::Deserialize)]
    struct File {
        #[serde(rename = "Root")]
        root: Root,
    }
    #[derive(serde::Deserialize)]
    struct Root {
        #[serde(rename = "Group")]
        group: Group,
    }
    #[derive(serde::Deserialize)]
    struct Group {
        #[serde(rename = "Entry")]
        entry: XmlEntry,
    }
    #[derive(serde::Deserialize)]
    struct XmlEntry {
        #[serde(rename = "String")]
        fields: Vec<Field>,
    }
    #[derive(serde::Deserialize)]
    struct Field {
        #[serde(rename = "Key")]
        key: String,
        #[serde(rename = "Value")]
        value: String,
    }

    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let expected = "synthetic\r\nline\rtab\t😀\u{0085}\u{2028}\u{fffd}";
    let input: EntryInput = serde_json::from_value(serde_json::json!({
        "groupUuid": "root", "title": "Synthetic XML", "username": "", "password": expected,
        "url": "", "notes": "", "customFields": [{ "name": "PIN", "value": expected, "protected": true }], "attachments": []
    })).unwrap();
    let state = session.add_entries(&[input]).unwrap();
    let id = state.root.entries[0].uuid.clone();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.get_entry_password(&id).unwrap(), expected);
    let xml = session.export_xml_content().unwrap();
    let parsed: File = quick_xml::de::from_str(&xml).unwrap();
    for key in ["Password", "PIN"] {
        assert_eq!(
            parsed
                .root
                .group
                .entry
                .fields
                .iter()
                .find(|f| f.key == key)
                .unwrap()
                .value,
            expected,
            "XML newline normalization changed a credential"
        );
    }
}

#[test]
fn export_xml_rejects_invalid_saved_secrets_before_destination_write() {
    for invalid in [
        '\u{0000}', '\u{0001}', '\u{000b}', '\u{001f}', '\u{fffe}', '\u{ffff}',
    ] {
        for in_password in [true, false] {
            let dir = TempDir::new().unwrap();
            let (mut session, path) = create_session(&dir);
            let secret = format!("synthetic{invalid}credential");
            let password = if in_password {
                secret.as_str()
            } else {
                "valid-synthetic-password"
            };
            let custom = if in_password {
                "valid-synthetic-field"
            } else {
                secret.as_str()
            };
            let input: EntryInput = serde_json::from_value(serde_json::json!({
            "groupUuid": "root", "title": "Synthetic XML", "username": "", "password": password,
            "url": "", "notes": "", "customFields": [{ "name": "PIN", "value": custom, "protected": true }], "attachments": []
        })).unwrap();
            let state = session.add_entries(&[input]).unwrap();
            let id = state.root.entries[0].uuid.clone();
            session.save().unwrap();
            session.close();
            session.open(&path, "master-password", None).unwrap();
            assert_eq!(session.get_entry_password(&id).unwrap(), password);
            assert_eq!(
                session
                    .get_custom_field_value(&id, "PIN")
                    .unwrap()
                    .as_deref(),
                Some(custom)
            );
            let dest = dir.path().join("export.xml");
            std::fs::write(&dest, b"previous synthetic export").unwrap();
            let result = session.export_xml(dest.to_str().unwrap());
            assert!(
                result.is_err(),
                "invalid XML was reported as successful export"
            );
            assert!(!result.unwrap_err().contains("synthetic"));
            assert_eq!(std::fs::read(&dest).unwrap(), b"previous synthetic export");
            assert_eq!(session.get_entry_password(&id).unwrap(), password);
            assert_eq!(
                session
                    .get_custom_field_value(&id, "PIN")
                    .unwrap()
                    .as_deref(),
                Some(custom)
            );
        }
    }
}

#[test]
fn export_xml_keeps_official_imported_tree_history_and_binary_payloads() {
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct File {
        meta: Meta,
        root: Root,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Meta {
        database_name: String,
        master_key_changed: String,
        binaries: Binaries,
    }
    #[derive(serde::Deserialize)]
    struct Binaries {
        #[serde(rename = "Binary")]
        values: Vec<Binary>,
    }
    #[derive(serde::Deserialize)]
    struct Binary {
        #[serde(rename = "@ID")]
        id: usize,
        #[serde(rename = "$text", default)]
        data: String,
    }
    #[derive(serde::Deserialize)]
    struct Root {
        #[serde(rename = "Group")]
        group: Group,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Group {
        name: String,
        #[serde(default)]
        notes: String,
        #[serde(default)]
        enable_searching: Option<String>,
        #[serde(rename = "Group", default)]
        groups: Vec<Group>,
        #[serde(rename = "Entry", default)]
        entries: Vec<Entry>,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Entry {
        #[serde(rename = "UUID")]
        uuid: String,
        #[serde(rename = "String", default)]
        fields: Vec<Field>,
        #[serde(rename = "Binary", default)]
        binaries: Vec<Reference>,
        #[serde(default)]
        history: Option<History>,
        quality_check: String,
        foreground_color: String,
        background_color: String,
    }
    #[derive(serde::Deserialize)]
    struct History {
        #[serde(rename = "Entry", default)]
        entries: Vec<Entry>,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Field {
        key: String,
        value: Text,
    }
    #[derive(serde::Deserialize)]
    struct Text {
        #[serde(rename = "$text", default)]
        text: String,
        #[serde(rename = "@ProtectInMemory", default)]
        protect: String,
    }
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "PascalCase")]
    struct Reference {
        key: String,
        value: Ref,
    }
    #[derive(serde::Deserialize)]
    struct Ref {
        #[serde(rename = "@Ref")]
        id: usize,
    }
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("synthetic.kdbx");
    let bytes = include_bytes!("../../../tests/fixtures/xml-export-official.kdbx");
    std::fs::write(&path, bytes).unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-interop", None).unwrap();
    // KeePass resets standard-field protection on load/save to its defaults.
    // Exercise the export's per-field flags independently of that client policy.
    let id = session
        .require_db()
        .unwrap()
        .root()
        .groups()
        .find(|g| g.name == "A / B")
        .unwrap()
        .entry_ids()
        .next()
        .unwrap();
    for key in ["Title", "UserName"] {
        let value = session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get(key)
            .unwrap()
            .to_owned();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_protected(key, value);
    }
    let before = session.require_db().unwrap().clone();
    let state = session.state().unwrap().unwrap();
    let output = dir.path().join("export.xml");
    session.export_xml(output.to_str().unwrap()).unwrap();
    let text = zeroize::Zeroizing::new(std::fs::read_to_string(output).unwrap());
    let xml: File = quick_xml::de::from_str(&text).unwrap();
    assert_eq!(xml.meta.database_name, "Synthetic interoperability");
    assert_eq!(xml.meta.master_key_changed, "2026-11-26T01:02:03Z");
    assert_eq!(xml.root.group.groups.len(), 2);
    let empty = xml
        .root
        .group
        .groups
        .iter()
        .find(|g| g.name == "Empty")
        .unwrap();
    assert!(empty.entries.is_empty() && empty.groups.is_empty());
    let group = xml
        .root
        .group
        .groups
        .iter()
        .find(|g| g.name == "A / B")
        .unwrap();
    assert_eq!(group.notes, "group\nnotes"); // Official resave normalizes unprotected CRLF.
    assert_eq!(group.enable_searching.as_deref(), Some("False"));
    let entry = &group.entries[0];
    assert_eq!(entry.quality_check, "False");
    assert_eq!(entry.foreground_color, "#123456");
    assert_eq!(entry.background_color, "#ABCDEF");
    for key in ["Title", "UserName"] {
        assert_eq!(
            entry
                .fields
                .iter()
                .find(|f| f.key == key)
                .unwrap()
                .value
                .protect,
            "True"
        );
    }
    let historical = &entry.history.as_ref().unwrap().entries[0];
    assert_eq!(entry.uuid, historical.uuid);
    for (version, expected) in [
        (entry, "synthetic-current\r\n😀"),
        (historical, "synthetic-previous"),
    ] {
        let field = version.fields.iter().find(|f| f.key == "Password").unwrap();
        assert_eq!(field.value.text, expected);
        assert_eq!(field.value.protect, "True");
        for key in ["Empty secret", FIELD_WEBSITE_RULES] {
            assert_eq!(
                version
                    .fields
                    .iter()
                    .find(|f| f.key == key)
                    .unwrap()
                    .value
                    .protect,
                "True"
            );
        }
        let empty = version
            .fields
            .iter()
            .find(|f| f.key == "Empty secret")
            .unwrap();
        assert!(empty.value.text.is_empty());
    }
    for (version, name, expected) in [
        (entry, "new.bin", vec![0, 255, 13, 10]),
        (historical, "old.bin", vec![1, 2, 3, 255]),
        (entry, "empty.bin", vec![]),
    ] {
        let reference = version.binaries.iter().find(|b| b.key == name).unwrap();
        let binary = xml
            .meta
            .binaries
            .values
            .iter()
            .find(|b| b.id == reference.value.id)
            .unwrap();
        assert_eq!(BASE64.decode(&binary.data).unwrap(), expected);
    }
    assert!(!text.contains(" Protected="));
    assert_eq!(session.require_db().unwrap(), &before);
    let after = session.state().unwrap().unwrap();
    assert_eq!((after.revision, after.dirty), (state.revision, state.dirty));
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn export_xml_rejects_unrepresentable_dates_without_replacing_destination() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    session.require_db_mut().unwrap().meta.master_key_changed = Some(
        chrono::NaiveDate::from_ymd_opt(10000, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
    );
    let dest = dir.path().join("export.xml");
    std::fs::write(&dest, b"previous synthetic export").unwrap();
    let before = session.require_db().unwrap().clone();
    let error = session.export_xml(dest.to_str().unwrap()).unwrap_err();
    assert!(!error.contains("synthetic"));
    assert_eq!(std::fs::read(dest).unwrap(), b"previous synthetic export");
    assert_eq!(session.require_db().unwrap(), &before);
}

/// Create a local vault and seed it into an in-memory remote storage.
fn seed_remote_storage(dir: &TempDir) -> (crate::remote::MemoryStorage, std::path::PathBuf) {
    let seed_path = dir.path().join("seed.kdbx");
    {
        let mut session = VaultSession::default();
        session
            .create(&seed_path, "pw", "Aes", "Aes256", "None", None)
            .unwrap();
    }
    let storage = crate::remote::MemoryStorage::default();
    storage.seed("vaults/seed.kdbx", std::fs::read(&seed_path).unwrap());
    (storage, seed_path)
}

#[test]
fn committed_remote_key_change_survives_local_mirror_failure() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let blocked = dir.path().join("not-a-directory");
    std::fs::write(&blocked, b"fixture").unwrap();
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &blocked,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session.remote.as_mut().unwrap().mode = RemoteMode::SaveLocal;
    let state = session
        .change_master_key("new-synthetic-key", None)
        .unwrap();
    assert!(state
        .mirror_warning
        .as_deref()
        .unwrap()
        .contains("远程已保存"));
    assert!(!state.dirty);
    assert!(!state.read_only);
    let bytes = storage.get("vaults/seed.kdbx").unwrap();
    assert_eq!(
        session.remote.as_ref().unwrap().base_hash,
        crate::crypto::sha256_bytes(&bytes)
    );
    let key = DatabaseKey::new().with_password("new-synthetic-key");
    assert!(keepass::Database::parse(&bytes, key).is_ok());
    // A repeated save uses the new key/base, instead of becoming a conflict.
    assert!(session.save().unwrap().mirror_warning.is_some());
    session.remote.as_mut().unwrap().local_dir = dir.path().join("healthy-mirror");
    assert!(session.save().unwrap().mirror_warning.is_none());
    assert!(dir.path().join("healthy-mirror/seed.kdbx").exists());
}

#[test]
fn committed_remote_creation_is_adopted_when_mirror_fails() {
    let dir = TempDir::new().unwrap();
    let blocked = dir.path().join("not-a-directory");
    std::fs::write(&blocked, b"fixture").unwrap();
    let storage = crate::remote::MemoryStorage::default();
    let mut session = VaultSession::default();
    let state = session
        .create_remote(
            Arc::new(storage.clone()),
            "created.kdbx",
            "synthetic-key",
            "Aes",
            "Aes256",
            "None",
            None,
            RemoteMode::SaveLocal,
            &blocked,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert!(state.mirror_warning.is_some());
    assert!(session.is_open());
    assert!(session.save().is_ok());
    let bytes = storage.get("created.kdbx").unwrap();
    assert_eq!(
        session.remote.as_ref().unwrap().base_hash,
        crate::crypto::sha256_bytes(&bytes)
    );
}

#[test]
fn remote_open_save_round_trip_via_memory_storage() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    let state = session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert_eq!(state.path, "s3://vaults/seed.kdbx");
    assert_eq!(state.file_name, "seed.kdbx");

    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Web".into(),
        })
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: state.root.children[0].uuid.clone(),
            title: "Site".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let saved = session.save().unwrap();
    assert!(!saved.dirty);

    let mut reopened = VaultSession::default();
    let state = reopened
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert_eq!(state.root.children.len(), 1);
    assert_eq!(state.root.children[0].name, "Web");
    assert_eq!(state.root.children[0].entries.len(), 1);
}

#[test]
fn remote_save_detects_external_change_and_conflicts_do_not_trigger_read_only() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Local".into(),
            username: "u".into(),
            password: "pw".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();

    // Another device overwrites the remote file since we opened it.
    let original = storage.get("vaults/seed.kdbx").unwrap();
    storage.put("vaults/seed.kdbx", &[0u8; 64]).unwrap();
    let err = session.save().unwrap_err();
    assert!(err.starts_with("REMOTE_CHANGED"), "unexpected: {err}");
    assert!(
        !session.is_read_only(),
        "conflicts must not degrade the session to read-only"
    );
    assert!(session.state().unwrap().unwrap().dirty);

    // Restoring the remote bytes makes the save succeed and advances the
    // base hash, so a second external change is detected again.
    storage.put("vaults/seed.kdbx", &original).unwrap();
    let saved = session.save().unwrap();
    assert!(!saved.dirty);
    storage.put("vaults/seed.kdbx", &[1u8; 64]).unwrap();
    let err = session.save().unwrap_err();
    assert!(err.starts_with("REMOTE_CHANGED"), "unexpected: {err}");
}

/// ETag-less servers cannot precondition the upload: a writer that slips in
/// between the conflict check and the put must still be caught by the
/// second read, instead of being silently clobbered.
#[test]
fn remote_save_without_etag_rechecks_before_put() {
    use crate::remote::{RemoteObject, RemoteStorage};
    use std::sync::Mutex;

    struct FlappingStorage {
        inner: crate::remote::MemoryStorage,
        reads: Mutex<usize>,
    }
    impl RemoteStorage for FlappingStorage {
        fn list(&self, prefix: &str) -> Result<Vec<RemoteObject>, String> {
            self.inner.list(prefix)
        }
        fn get(&self, key: &str) -> Result<Vec<u8>, String> {
            self.inner.get(key)
        }
        fn put(&self, key: &str, data: &[u8]) -> Result<(), String> {
            self.inner.put(key, data)
        }
        fn get_with_etag(&self, key: &str) -> Result<(Vec<u8>, Option<String>), String> {
            let mut reads = self.reads.lock().unwrap();
            *reads += 1;
            if *reads == 1 {
                // Open path: pristine content, no ETag (plain WebDAV-style).
                Ok((self.inner.get(key)?, None))
            } else {
                // A concurrent writer lands between our check and our put.
                self.inner.put(key, &[9u8; 64]).unwrap();
                Ok((self.inner.get(key)?, None))
            }
        }
        fn put_if_match(&self, key: &str, data: &[u8], _etag: Option<&str>) -> Result<(), String> {
            self.inner.put(key, data)
        }
    }

    let dir = TempDir::new().unwrap();
    let seed_path = dir.path().join("seed.kdbx");
    {
        let mut session = VaultSession::default();
        session
            .create(&seed_path, "pw", "Aes", "Aes256", "None", None)
            .unwrap();
    }
    let inner = crate::remote::MemoryStorage::default();
    inner.seed("vaults/seed.kdbx", std::fs::read(&seed_path).unwrap());
    let storage = Arc::new(FlappingStorage {
        inner,
        reads: Mutex::new(0),
    });
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            storage,
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Local".into(),
            username: "u".into(),
            password: "pw".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let err = session.save().unwrap_err();
    assert!(err.starts_with("REMOTE_CHANGED"), "unexpected: {err}");
    assert!(
        !session.is_read_only(),
        "conflicts must not degrade the session to read-only"
    );
}

#[test]
fn remote_conflict_resolution_force_save_and_refresh() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    let revision_before_local_edit = session.state().unwrap().unwrap().revision;
    session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Local".into(),
            username: "u".into(),
            password: "pw".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let original = storage.get("vaults/seed.kdbx").unwrap();
    storage.put("vaults/seed.kdbx", &[7u8; 32]).unwrap();
    assert!(session.save().unwrap_err().starts_with("REMOTE_CHANGED"));

    // 覆盖远程: force save overwrites and advances the base hash.
    let job = session.prepare_save(true).unwrap();
    let revision = job.revision;
    let new_hash = persist_save(job).unwrap();
    session.complete_save(revision, new_hash).unwrap();
    let remote_now = storage.get("vaults/seed.kdbx").unwrap();
    assert_ne!(remote_now.as_slice(), [7u8; 32]);
    storage.put("vaults/seed.kdbx", &[9u8; 32]).unwrap();
    assert!(session.save().unwrap_err().starts_with("REMOTE_CHANGED"));

    // 下载远程: refresh replaces the session (local edit discarded) and
    // advances the base hash so the next save succeeds.
    storage.put("vaults/seed.kdbx", &original).unwrap();
    let job = session.prepare_remote_refresh().unwrap();
    let revision = job.revision;
    let refreshed = session
        .complete_remote_refresh(revision, persist_remote_refresh(job).unwrap())
        .unwrap();
    assert!(refreshed.revision > revision_before_local_edit);
    assert!(!refreshed.dirty);
    assert!(
        !refreshed.root.entries.iter().any(|e| e.title == "Local"),
        "refresh must discard the local unsaved edit"
    );
    assert!(
        session.save().is_ok(),
        "base hash must advance after refresh"
    );
}

#[test]
fn remote_refresh_completion_rejects_edits_landed_during_download() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();

    let job = session.prepare_remote_refresh().unwrap();
    let revision = job.revision;
    let downloaded = persist_remote_refresh(job).unwrap();
    session
        .add_entry(&merge_test_input("EditDuringRefresh"))
        .unwrap();

    let err = session
        .complete_remote_refresh(revision, downloaded)
        .unwrap_err();
    assert!(err.contains("已发生修改"));
    let state = session.state().unwrap().unwrap();
    assert!(state.dirty);
    assert!(state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "EditDuringRefresh"));
}

#[test]
fn remote_save_local_writes_mirror_and_rotates_backups() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("mirror");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::SaveLocal,
            &local,
            1,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert!(local.join("seed.kdbx").exists());

    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    session.save().unwrap();
    session.save().unwrap();
    session.save().unwrap();

    let bytes = std::fs::read(local.join("seed.kdbx")).unwrap();
    let key = DatabaseKey::new().with_password("pw");
    let db = Database::parse(&bytes, key).unwrap();
    assert_eq!(db.root().groups().count(), 1);

    let backups: Vec<_> = std::fs::read_dir(&local)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".kdbx.bak"))
        .collect();
    assert_eq!(backups.len(), 1);
}

#[test]
fn remote_backup_uses_custom_template_and_prunes_by_shape() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("mirror");
    const TEMPLATE: &str = "{name}-backup-{timestamp}.{ext}.old";

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::SaveLocal,
            &local,
            2,
            TEMPLATE,
        )
        .unwrap();
    assert!(local.join("seed.kdbx").exists());

    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Mail".into(),
        })
        .unwrap();
    session.save().unwrap();
    session.save().unwrap();
    session.save().unwrap();

    let backups: Vec<_> = std::fs::read_dir(&local)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("seed-backup-") && name.ends_with(".kdbx.old"))
        .collect();
    assert_eq!(backups.len(), 2, "keeps only the newest two");
    for name in &backups {
        assert!(
            !name.ends_with(".bak"),
            "custom template must shape the backup name: {name}"
        );
    }
    let old_style: Vec<_> = std::fs::read_dir(&local)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".kdbx.bak"))
        .collect();
    assert!(old_style.is_empty(), "no default-template backups");
}

#[test]
fn opening_local_vault_clears_stale_remote_target() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();

    let local_path = dir.path().join("local.kdbx");
    session
        .create(&local_path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();
    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "LocalOnly".into(),
        })
        .unwrap();
    session.save().unwrap();

    let remote_bytes = storage.get("vaults/seed.kdbx").unwrap();
    let remote_db = Database::parse(&remote_bytes, DatabaseKey::new().with_password("pw")).unwrap();
    assert_eq!(
        remote_db.root().groups().count(),
        0,
        "remote target must not receive local vault data"
    );

    let local_bytes = std::fs::read(&local_path).unwrap();
    let local_db = Database::parse(&local_bytes, DatabaseKey::new().with_password("pw")).unwrap();
    assert_eq!(local_db.root().groups().count(), 1);
}

#[test]
fn add_entry_with_invalid_attachment_does_not_partially_commit() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();

    let err = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Bad".into(),
            username: "u".into(),
            password: "p".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![AttachmentInput {
                name: "a.bin".into(),
                data: Some("!!!not-base64!!!".into()),
            }],
        })
        .unwrap_err();
    assert!(err.contains("附件数据解码失败"));

    let state = session.state().unwrap().unwrap();
    assert!(state.root.entries.is_empty(), "no entry must be committed");
    assert!(!state.dirty, "dirty must not be set after a failed add");
}

#[test]
fn add_entries_batches_multiple_rows_in_one_transaction() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();

    let inputs: Vec<EntryInput> = vec![
        entry_input(ROOT_GROUP_UUID, "A", "u1", "p1", "https://a"),
        entry_input(ROOT_GROUP_UUID, "B", "u2", "p2", "https://b"),
        entry_input(ROOT_GROUP_UUID, "C", "u3", "p3", "https://c"),
    ];
    let state = session.add_entries(&inputs).unwrap();
    assert_eq!(state.root.entries.len(), 3);
    assert!(state.dirty);
    assert_eq!(session.state().unwrap().unwrap().root.entries.len(), 3);
}

#[test]
fn add_entries_empty_input_is_a_noop() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();
    let state = session.add_entries(&[]).unwrap();
    assert!(state.root.entries.is_empty());
    assert!(!state.dirty);
}

#[test]
fn add_entries_aborts_whole_batch_on_bad_attachment() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();

    let inputs: Vec<EntryInput> = vec![
        entry_input(ROOT_GROUP_UUID, "Good", "u", "p", "https://ok"),
        EntryInput {
            attachments: vec![AttachmentInput {
                name: "a.bin".into(),
                data: Some("!!!not-base64!!!".into()),
            }],
            ..entry_input(ROOT_GROUP_UUID, "Bad", "u", "p", "https://bad")
        },
    ];
    let err = session.add_entries(&inputs).unwrap_err();
    assert!(err.contains("附件数据解码失败"));
    let state = session.state().unwrap().unwrap();
    assert!(state.root.entries.is_empty(), "no entry must be committed");
    assert!(!state.dirty);
}

#[test]
fn add_entries_aborts_whole_batch_on_unknown_group() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();

    let inputs: Vec<EntryInput> = vec![
        entry_input(ROOT_GROUP_UUID, "Good", "u", "p", "https://ok"),
        EntryInput {
            group_uuid: "00000000-0000-0000-0000-000000000000".into(),
            ..entry_input(ROOT_GROUP_UUID, "Bad", "u", "p", "https://bad")
        },
    ];
    let err = session.add_entries(&inputs).unwrap_err();
    assert!(err.contains("目标分组不存在"));
    let state = session.state().unwrap().unwrap();
    assert!(state.root.entries.is_empty(), "no entry must be committed");
    assert!(!state.dirty);
}

#[test]
fn delete_entries_is_atomic_on_unknown_uuid() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(ROOT_GROUP_UUID, "E", "u", "p", ""))
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();
    let err = session
        .delete_entries(&[uuid.clone(), "00000000-0000-0000-0000-000000000000".into()])
        .unwrap_err();
    assert!(err.contains("条目不存在"));
    let state = session.state().unwrap().unwrap();
    assert!(
        state.root.entries.iter().any(|e| e.uuid == uuid),
        "no partial delete"
    );
}

#[test]
fn update_entry_flags_rejects_invalid_foreground_color() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(ROOT_GROUP_UUID, "E", "u", "p", ""))
        .unwrap();
    let uuid = state.root.entries.last().unwrap().uuid.clone();
    let err = session
        .update_entry_flags(&uuid, None, None, Some("#zzzzzz".into()))
        .unwrap_err();
    assert!(err.contains("前景色无效"));
}

#[test]
fn update_entry_flags_invalid_color_does_not_set_other_flags() {
    assert_invalid_color_preserves_flags("https://unrelated.example.net");
}

#[test]
fn update_entry_flags_invalid_color_does_not_clear_other_flags() {
    assert_invalid_color_preserves_flags("");
}

fn assert_invalid_color_preserves_flags(override_url: &str) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic flags",
            "synthetic-user",
            "synthetic-password",
            "https://canonical.example",
        ))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session
        .update_entry_flags(
            &uuid,
            Some("https://authorized.example".into()),
            Some(true),
            Some("#123456".into()),
        )
        .unwrap();
    session.save().unwrap();
    let before = session.state().unwrap().unwrap();
    let err = session
        .update_entry_flags(
            &uuid,
            Some(override_url.into()),
            Some(false),
            Some("#zzzzzz".into()),
        )
        .unwrap_err();
    assert_eq!(err, "前景色无效，应为 #RRGGBB");
    let after = session.state().unwrap().unwrap();
    let entry = &after.root.entries[0];
    let cached_unchanged = entry.override_url.as_deref() == Some("https://authorized.example")
        && entry.quality_check
        && entry.foreground_color.as_deref() == Some("#123456");
    let raw = session
        .require_db()
        .unwrap()
        .entry(parse_entry_id(&uuid).unwrap())
        .unwrap();
    let memory_unchanged =
        raw.override_url.as_deref() == Some("https://authorized.example") && raw.quality_check;
    let state_unchanged = after.revision == before.revision && after.dirty == before.dirty;
    let authorized = session.logins_for("https://authorized.example", None).len();
    let unrelated = session
        .logins_for("https://unrelated.example.net", None)
        .len();
    // An explicit save must not persist any part of a rejected update.
    session.save().unwrap();
    session.close();
    let reopened = session.open(&path, "master-password", None).unwrap();
    let entry = &reopened.root.entries[0];
    let persisted_unchanged = entry.override_url.as_deref() == Some("https://authorized.example")
        && entry.quality_check
        && entry.foreground_color.as_deref() == Some("#123456");
    assert_eq!(
        (
            cached_unchanged,
            memory_unchanged,
            state_unchanged,
            authorized,
            unrelated,
            persisted_unchanged
        ),
        (true, true, true, 1, 0, true),
        "rejected flags changed memory/matching/persistence"
    );
}

#[test]
fn remote_refresh_resets_save_failure_counter() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session.note_save_failure();
    session.note_save_failure();
    assert!(!session.is_read_only());
    let job = session.prepare_remote_refresh().unwrap();
    let revision = job.revision;
    session
        .complete_remote_refresh(revision, persist_remote_refresh(job).unwrap())
        .unwrap();
    session.note_save_failure();
    assert!(
        !session.is_read_only(),
        "a successful refresh must reset the consecutive-failure counter"
    );
}

#[test]
fn update_entry_with_invalid_attachment_keeps_original_and_history() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("v.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "pw", "Aes", "Aes256", "None", None)
        .unwrap();
    let added = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Original".into(),
            username: "u".into(),
            password: "p".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = &added.root.entries[0].uuid;

    let bad = EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: "Rewritten".into(),
        username: "u".into(),
        password: "p".into(),
        url: String::new(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![AttachmentInput {
            name: "a.bin".into(),
            data: Some("@@@".into()),
        }],
    };
    let err = session.update_entry(uuid, &bad).unwrap_err();
    assert!(err.contains("附件数据解码失败"));

    let state = session.state().unwrap().unwrap();
    assert_eq!(
        state.root.entries[0].title, "Original",
        "title must be unchanged"
    );
    let history = session.get_entry_history(uuid).unwrap();
    assert!(history.is_empty(), "history must not be polluted");
}

#[test]
fn remote_rejects_invalid_key_or_mode() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");
    let mut session = VaultSession::default();

    let err = session
        .open_remote(
            Arc::new(storage.clone()),
            "  /  ",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap_err();
    assert!(err.contains("Key"));

    let err = session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.txt",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap_err();
    assert!(err.contains("下载"));

    let err = session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/missing.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap_err();
    assert!(err.contains("下载"));

    let err = RemoteMode::parse("cloud").unwrap_err();
    assert!(err.contains("模式"));
    assert_eq!(RemoteMode::parse("memory").unwrap(), RemoteMode::InMemory);
    assert_eq!(RemoteMode::parse("local").unwrap(), RemoteMode::SaveLocal);
}

#[test]
fn remote_opens_database_under_any_key_name() {
    let dir = TempDir::new().unwrap();
    let (storage, seed_path) = seed_remote_storage(&dir);
    let storage = Arc::new(storage);
    let local = dir.path().join("local");
    let seed_bytes = std::fs::read(&seed_path).unwrap();

    // A valid database under a key WITHOUT a `.kdbx` suffix opens normally.
    storage.seed("vaults/backup-noext", seed_bytes.clone());
    let mut session = VaultSession::default();
    let state = session
        .open_remote(
            storage.clone(),
            "vaults/backup-noext",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert_eq!(state.path, "s3://vaults/backup-noext");

    // A non-database object under any key name fails fixed-header admission.
    storage.seed("vaults/notes", b"not a kdbx at all".to_vec());
    let err = session
        .open_remote(
            storage.clone(),
            "vaults/notes",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap_err();
    assert_eq!(err, crate::vault::open_file::VERSION_INVALID);
}

#[test]
fn remote_create_uploads_and_saves_back() {
    let storage = crate::remote::MemoryStorage::default();
    let dir = TempDir::new().unwrap();
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    let state = session
        .create_remote(
            Arc::new(storage.clone()),
            "new/vault.kdbx",
            "pw",
            "Aes",
            "Aes256",
            "None",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert_eq!(state.path, "s3://new/vault.kdbx");
    assert!(storage.get("new/vault.kdbx").is_ok());

    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Web".into(),
        })
        .unwrap();
    session
        .add_entry(&EntryInput {
            group_uuid: state.root.children[0].uuid.clone(),
            title: "Site".into(),
            username: "u".into(),
            password: "pw".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    session.save().unwrap();

    let mut reopened = VaultSession::default();
    let state = reopened
        .open_remote(
            Arc::new(storage.clone()),
            "new/vault.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    assert_eq!(state.root.children[0].name, "Web");
    assert_eq!(state.root.children[0].entries.len(), 1);
}

#[test]
fn remote_close_clears_session_and_storage() {
    let dir = TempDir::new().unwrap();
    let (storage, _) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session.close();
    assert!(!session.is_open());
    assert!(session.state().unwrap().is_none());
}

/// The wipe helpers must zero the *heap* bytes of a secret before it is
/// dropped, not just replace the logical value with an empty string.
/// Read the allocation through a raw pointer while it is still alive.
#[test]
fn wipe_helpers_zero_heap_bytes() {
    let mut password = String::from("master-password-123");
    let p_ptr = password.as_mut_ptr();
    let p_len = password.len();
    wipe_secret_string(&mut password);
    let p_bytes = unsafe { std::slice::from_raw_parts(p_ptr, p_len) };
    assert!(p_bytes.iter().all(|&b| b == 0));

    let mut keyfile = Vec::from("keyfile-bytes");
    let k_ptr = keyfile.as_mut_ptr();
    let k_len = keyfile.len();
    wipe_secret_bytes(&mut keyfile);
    let k_bytes = unsafe { std::slice::from_raw_parts(k_ptr, k_len) };
    assert!(k_bytes.iter().all(|&b| b == 0));
}

/// `close` must clear the master password and keyfile from the session
/// (the wipe itself is covered by `wipe_helpers_zero_heap_bytes`).
#[test]
fn close_clears_stored_secrets() {
    let dir = TempDir::new().unwrap();
    let keyfile = write_keyfile(&dir);
    let path = dir.path().join("test.kdbx");
    let mut session = VaultSession::default();
    session
        .create(
            &path,
            "master-password",
            "Aes",
            "Aes256",
            "None",
            Some(&keyfile),
        )
        .unwrap();
    assert!(session.password.is_some());
    assert!(session.keyfile.is_some());
    session.close();
    assert!(session.password.is_none());
    assert!(session.keyfile.is_none());
    assert!(!session.is_open());
}

#[test]
fn autotype_match_ranks_url_host_above_title_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let entry = |title: &str, url: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: "p".into(),
        url: url.into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session
        .add_entry(&entry("GitHub", "https://github.com"))
        .unwrap();
    let github = state.root.entries[0].uuid.clone();
    session
        .add_entry(&entry("GitHub", "https://example.com"))
        .unwrap();
    session
        .add_entry(&entry("Notebook", "https://notes.dev"))
        .unwrap();

    // URL host wins over title when both match.
    assert_eq!(
        session
            .autotype_match_with_options(
                "GitHub - Home · github.com",
                &crate::config::AutoTypeMatchingSettings {
                    match_host: true,
                    ..Default::default()
                }
            )
            .unwrap(),
        github
    );
    // Title-only match still works.
    assert_eq!(
        session
            .autotype_match_with_options(
                "Log in to Notebook",
                &crate::config::AutoTypeMatchingSettings {
                    match_host: true,
                    ..Default::default()
                }
            )
            .unwrap()
            .len(),
        36
    );
    // No match.
    let err = session
        .autotype_match_with_options(
            "Random app",
            &crate::config::AutoTypeMatchingSettings {
                match_host: true,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(err.contains("没有找到匹配"));

    // Trashed entries are never matched.
    let trash = session.delete_entry(&github).unwrap();
    let bin = &trash.root.children[0];
    assert_eq!(bin.name, "回收站");
    session
        .add_entry(&EntryInput {
            group_uuid: bin.uuid.clone(),
            title: "Trashy".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://github.com".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let err = session
        .autotype_match_with_options(
            "Trashy dashboard",
            &crate::config::AutoTypeMatchingSettings {
                match_host: true,
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(err.contains("没有找到匹配"));
}

#[test]
fn autotype_match_skips_groups_with_searching_disabled() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    // Group A is normally searchable; its entry matches the window title.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "A".into(),
            icon: None,
        })
        .unwrap();
    let group_a = state.root.children[0].uuid.clone();
    let state = session
        .add_entry(&EntryInput {
            group_uuid: group_a.clone(),
            title: "Secret".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://secret.example".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let secret = state.root.children[0].entries[0].uuid.clone();
    assert_eq!(
        session.autotype_match("Secret dashboard").unwrap(),
        secret,
        "searchable group must match"
    );

    // Disable searching on the group (KeePass EnableSearching=false); its
    // entries are then invisible to auto-type matching.
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db
            .group_mut(super::helpers::parse_group_id(&group_a).unwrap())
            .expect("group must exist");
        group.enable_searching = Some(false);
    }
    let err = session.autotype_match("Secret dashboard").unwrap_err();
    assert!(
        err.contains("没有找到匹配"),
        "disabled group must not match"
    );

    // The flag is inherited (KeePass semantics: an absent flag means "take
    // the parent's"): a descendant under a disabled group stays excluded even
    // when its own flag is unset. An explicit enable is covered separately.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(group_a.clone()),
            name: "A1".into(),
            icon: None,
        })
        .unwrap();
    let group_a1 = state
        .root
        .children
        .iter()
        .find(|g| g.uuid == group_a)
        .unwrap()
        .children[0]
        .uuid
        .clone();
    let _state = session
        .add_entry(&EntryInput {
            group_uuid: group_a1.clone(),
            title: "Child secret".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://child.example".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let err = session.autotype_match("Child secret window").unwrap_err();
    assert!(
        err.contains("没有找到匹配"),
        "descendant must inherit the disabled ancestor flag"
    );
    let snapshot = session.snapshot().unwrap();
    let group = snapshot
        .root
        .children
        .iter()
        .find(|g| g.uuid == group_a)
        .expect("group in snapshot");
    assert!(
        !group.enable_searching,
        "group A must expose the disabled flag"
    );
    let a1 = group.children[0].clone();
    assert!(!a1.enable_searching);
    assert_eq!(a1.searching_setting, None);

    // Re-enabling the ancestor restores the whole subtree's matchability.
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db
            .group_mut(super::helpers::parse_group_id(&group_a).unwrap())
            .expect("group must exist");
        group.enable_searching = Some(true);
    }
    let matched = session.autotype_match("Child secret window").unwrap();
    assert!(
        !matched.is_empty(),
        "re-enabled ancestor re-includes subtree"
    );
}

#[test]
fn url_host_strips_scheme_port_and_path() {
    assert_eq!(
        url_host("https://github.com/login"),
        Some("github.com".into())
    );
    assert_eq!(url_host("http://a.b.c:8080/x?y=1"), Some("a.b.c".into()));
    assert_eq!(url_host("plain-host"), Some("plain-host".into()));
    assert_eq!(url_host(""), None);
}

#[test]
fn ref_match_skips_groups_with_searching_disabled() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    // Entry inside a search-disabled group must be invisible to {REF:...}.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Hidden".into(),
            icon: None,
        })
        .unwrap();
    let hidden = state.root.children[0].uuid.clone();
    session
        .add_entry(&EntryInput {
            group_uuid: hidden.clone(),
            title: "HiddenBank".into(),
            username: "h-u".into(),
            password: "h-pass".into(),
            url: "https://hidden.example".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db
            .group_mut(super::helpers::parse_group_id(&hidden).unwrap())
            .expect("group must exist");
        group.enable_searching = Some(false);
    }
    let err = session
        .expand_autotype_sequence("{REF:P@T:HiddenBank}")
        .unwrap_err();
    assert!(
        err.contains("未找到匹配"),
        "entry in a search-disabled group must not resolve by title: {err}"
    );

    // A sibling entry (searchable) still resolves.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "Visible".into(),
            icon: None,
        })
        .unwrap();
    let visible = state
        .root
        .children
        .iter()
        .find(|g| g.name == "Visible")
        .expect("visible group in snapshot")
        .uuid
        .clone();
    session
        .add_entry(&EntryInput {
            group_uuid: visible.clone(),
            title: "VisibleBank".into(),
            username: "v-u".into(),
            password: "v-pass".into(),
            url: "https://visible.example".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    assert_eq!(
        session
            .expand_autotype_sequence("{REF:P@T:VisibleBank}")
            .unwrap(),
        "v-pass"
    );
}

#[test]
fn autotype_sequence_resolves_entry_then_group_then_default() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let entry = |group_uuid: &str, title: &str| EntryInput {
        group_uuid: group_uuid.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: "p".into(),
        url: "".into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };

    // Group G with a default sequence; entry E inside it without its own.
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            name: "G".into(),
            icon: None,
        })
        .unwrap();
    let g = state.root.children[0].uuid.clone();
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db
            .group_mut(super::helpers::parse_group_id(&g).unwrap())
            .expect("group must exist");
        group.default_autotype_sequence = Some("{TITLE}{ENTER}".into());
    }
    let state = session.add_entry(&entry(&g, "E")).unwrap();
    let e = state.root.children[0].entries[0].uuid.clone();
    assert_eq!(
        session.resolve_autotype_sequence(&e).unwrap().as_deref(),
        Some("{TITLE}{ENTER}"),
        "group sequence is used when the entry defines none"
    );

    // An entry-level AutoType sequence overrides the group's.
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db
            .entry_mut(parse_entry_id(&e).unwrap())
            .expect("entry must exist");
        entry.autotype = Some(keepass::db::AutoType {
            enabled: true,
            default_sequence: Some("{USERNAME}{ENTER}".into()),
            ..Default::default()
        });
    }
    assert_eq!(
        session.resolve_autotype_sequence(&e).unwrap().as_deref(),
        Some("{USERNAME}{ENTER}"),
        "entry sequence overrides the group sequence"
    );

    // Entry with AutoType disabled yields None (no auto-type at all).
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db
            .entry_mut(parse_entry_id(&e).unwrap())
            .expect("entry must exist");
        if let Some(autotype) = entry.autotype.as_mut() {
            autotype.enabled = false;
        }
    }
    assert_eq!(
        session.resolve_autotype_sequence(&e).unwrap(),
        None,
        "disabled entry AutoType yields no sequence"
    );

    // Group with auto-type disabled yields None for a sequence-less entry.
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db
            .group_mut(super::helpers::parse_group_id(&g).unwrap())
            .expect("group must exist");
        group.enable_autotype = Some(false);
        group.default_autotype_sequence = Some("{TITLE}{ENTER}".into());
    }
    assert_eq!(
        session.resolve_autotype_sequence(&e).unwrap(),
        None,
        "disabled group auto-type yields no sequence"
    );

    // Root entry with no sequences anywhere falls back to the global default.
    let state = session
        .add_entry(&entry(ROOT_GROUP_UUID, "RootEntry"))
        .unwrap();
    let root_entry = state.root.entries[0].uuid.clone();
    assert_eq!(
        session.resolve_autotype_sequence(&root_entry).unwrap(),
        None,
        "no entry/group sequence resolves to None; caller uses the global default"
    );
}

#[test]
fn expand_autotype_sequence_resolves_refs_across_entries() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let entry = |title: &str, username: &str, password: &str, url: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: username.into(),
        password: password.into(),
        url: url.into(),
        notes: "".into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session
        .add_entry(&entry("Bank", "alice", "secret123", "https://bank.example"))
        .unwrap();
    let bank_uuid = state.root.entries[0].uuid.clone();
    session
        .add_entry(&entry(
            "Mail",
            "mail-bot",
            "mail-pass",
            "https://mail.example",
        ))
        .unwrap();

    // By UUID (case-insensitive, dashes tolerated).
    let expanded = session
        .expand_autotype_sequence(&format!(
            "{{REF:U@I:{bank_uuid}}}{{TAB}}{{REF:P@I:{bank_uuid}}}"
        ))
        .unwrap();
    assert_eq!(expanded, format!("alice{{TAB}}secret123"));
    // By title / URL substring.
    assert_eq!(
        session.expand_autotype_sequence("{REF:P@T:bank}").unwrap(),
        "secret123"
    );
    assert_eq!(
        session
            .expand_autotype_sequence("{REF:U@A:mail.example}")
            .unwrap(),
        "mail-bot"
    );
    // UUID as wanted field.
    assert_eq!(
        session.expand_autotype_sequence("{REF:I@T:Bank}").unwrap(),
        bank_uuid
    );
    // Custom-string name as search (O), standard field as target.
    session
        .update_entry(
            &bank_uuid,
            &EntryInput {
                group_uuid: ROOT_GROUP_UUID.to_owned(),
                title: "Bank".into(),
                username: "alice".into(),
                password: "secret123".into(),
                url: "https://bank.example".into(),
                notes: "".into(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: vec![CustomField {
                    name: "Customer Id".into(),
                    value: "CUST-42".into(),
                    protected: false,
                }],
                attachments: vec![],
            },
        )
        .unwrap();
    assert_eq!(
        session
            .expand_autotype_sequence("{REF:U@O:Customer Id}")
            .unwrap(),
        "alice"
    );
    // Custom string field name as the target field (KeePass
    // `{REF:<CustomName>@...}`), matched case-insensitively.
    assert_eq!(
        session
            .expand_autotype_sequence("{REF:Customer Id@T:Bank}")
            .unwrap(),
        "CUST-42"
    );
    assert_eq!(
        session
            .expand_autotype_sequence("{REF:customer id@T:Bank}")
            .unwrap(),
        "CUST-42"
    );
    // Unresolvable reference fails with a Chinese message.
    let err = session
        .expand_autotype_sequence("{REF:P@T:missing}")
        .unwrap_err();
    assert!(err.contains("未找到匹配条目"));
}

#[test]
fn expand_autotype_sequence_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "Old".into(),
            username: "u".into(),
            password: "p".into(),
            url: "".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let old_uuid = state.root.entries[0].uuid.clone();
    session.delete_entry(&old_uuid).unwrap();
    let err = session
        .expand_autotype_sequence(&format!("{{REF:P@I:{old_uuid}}}"))
        .unwrap_err();
    assert!(err.contains("未找到匹配条目"));
}

#[test]
fn parse_expiry_accepts_frontend_iso_with_milliseconds() {
    assert_eq!(
        parse_expiry(Some("2026-08-01T12:34:56.000Z")),
        Some(
            chrono::NaiveDate::from_ymd_opt(2026, 8, 1)
                .unwrap()
                .and_hms_opt(12, 34, 56)
                .unwrap()
        )
    );
    assert_eq!(
        parse_expiry(Some("2099-12-31T23:59:59.500Z")).map(|d| d.and_utc().timestamp_millis()),
        Some(
            chrono::NaiveDate::from_ymd_opt(2099, 12, 31)
                .unwrap()
                .and_hms_opt(23, 59, 59)
                .unwrap()
                .and_utc()
                .timestamp_millis()
                + 500
        )
    );
    assert_eq!(
        parse_expiry(Some("2020-01-01T00:00:00Z")),
        Some(
            chrono::NaiveDate::from_ymd_opt(2020, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap()
        )
    );
}

#[test]
fn parse_expiry_accepts_legacy_naive_and_rejects_garbage() {
    assert_eq!(
        parse_expiry(Some("2020-01-01T00:00:00")),
        Some(
            chrono::NaiveDate::from_ymd_opt(2020, 1, 1)
                .unwrap()
                .and_hms_opt(0, 0, 0)
                .unwrap()
        )
    );
    assert_eq!(parse_expiry(Some("")), None);
    assert_eq!(parse_expiry(None), None);
    assert_eq!(parse_expiry(Some("not-a-date")), None);
}

// -- browser bridge (KeePassHttp) --------------------------------------

fn entry_input(
    group_uuid: &str,
    title: &str,
    username: &str,
    password: &str,
    url: &str,
) -> EntryInput {
    EntryInput {
        group_uuid: group_uuid.to_owned(),
        title: title.to_owned(),
        username: username.to_owned(),
        password: password.to_owned(),
        url: url.to_owned(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: Vec::new(),
        attachments: Vec::new(),
    }
}

#[test]
fn bridge_client_keys_are_session_held_and_wiped_on_close() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    assert_eq!(session.list_clients(), Vec::<String>::new());
    assert!(session.client_key("browser-a").is_none());

    session.register_client("browser-a", vec![1u8; 32]);
    session.register_client("browser-b", vec![2u8; 32]);
    assert_eq!(session.client_key("browser-a").unwrap(), vec![1u8; 32]);
    assert!(session.list_clients().contains(&"browser-a".to_owned()));
    assert!(session.list_clients().contains(&"browser-b".to_owned()));

    assert!(session.remove_client("browser-a"));
    assert!(!session.remove_client("browser-a"));
    assert_eq!(session.list_clients(), vec!["browser-b".to_owned()]);

    session.close();
    assert!(!session.is_open());
    assert_eq!(session.list_clients(), Vec::<String>::new());
    assert!(session.client_key("browser-b").is_none());
}

#[test]
fn bridge_logins_match_host_and_subdomains_but_not_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let root = ROOT_GROUP_UUID.to_owned();

    let state = session
        .add_entry(&entry_input(
            &root,
            "主站",
            "user@example",
            "pw-1",
            "https://example.com",
        ))
        .unwrap();
    let _ = state;
    session
        .add_entry(&entry_input(
            &root,
            "子域",
            "user@www",
            "pw-2",
            "https://www.example.com",
        ))
        .unwrap();
    let state = session
        .add_entry(&entry_input(
            &root,
            "无关",
            "user@else",
            "pw-3",
            "https://elsewhere.io",
        ))
        .unwrap();
    let www_uuid = state.root.entries[1].uuid.clone();
    let other_uuid = state.root.entries[2].uuid.clone();
    let _ = other_uuid;

    // Exact host, subdomain-of, and superdomain-of all match.
    let logins = session.logins_for("https://example.com/login", None);
    assert_eq!(logins.len(), 2);
    assert!(logins.iter().any(|l| l.login == "user@www"));

    // A request subdomain matches the bare entry host only.
    let logins = session.logins_for("https://sub.example.com", None);
    assert_eq!(logins.len(), 1);
    assert_eq!(logins[0].login, "user@example");

    // Submit URL can match too (elsewhere + example.com + www.example.com).
    let logins = session.logins_for("https://elsewhere.io", Some("https://example.com"));
    assert_eq!(logins.len(), 3);

    // No URL at all matches nothing.
    let logins = session.logins_for("https://example.com", None);
    assert!(logins.iter().all(|l| !l.uuid.is_empty()));
    assert!(session.logins_for("", None).is_empty());
    assert!(session.logins_for("https://nomatch.xyz", None).is_empty());

    // Entries moved to the recycle bin are invisible to the bridge.
    session.delete_entry(&www_uuid).unwrap();
    let logins = session.logins_for("https://www.example.com", None);
    assert!(logins.iter().all(|l| l.uuid != www_uuid));
    let logins = session.logins_for("https://example.com", None);
    assert!(logins.iter().all(|l| l.uuid != www_uuid));
    assert!(logins.iter().any(|l| l.login == "user@example"));
}

#[test]
fn bridge_set_login_updates_entry_fields() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let root = ROOT_GROUP_UUID.to_owned();

    let state = session
        .add_entry(&entry_input(
            &root,
            "站点",
            "old-user",
            "old-pw",
            "https://example.com",
        ))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    session
        .set_login("new-user", "new-pw", "https://example.com/sso", Some(&uuid))
        .unwrap();
    assert_eq!(session.get_entry_password(&uuid).unwrap(), "new-pw");
    assert_eq!(
        session.autotype_context(&uuid).unwrap().username,
        "new-user"
    );
    assert_eq!(
        session.autotype_context(&uuid).unwrap().url,
        "https://example.com"
    );
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    let history = entry.history.as_ref().unwrap();
    assert!(history.get_entries().iter().any(|entry| {
        entry.get_username() == Some("old-user") && entry.get_password() == Some("old-pw")
    }));

    let revision = session.state().unwrap().unwrap().revision;
    session
        .set_login(
            "new-user",
            "new-pw",
            "https://unrelated.example/ignored",
            Some(&uuid),
        )
        .unwrap();
    assert_eq!(session.state().unwrap().unwrap().revision, revision);

    let err = session.set_login(
        "u",
        "p",
        "https://example.com",
        Some("00000000-0000-0000-0000-000000000000"),
    );
    assert!(err.is_err());
}

#[test]
fn bridge_create_login_adds_entry_with_host_title() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    session
        .create_login("fresh-user", "fresh-pw", "https://fresh.example.net/x")
        .unwrap();

    let state = session.state().unwrap().unwrap();
    assert_eq!(state.root.entries.len(), 1);
    let entry = &state.root.entries[0];
    assert_eq!(entry.title, "fresh.example.net");
    assert_eq!(entry.username, "fresh-user");

    session.create_login("u2", "p2", "not-a-url").unwrap();
    let state = session.state().unwrap().unwrap();
    assert_eq!(state.root.entries[1].title, "not-a-url");
}

#[test]
fn bridge_db_hash_is_sha1_hex_of_root_and_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let hash = session.db_hash();
    assert_eq!(hash.len(), 40);
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));

    // A recycled entry changes the hash (recycle-bin uuid is part of it).
    let state = session
        .add_entry(&entry_input(ROOT_GROUP_UUID, "x", "u", "p", "https://a.b"))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.delete_entry(&uuid).unwrap();
    let after = session.db_hash();
    assert_eq!(after.len(), 40);
    assert_ne!(after, hash);

    session.close();
    assert_eq!(session.db_hash(), "");
}

// -- KeePassRPC host ----------------------------------------------------

#[test]
fn rpc_keys_are_session_held_and_wiped_on_close() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    assert!(session.rpc_key("user@browser").is_none());
    session.register_rpc_key("user@browser", vec![7u8; 32]);
    assert_eq!(session.rpc_key("user@browser").unwrap(), vec![7u8; 32]);

    session.close();
    assert!(session.rpc_key("user@browser").is_none());
}

#[test]
fn rpc_session_timeout_wipes_keys_after_expiry_and_resets_on_register() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    // Zero timeout (default): keys never expire.
    session.register_rpc_key("user@browser", vec![7u8; 32]);
    assert!(session.rpc_keys_expiry.is_none());
    assert_eq!(session.rpc_key("user@browser").unwrap(), vec![7u8; 32]);

    // A one-second timeout arms the countdown at registration.
    session.rpc_session_timeout_secs = 1;
    session.reset_rpc_key_expiry();
    assert!(session.rpc_keys_expiry.is_some());
    assert_eq!(session.rpc_key("user@browser").unwrap(), vec![7u8; 32]);

    // Once the countdown lapses the key is wiped, not served.
    session.rpc_keys_expiry = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
    assert!(session.rpc_key("user@browser").is_none());
    assert!(session.rpc_keys.is_empty());
    assert!(session.rpc_keys_expiry.is_none());

    // Re-registering restarts the countdown.
    session.register_rpc_key("user@browser", vec![8u8; 32]);
    assert!(session.rpc_key("user@browser").is_some());
}

#[test]
fn close_keeping_rpc_session_retains_rpc_keys_but_wipes_bridge_and_secrets() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    session.register_rpc_key("user@browser", vec![7u8; 32]);
    session
        .bridge_keys
        .insert("bridge".to_owned(), vec![9u8; 24]);

    session.close_keeping_rpc_session();

    assert!(session.rpc_key("user@browser").is_some());
    assert!(session.bridge_keys.is_empty());
    assert!(session.password.is_none());
    assert!(session.keyfile.is_none());
    assert!(!session.is_open());
}

#[test]
fn rpc_database_dto_builds_group_tree_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.to_owned()),
            icon: None,
            name: "Internet".into(),
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();
    session
        .add_entry(&entry_input(
            &group_uuid,
            "Example",
            "alice",
            "s3cret",
            "https://example.com/login",
        ))
        .unwrap();
    let root_entry = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Trash",
            "ghost",
            "pw-x",
            "https://ghost.example",
        ))
        .unwrap();
    let trash_uuid = root_entry.root.entries[0].uuid.clone();

    let db = session.database().unwrap();
    assert_eq!(db.file_name, "test.kdbx");
    assert!(db.active);
    assert_eq!(db.root.title, "Root");
    assert_eq!(db.root.children.len(), 1);
    assert_eq!(db.root.children[0].title, "Internet");
    assert_eq!(db.root.children[0].path, "Root/Internet");
    assert_eq!(db.root.children[0].children.len(), 0);

    // Moved to recycle bin: gone from the tree and from FindLogins.
    session.delete_entry(&trash_uuid).unwrap();
    let db = session.database().unwrap();
    assert!(db.root.entries.is_empty());
    let logins = session.find_logins(&["https://ghost.example".to_owned()], None, None, None);
    assert!(logins.is_empty());
}

#[test]
fn rpc_find_logins_matches_url_uuid_and_free_text() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let root = ROOT_GROUP_UUID.to_owned();

    session
        .add_entry(&entry_input(
            &root,
            "Example",
            "alice",
            "s3cret",
            "https://example.com/login",
        ))
        .unwrap();
    session
        .add_entry(&entry_input(
            &root,
            "Other",
            "bob",
            "pw-2",
            "https://other.example",
        ))
        .unwrap();

    let by_url = session.find_logins(
        &["https://example.com/dashboard".to_owned()],
        None,
        None,
        None,
    );
    assert_eq!(by_url.len(), 1);
    assert_eq!(by_url[0].username, "alice");
    assert_eq!(by_url[0].password, "s3cret");
    assert_eq!(by_url[0].urls, vec!["https://example.com/login".to_owned()]);
    assert_eq!(by_url[0].parent_group.title, "Root");

    let uuid = by_url[0].uuid.clone();
    let by_uuid = session.find_logins(&[], Some(&uuid), None, None);
    assert_eq!(by_uuid.len(), 1);

    let by_text = session.find_logins(&[], None, Some("Examp"), None);
    assert_eq!(by_text.len(), 1);
    assert_eq!(by_text[0].title, "Example");

    let by_username = session.find_logins(&[], None, None, Some("bob"));
    assert_eq!(by_username.len(), 1);
    assert_eq!(by_username[0].username, "bob");

    session.close();
    assert!(session
        .find_logins(&["https://example.com".to_owned()], None, None, None)
        .is_empty());
    assert!(session.database().is_none());
}

// -- KeePassRPC altURLs (additional custom match URLs) ----------------

const KPRPC_JSON: &str = "KPRPC JSON";

fn entry_with_alt_urls(
    session: &mut VaultSession,
    title: &str,
    primary_url: &str,
    alt_urls: Vec<&str>,
) -> String {
    let json = format!(
        "{{\"version\":1,\"altURLs\":{}}}",
        serde_json::to_string(&alt_urls).unwrap()
    );
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: title.into(),
            username: "u".into(),
            password: "p".into(),
            url: primary_url.into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: KPRPC_JSON.to_owned(),
                value: json,
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    // Prove the JSON survived the write as a real KDBX custom field.
    let uuid = state.root.entries[0].uuid.clone();
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    assert!(entry.get("URL").is_some(), "primary URL must exist");
    assert!(
        entry
            .get(KPRPC_JSON)
            .unwrap_or_default()
            .contains("altURLs"),
        "KPRPC JSON must be persisted"
    );
    uuid
}

#[test]
fn entry_match_urls_includes_primary_and_alt_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let uuid = entry_with_alt_urls(
        &mut session,
        "主站",
        "https://example.com",
        vec!["https://alt1.example", "https://alt2.example"],
    );
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    let urls = super::helpers::entry_match_urls(&entry);
    assert_eq!(
        urls,
        vec![
            "https://example.com".to_owned(),
            "https://alt1.example".to_owned(),
            "https://alt2.example".to_owned()
        ]
    );
}

#[test]
fn entry_without_kprpc_json_matches_primary_url_only() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "普通",
            "u",
            "p",
            "https://example.com",
        ))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    assert_eq!(
        super::helpers::entry_match_urls(&entry),
        vec!["https://example.com".to_owned()]
    );
}

#[test]
fn malformed_kprpc_json_degrades_to_primary_url() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "坏".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://example.com".into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: KPRPC_JSON.to_owned(),
                value: "not-json{{".into(),
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    assert_eq!(
        super::helpers::entry_match_urls(&entry),
        vec!["https://example.com".to_owned()]
    );
}

#[test]
fn bridge_matches_alt_urls_written_by_kee() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_alt_urls(
        &mut session,
        "主站",
        "https://example.com",
        vec!["https://alt1.example"],
    );

    // Primary URL still matches.
    let logins = session.logins_for("https://example.com/login", None);
    assert_eq!(logins.len(), 1);
    // The Kee-written alternative URL also matches.
    let logins = session.logins_for("https://alt1.example/app", None);
    assert_eq!(logins.len(), 1);
    // A subdomain of the alternative URL matches too (host-level matching).
    let logins = session.logins_for("https://sub.alt1.example", None);
    assert_eq!(logins.len(), 1);
    // Unrelated host does not match.
    assert!(session.logins_for("https://elsewhere.io", None).is_empty());
}

#[test]
fn rpc_find_logins_matches_alt_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_alt_urls(
        &mut session,
        "主站",
        "https://example.com",
        vec!["https://alt1.example"],
    );

    let logins = session.find_logins(&["https://alt1.example".to_owned()], None, None, None);
    assert_eq!(logins.len(), 1);
    // The returned entry exposes both the primary and alternative URLs to Kee.
    assert_eq!(
        logins[0].urls,
        vec![
            "https://example.com".to_owned(),
            "https://alt1.example".to_owned()
        ]
    );
}

#[test]
fn autotype_match_considers_alt_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let uuid = entry_with_alt_urls(
        &mut session,
        "某站",
        "https://example.com",
        vec!["https://alt1.example"],
    );
    let matched = session
        .autotype_match_with_options(
            "Login · alt1.example",
            &crate::config::AutoTypeMatchingSettings {
                match_host: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(matched, uuid);
}

// -- OverrideURL ---------------------------------------------------------

#[test]
fn override_url_replaces_url_for_matching() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let uuid = entry_with_alt_urls(
        &mut session,
        "某站",
        "https://stored.example",
        vec!["https://alt1.example"],
    );
    // OverrideURL is set to the real deployment URL; the URL field holds a
    // placeholder that must NOT be used for matching.
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db
            .entry_mut(parse_entry_id(&uuid).unwrap())
            .expect("entry must exist");
        entry.override_url = Some("https://real.example".into());
    }

    // The override wins over the URL field in the match-URL list.
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    assert_eq!(
        super::helpers::entry_match_urls(&entry),
        vec![
            "https://real.example".to_owned(),
            "https://alt1.example".to_owned()
        ]
    );
    // logins_for (bridge) matches on the override host.
    assert_eq!(
        session.logins_for("https://real.example/login", None).len(),
        1
    );
    // The stored URL field alone no longer matches.
    assert!(session
        .logins_for("https://stored.example/login", None)
        .is_empty());
    // find_logins matches on the override.
    assert_eq!(
        session
            .find_logins(&["https://real.example".to_owned()], None, None, None)
            .len(),
        1
    );
    // Auto-type window detection uses the override too.
    let matched = session
        .autotype_match_with_options(
            "Login · real.example",
            &crate::config::AutoTypeMatchingSettings {
                match_host: true,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(matched, uuid);
}

#[test]
fn empty_override_url_falls_back_to_url_field() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let uuid = entry_with_alt_urls(&mut session, "某站", "https://stored.example", vec![]);
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db
            .entry_mut(parse_entry_id(&uuid).unwrap())
            .expect("entry must exist");
        entry.override_url = Some("".into());
    }
    let id = parse_entry_id(&uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    assert_eq!(
        super::helpers::entry_match_urls(&entry),
        vec!["https://stored.example".to_owned()]
    );
    assert_eq!(
        session
            .logins_for("https://stored.example/login", None)
            .len(),
        1
    );
}

#[test]
fn entry_flags_edit_advances_time_and_merges_after_reopen() {
    assert_attribute_edit_advances_time_and_merges(false);
}

#[test]
fn entry_autotype_edit_advances_time_and_merges_after_reopen() {
    assert_attribute_edit_advances_time_and_merges(true);
}

fn apply_synthetic_attribute_edit(session: &mut VaultSession, uuid: &str, autotype: bool) {
    if autotype {
        session
            .update_entry_autotype(
                uuid,
                &EntryAutoTypeInput {
                    enabled: false,
                    default_sequence: Some(" {USERNAME} ".into()),
                    associations: vec![AutoTypeAssociationDto {
                        window: " Synthetic* ".into(),
                        sequence: "{TAB}".into(),
                    }],
                },
            )
            .unwrap();
    } else {
        session
            .update_entry_flags(
                uuid,
                Some(" https://synthetic.example/override ".into()),
                Some(false),
                Some(" #123456 ".into()),
            )
            .unwrap();
    }
}

fn assert_attribute_edit_advances_time_and_merges(autotype: bool) {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "Synthetic attributes",
            "",
            "",
            "",
        ))
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = parse_entry_id(&uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(10));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let baseline = session.require_db().unwrap().clone();
    apply_synthetic_attribute_edit(&mut session, &uuid, autotype);
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let current = session.require_db().unwrap();
    // An unchanged copy of the same vault must not conflict with one actual
    // edit just because the attribute path forgot LastModificationTime.
    for (local, remote) in [(&baseline, current), (current, &baseline)] {
        let result = merge_databases(local, remote);
        assert!(result.is_ok(), "one-sided attribute edit must merge");
        let merged = result.unwrap();
        let entry = merged.entry(id).unwrap();
        let expected = current.entry(id).unwrap();
        assert!(entry.autotype == expected.autotype);
        assert!(entry.override_url == expected.override_url);
        assert_eq!(entry.quality_check, expected.quality_check);
        assert!(entry.foreground_color == expected.foreground_color);
    }
    assert!(current.entry(id).unwrap().times.last_modification > Some(merge_ts(10)));
    // Repeating the normalized values must not make an unchanged record look
    // newer. Pin its timestamp so wall-clock precision cannot hide a rewrite.
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    apply_synthetic_attribute_edit(&mut session, &uuid, autotype);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .last_modification,
        Some(merge_ts(20))
    );
}

#[test]
fn update_entry_flags_round_trips_override_url_and_quality_check() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "login".into(),
            username: "u".into(),
            password: "p".into(),
            url: "https://stored.example".into(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: Vec::new(),
            attachments: Vec::new(),
        })
        .unwrap();
    let uuid = state.root.entries[0].uuid.clone();

    // Set the flags and a foreground color.
    let updated = session
        .update_entry_flags(
            &uuid,
            Some("https://real.example".into()),
            Some(false),
            Some("#FF0000".into()),
        )
        .unwrap();
    let entry = updated
        .root
        .entries
        .iter()
        .find(|e| e.uuid == uuid)
        .unwrap();
    assert_eq!(entry.override_url.as_deref(), Some("https://real.example"));
    assert!(!entry.quality_check);
    assert_eq!(entry.foreground_color.as_deref(), Some("#FF0000"));

    // Absent flags keep the current values.
    let updated = session.update_entry_flags(&uuid, None, None, None).unwrap();
    let entry = updated
        .root
        .entries
        .iter()
        .find(|e| e.uuid == uuid)
        .unwrap();
    assert_eq!(entry.override_url.as_deref(), Some("https://real.example"));
    assert_eq!(entry.foreground_color.as_deref(), Some("#FF0000"));

    // Empty override/color clear them; quality check is restored.
    let updated = session
        .update_entry_flags(&uuid, Some(String::new()), Some(true), Some(String::new()))
        .unwrap();
    let entry = updated
        .root
        .entries
        .iter()
        .find(|e| e.uuid == uuid)
        .unwrap();
    assert!(entry.override_url.is_none());
    assert!(entry.quality_check);
    assert!(entry.foreground_color.is_none());

    // Save + reopen keeps the flags.
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    let state = reopened.open(&path, "master-password", None).unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert!(entry.override_url.is_none());
    assert!(entry.quality_check);
    assert!(entry.foreground_color.is_none());
}

// -- KeePassRPC full KPRPC config (regex / blocked / accuracy) ----------

fn entry_with_kprpc_config(
    session: &mut VaultSession,
    title: &str,
    primary_url: &str,
    config: serde_json::Value,
) -> String {
    let state = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: title.into(),
            username: "u".into(),
            password: "p".into(),
            url: primary_url.into(),
            notes: "".into(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![CustomField {
                name: KPRPC_JSON.to_owned(),
                value: serde_json::to_string(&config).unwrap(),
                protected: false,
            }],
            attachments: vec![],
        })
        .unwrap();
    state.root.entries[0].uuid.clone()
}

#[test]
fn bridge_matches_regex_match_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "正则站",
        "",
        serde_json::json!({
            "version": 1,
            "regExURLs": ["https://secure[0-9]+\\.example\\.com"]
        }),
    );
    // Regex triggers a match even without a primary URL or host tier hit.
    let logins = session.logins_for("https://secure42.example.com/page", None);
    assert_eq!(logins.len(), 1);
    // A URL the regex does not cover still misses.
    assert!(session
        .logins_for("https://login.example.com", None)
        .is_empty());
}

#[test]
fn bridge_respects_blocked_urls_and_regex_blocked_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "站A",
        "https://example.com",
        serde_json::json!({
            "version": 1,
            "blockedURLs": ["https://blog.example.com"],
            "regExBlockedURLs": ["https://secure.*\\.example\\.com"]
        }),
    );
    // Primary URL itself still matches.
    let logins = session.logins_for("https://example.com/login", None);
    assert_eq!(logins.len(), 1);
    // Standard blocked URL vetoes the match.
    assert!(session
        .logins_for("https://blog.example.com", None)
        .is_empty());
    // Regex blocked URL vetoes the match too.
    assert!(session
        .logins_for("https://secure5.example.com", None)
        .is_empty());
    // Unrelated subdomain (not blocked) still matches via domain tier.
    let logins = session.logins_for("https://app.example.com", None);
    assert_eq!(logins.len(), 1);
}

#[test]
fn rpc_and_autotype_honor_blocked_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let uuid = entry_with_kprpc_config(
        &mut session,
        "站B",
        "https://example.com",
        serde_json::json!({
            "version": 1,
            "blockedURLs": ["https://secret.example.com"]
        }),
    );
    // Primary URL matches at domain tier for both surfaces.
    assert_eq!(
        session
            .find_logins(&["https://example.com".to_owned()], None, None, None)
            .len(),
        1
    );
    // The blocked URL is invisible to RPC find_logins.
    assert!(session
        .find_logins(&["https://secret.example.com".to_owned()], None, None, None)
        .is_empty());
    // Auto-type still finds the entry via its primary host.
    assert_eq!(
        session
            .autotype_match_with_options(
                "Dashboard · example.com",
                &crate::config::AutoTypeMatchingSettings {
                    match_host: true,
                    ..Default::default()
                },
            )
            .unwrap(),
        uuid
    );
}

#[test]
fn domain_accuracy_alt_url_matches_deep_login_path_with_query() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "阿里云",
        "",
        serde_json::json!({
            "version": 1,
            "altURLs": ["https://account.aliyun.com"]
        }),
    );
    // The real Aliyun login page carries a long oauth_callback query on the
    // same host; Domain accuracy must still hit (host equal).
    let logins = session.logins_for(
        "https://account.aliyun.com/login/login.htm?oauth_callback=https%3A%2F%2Faccount-devops.aliyun.com%2Flogin%3Fnext_url%3Dhttp%253A%252F%252Faccount-devops.aliyun.com%252Flogin%253Fnext_url%253Dhttp%25253A%25252F%25252Fcodeup.aliyun.com%25252F%253FnavKey%25253Dmine",
        None,
    );
    assert_eq!(logins.len(), 1);
    // A sibling host (not a subdomain) does not match, mirroring KeePassRPC's
    // host-tier boundary: `login.aliyun.com` is unrelated to `account.aliyun.com`.
    assert!(session
        .logins_for("https://login.aliyun.com/login", None)
        .is_empty());
    // A true subdomain under the configured host still matches at Domain.
    let logins = session.logins_for("https://intl.account.aliyun.com/login", None);
    assert_eq!(logins.len(), 1);
}

#[test]
fn registrable_domain_match_connects_sibling_hosts_when_enabled() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "阿里云",
        "", // primary URL empty; match comes from altURLs
        serde_json::json!({
            "version": 1,
            "altURLs": ["https://account.aliyun.com"]
        }),
    );
    // Strict host mode (config off): sibling hosts never connect.
    assert!(session
        .logins_for(
            "https://passport.aliyun.com/havanaone/login/login.htm",
            None
        )
        .is_empty());
    // Registrable-domain mode (KeePassRPC): both share `aliyun.com`.
    session.match_registrable_domain = true;
    let logins = session.logins_for(
        "https://passport.aliyun.com/havanaone/login/login.htm?lang=zh_CN",
        None,
    );
    assert_eq!(logins.len(), 1);
    // The configured host itself still matches, as in strict mode.
    let logins = session.logins_for("https://account.aliyun.com/login/login.htm", None);
    assert_eq!(logins.len(), 1);
    // RPC find_logins. shares the same mode.
    let found = session.find_logins(
        &["https://passport.aliyun.com/login".to_owned()],
        None,
        None,
        None,
    );
    assert_eq!(found.len(), 1);
}

#[test]
fn registrable_domain_matching_respects_private_and_wildcard_suffix_boundaries() {
    let mut crossings = Vec::new();
    for (stored_host, unrelated_host, sibling_host) in [
        (
            "vault-owner.github.io",
            "other-owner.github.io",
            "login.vault-owner.github.io",
        ),
        (
            "vault-owner.blogspot.com",
            "other-owner.blogspot.com",
            "login.vault-owner.blogspot.com",
        ),
        (
            "vault-owner.azurewebsites.net",
            "other-owner.azurewebsites.net",
            "login.vault-owner.azurewebsites.net",
        ),
        (
            "vault-owner.com.ar",
            "other-owner.com.ar",
            "login.vault-owner.com.ar",
        ),
        (
            "vault-owner.tenant.ck",
            "other-owner.tenant.ck",
            "login.vault-owner.tenant.ck",
        ),
        (
            "vault-owner.tenant.kawasaki.jp",
            "other-owner.tenant.kawasaki.jp",
            "login.vault-owner.tenant.kawasaki.jp",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let stored_url = format!("https://{stored_host}/login");
        entry_with_kprpc_config(
            &mut session,
            "Synthetic PSL vault",
            &stored_url,
            serde_json::json!({"version":1}),
        );
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        session.match_registrable_domain = true;
        let request = format!("https://{unrelated_host}/login");
        let bridge = session.logins_for(&request, None);
        let rpc = session.find_logins(&[request], None, None, None);
        assert!(bridge.iter().all(|login| login.password == "p"));
        assert!(rpc.iter().all(|login| login.password == "p"));
        if !bridge.is_empty() || !rpc.is_empty() {
            crossings.push((stored_host, bridge.len(), rpc.len()));
        }
        let sibling = format!("https://{sibling_host}/login");
        assert_eq!(
            session.logins_for(&sibling, None).len(),
            1,
            "same registrable site must still match"
        );
        assert_eq!(session.find_logins(&[sibling], None, None, None).len(), 1);
    }
    assert!(
        crossings.is_empty(),
        "bridge/RPC crossed registrable boundaries: {crossings:?}"
    );
}

#[test]
fn registrable_domain_matching_honors_public_suffix_exceptions() {
    for (stored, sibling) in [
        ("https://www.ck/login", "https://auth.www.ck/login"),
        (
            "https://city.kawasaki.jp/login",
            "https://auth.city.kawasaki.jp/login",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, _) = create_session(&dir);
        entry_with_kprpc_config(
            &mut session,
            "Synthetic PSL exception",
            stored,
            serde_json::json!({"version":1}),
        );
        session.match_registrable_domain = true;
        assert_eq!(session.logins_for(sibling, None).len(), 1);
        assert_eq!(
            session
                .find_logins(&[sibling.to_owned()], None, None, None)
                .len(),
            1
        );
    }
}

#[test]
fn registrable_domain_matching_keeps_nonregistrable_hosts_distinct() {
    for (stored, unrelated) in [
        (
            "https://github.io/login",
            "https://vault-owner.github.io/login",
        ),
        ("https://co.uk/login", "https://vault-owner.co.uk/login"),
        ("http://localhost/login", "http://another-host/login"),
        (
            "https://vault-owner.invalid/login",
            "https://other-owner.invalid/login",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, _) = create_session(&dir);
        entry_with_kprpc_config(
            &mut session,
            "Synthetic nonregistrable host",
            stored,
            serde_json::json!({"version":1}),
        );
        session.match_registrable_domain = true;
        assert_eq!(session.logins_for(stored, None).len(), 1);
        assert!(session.logins_for(unrelated, None).is_empty());
        assert!(session
            .find_logins(&[unrelated.to_owned()], None, None, None)
            .is_empty());
    }
}

#[test]
fn match_accuracy_exact_blocks_subdomains() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "精确站",
        "https://example.com/login",
        serde_json::json!({
            "version": 1,
            "blockHostnameOnlyMatch": true
        }),
    );
    // Exact URL matches.
    let logins = session.logins_for("https://example.com/login", None);
    assert_eq!(logins.len(), 1);
    // Same host but a different path no longer matches under Exact.
    assert!(session
        .logins_for("https://example.com/dashboard", None)
        .is_empty());
    // A subdomain misses as well.
    assert!(session
        .logins_for("https://sub.example.com/login", None)
        .is_empty());
}

#[test]
fn exact_matching_preserves_complete_url_identity() {
    let stored = "https://bank.example/Login?tenant=one#form";
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "Synthetic complete URL",
        stored,
        serde_json::json!({"version": 1, "blockHostnameOnlyMatch": true}),
    );
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let mut unexpected = Vec::new();
    for registrable in [false, true] {
        session.match_registrable_domain = registrable;
        assert_eq!(session.logins_for(stored, None).len(), 1);
        assert_eq!(
            session
                .logins_for("https://unrelated.test", Some(stored))
                .len(),
            1
        );
        assert_eq!(
            session
                .find_logins(&[stored.to_owned()], None, None, None)
                .len(),
            1
        );
        for (case, request) in [
            ("scheme", "http://bank.example/Login?tenant=one#form"),
            ("path case", "https://bank.example/login?tenant=one#form"),
            ("query", "https://bank.example/Login?tenant=two#form"),
            ("fragment", "https://bank.example/Login?tenant=one#other"),
            ("missing query", "https://bank.example/Login"),
        ] {
            let bridge = session.logins_for(request, None).len();
            let rpc = session
                .find_logins(&[request.to_owned()], None, None, None)
                .len();
            if bridge != 0 || rpc != 0 {
                unexpected.push((registrable, case, bridge, rpc));
            }
            assert!(session
                .logins_for("https://unrelated.test", Some(request))
                .is_empty());
        }
    }
    assert!(
        unexpected.is_empty(),
        "Exact URL policy was weakened: {unexpected:?}"
    );
}

#[test]
fn hostname_matching_preserves_explicit_port_boundaries() {
    let mut unexpected = Vec::new();
    for (case, stored, same_authority, other_authority) in [
        (
            "nondefault",
            "https://bank.example:8443/login",
            "https://bank.example:8443/other",
            "https://bank.example:8444/login",
        ),
        (
            "explicit default",
            "https://bank.example:443/login",
            "https://bank.example:443/other",
            "https://bank.example/login",
        ),
        (
            "omitted",
            "https://bank.example/login",
            "http://bank.example/other",
            "https://bank.example:443/login",
        ),
        (
            "ipv6",
            "http://[2001:db8::1]:8443/login",
            "http://[2001:db8::1]:8443/other",
            "http://[2001:db8::1]:8444/login",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        entry_with_kprpc_config(
            &mut session,
            "Synthetic port boundary",
            stored,
            serde_json::json!({"version": 1, "blockDomainOnlyMatch": true}),
        );
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        for registrable in [false, true] {
            session.match_registrable_domain = registrable;
            assert_eq!(session.logins_for(same_authority, None).len(), 1);
            assert_eq!(
                session
                    .find_logins(&[same_authority.to_owned()], None, None, None)
                    .len(),
                1
            );
            let bridge = session.logins_for(other_authority, None).len();
            let rpc = session
                .find_logins(&[other_authority.to_owned()], None, None, None)
                .len();
            if bridge != 0 || rpc != 0 {
                unexpected.push((case, registrable, bridge, rpc));
            }
        }
    }
    assert!(
        unexpected.is_empty(),
        "Hostname port policy was weakened: {unexpected:?}"
    );
}

#[test]
fn hostname_suggested_authorities_match_original_urls_after_reopen() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/url-authorities.json")).unwrap();
    for case in cases
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["host"].is_string())
    {
        let host = case["host"].as_str().unwrap();
        let host = if host.contains(':') {
            format!("[{host}]")
        } else {
            host.to_owned()
        };
        let suggestion = match case["port"].as_u64() {
            Some(port) => format!("{host}:{port}"),
            None => host,
        };
        let original = case["input"].as_str().unwrap().trim();
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        entry_with_kprpc_config(
            &mut session,
            "Synthetic suggested rule",
            "",
            serde_json::json!({"version": 1, "blockDomainOnlyMatch": true, "altURLs": [suggestion]}),
        );
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        for registrable in [false, true] {
            session.match_registrable_domain = registrable;
            assert_eq!(session.logins_for(original, None).len(), 1);
            assert_eq!(
                session
                    .find_logins(&[original.to_owned()], None, None, None)
                    .len(),
                1
            );
            assert!(session
                .logins_for("https://different-authority.test:8443", None)
                .is_empty());
        }
    }
}

#[test]
fn domain_matching_keeps_explicitly_loose_port_scope() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "Synthetic Domain scope",
        "https://bank.example:8443/Login",
        serde_json::json!({"version": 1}),
    );
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    for registrable in [false, true] {
        session.match_registrable_domain = registrable;
        for request in [
            "https://bank.example:8444/other",
            "http://bank.example/other",
        ] {
            assert_eq!(session.logins_for(request, None).len(), 1);
            assert_eq!(
                session
                    .find_logins(&[request.to_owned()], None, None, None)
                    .len(),
                1
            );
        }
    }
}

#[test]
fn browser_matching_does_not_trust_userinfo_as_destination() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "Synthetic authority boundary",
        "https://bank.example/login",
        serde_json::json!({"version": 1}),
    );
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let mut unexpected = Vec::new();
    for registrable in [false, true] {
        session.match_registrable_domain = registrable;
        for request in [
            "https://bank.example:443@unrelated.test/login",
            "https://bank.example:invalid/login",
            "https://bank.example\n.unrelated.test/login",
        ] {
            let bridge_count = session.logins_for(request, None).len();
            let rpc_count = session
                .find_logins(&[request.to_owned()], None, None, None)
                .len();
            if bridge_count != 0 || rpc_count != 0 {
                unexpected.push((registrable, bridge_count, rpc_count));
            }
        }
    }
    assert!(
        unexpected.is_empty(),
        "authority boundary crossings: {unexpected:?}"
    );
    for registrable in [false, true] {
        session.match_registrable_domain = registrable;
        let request = "https://name:password@bank.example/login";
        assert_eq!(session.logins_for(request, None).len(), 1);
        assert_eq!(
            session
                .find_logins(&[request.to_owned()], None, None, None)
                .len(),
            1
        );
    }
}

#[test]
fn browser_matching_canonicalizes_idna_and_ip_authorities() {
    for (stored, same_host, other_host) in [
        (
            "https://bücher.example/login",
            "https://xn--bcher-kva.example/login",
            "https://other.example/login",
        ),
        (
            "http://[2001:0db8::1]:8080/login",
            "http://[2001:db8::1]:8080/login",
            "http://[2001:db8::2]:8080/login",
        ),
        (
            "bank.example:8080/login",
            "//BANK.example:8080/login",
            "//other.example:8080/login",
        ),
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        entry_with_kprpc_config(
            &mut session,
            "Synthetic canonical host",
            stored,
            serde_json::json!({"version": 1}),
        );
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        for registrable in [false, true] {
            session.match_registrable_domain = registrable;
            assert_eq!(session.logins_for(same_host, None).len(), 1);
            assert_eq!(
                session
                    .find_logins(&[same_host.to_owned()], None, None, None)
                    .len(),
                1
            );
            assert!(session.logins_for(other_host, None).is_empty());
            assert!(session
                .find_logins(&[other_host.to_owned()], None, None, None)
                .is_empty());
        }
    }
}

#[test]
fn malformed_kprpc_config_degrades_to_domain_accuracy() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "回退站",
        "https://example.com",
        serde_json::json!({}),
    );
    // No flags → Domain accuracy; the primary URL is the only match source.
    let logins = session.logins_for("https://sub.example.com", None);
    assert_eq!(logins.len(), 1);
}

// -- KeePassRPC write path (AddLogin/UpdateLogin) ----------------------

fn rpc_login_write(title: &str, username: &str, password: &str, urls: &[&str]) -> RpcLoginWrite {
    use crate::rpc::RpcFieldWrite;
    RpcLoginWrite {
        title: title.to_owned(),
        urls: urls.iter().map(|u| u.to_string()).collect(),
        http_realm: String::new(),
        icon_image_data: String::new(),
        form_field_list: vec![
            RpcFieldWrite {
                id: "u".to_owned(),
                name: "user".to_owned(),
                display_name: "KeePass username".to_owned(),
                field_type: "FFTusername".to_owned(),
                value: username.to_owned(),
                page: 0,
            },
            RpcFieldWrite {
                id: "p".to_owned(),
                name: "pass".to_owned(),
                display_name: "KeePass password".to_owned(),
                field_type: "FFTpassword".to_owned(),
                value: password.to_owned(),
                page: 0,
            },
            RpcFieldWrite {
                id: "n".to_owned(),
                name: "note".to_owned(),
                display_name: "Custom note".to_owned(),
                field_type: "FFTtext".to_owned(),
                value: "hello".to_owned(),
                page: 0,
            },
        ],
    }
}

#[test]
fn rpc_add_login_creates_entry_with_fields_and_urls() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let login = rpc_login_write("站点", "alice", "pw-1", &["https://rpc.example.com/login"]);
    let created = session.add_login(&login, "").unwrap();
    assert!(!created.uuid.is_empty());
    assert_eq!(created.title, "站点");
    assert_eq!(created.username, "alice");
    assert_eq!(created.password, "pw-1");
    assert_eq!(
        created.urls,
        vec!["https://rpc.example.com/login".to_owned()]
    );
    assert_eq!(created.parent_group.title, "Root");
    assert_eq!(created.parent_group.path, "Root");

    // Username/password land in the standard fields, the extra form field
    // becomes a custom string, and FindLogins sees the new entry.
    let state = session.state().unwrap().unwrap();
    let entry = &state.root.entries[0];
    assert_eq!(entry.username, "alice");
    assert_eq!(entry.url, "https://rpc.example.com/login");
    assert!(entry
        .custom_fields
        .iter()
        .any(|f| f.name == "Custom note" && f.value == "hello"));

    let by_url = session.find_logins(
        &["https://rpc.example.com/dashboard".to_owned()],
        None,
        None,
        None,
    );
    assert_eq!(by_url.len(), 1);
    assert_eq!(by_url[0].uuid, created.uuid);
}

#[test]
fn rpc_add_login_lands_in_specified_group_and_skips_recycle_bin_parent() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let state = session
        .add_group(&GroupInput {
            parent_uuid: None,
            name: "Internet".to_owned(),
            icon: None,
        })
        .unwrap();
    let group_uuid = state.root.children[0].uuid.clone();

    let login = rpc_login_write("站点", "bob", "pw", &["https://grp.example.com"]);
    let created = session.add_login(&login, &group_uuid).unwrap();
    assert_eq!(created.parent_group.uuid, group_uuid);

    let state = session.state().unwrap().unwrap();
    let group = &state.root.children[0];
    assert_eq!(group.entries.len(), 1);
    assert_eq!(group.entries[0].title, "站点");

    // Unknown or invalid parent uuid falls back to the root group.
    let created = session
        .add_login(&login, "00000000-0000-0000-0000-000000000000")
        .unwrap();
    assert_eq!(created.parent_group.title, "Root");
    assert_eq!(created.parent_group.path, "Root");
}

#[test]
fn rpc_update_login_merges_urls_and_snapshots_history() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);

    let login = rpc_login_write("站点", "alice", "pw-1", &["https://old.example.com"]);
    let created = session.add_login(&login, "").unwrap();

    // Mode 1: old URL kept, new one promoted to primary.
    let update = rpc_login_write("站点", "alice", "pw-2", &["https://new.example.com"]);
    let updated = session.update_login(&update, &created.uuid, 1).unwrap();
    assert_eq!(updated.username, "alice");
    assert_eq!(updated.password, "pw-2");
    assert_eq!(
        updated.urls,
        vec![
            "https://new.example.com".to_owned(),
            "https://old.example.com".to_owned(),
        ]
    );

    // The pre-edit state was snapshotted into the entry history (the
    // plugin's `CreateBackup`): old password is recoverable.
    let id = parse_entry_id(&created.uuid).unwrap();
    let entry = session.db.as_ref().unwrap().entry(id).unwrap();
    let historical = entry.historical(0).unwrap();
    assert_eq!(historical.get_password(), Some("pw-1"));
    assert_eq!(historical.get_url(), Some("https://old.example.com"));

    // Mode 5 replaces the whole list.
    let updated = session.update_login(&update, &created.uuid, 5).unwrap();
    assert_eq!(updated.urls, vec!["https://new.example.com".to_owned()]);
}

#[test]
fn rpc_update_login_rejects_unknown_uuid_recycle_bin_and_locked() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let root = ROOT_GROUP_UUID.to_owned();
    let state = session
        .add_entry(&entry_input(
            &root,
            "Bin",
            "u",
            "p",
            "https://bin.example.com",
        ))
        .unwrap();
    let bin_uuid = state.root.entries[0].uuid.clone();

    let login = rpc_login_write("Bin", "u", "p2", &["https://other.example.com"]);

    // Unknown entry uuid → EntryNotFound.
    assert_eq!(
        session.update_login(&login, "00000000-0000-0000-0000-000000000000", 5),
        Err(RpcError::EntryNotFound)
    );

    // Entries moved to the recycle bin are rejected.
    session.delete_entry(&bin_uuid).unwrap();
    assert_eq!(
        session.update_login(&login, &bin_uuid, 5),
        Err(RpcError::InRecycleBin)
    );

    // A locked vault rejects both write methods.
    session.close();
    assert_eq!(session.add_login(&login, ""), Err(RpcError::Locked));
    assert_eq!(
        session.update_login(&login, &bin_uuid, 5),
        Err(RpcError::Locked)
    );
}

#[test]
fn rpc_write_prepare_does_not_mutate_live_session_before_persist() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let before = session.require_db().unwrap().root().entries().count();
    let login = rpc_login_write("Atomic", "u", "p", &["https://atomic.example"]);

    let _job = session
        .prepare_rpc_write(crate::rpc::RpcWriteRequest::Add {
            login,
            parent_uuid: String::new(),
        })
        .unwrap();

    assert_eq!(
        session.require_db().unwrap().root().entries().count(),
        before
    );
    assert!(!session.state().unwrap().unwrap().dirty);
}

#[test]
fn rpc_write_persist_failure_leaves_live_session_unchanged() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let before = session.state().unwrap().unwrap();
    let login = rpc_login_write("Atomic", "u", "p", &["https://atomic.example"]);
    let job = session
        .prepare_rpc_write(crate::rpc::RpcWriteRequest::Add {
            login,
            parent_uuid: String::new(),
        })
        .unwrap();

    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir_all(dir.path()).unwrap();
    let error = match persist_rpc_write(job) {
        Ok(_) => panic!("persist unexpectedly succeeded"),
        Err(error) => error,
    };
    assert!(error.contains("写入数据库失败"), "{error}");

    let after = session.state().unwrap().unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.dirty, before.dirty);
    assert_eq!(after.root.entries.len(), before.root.entries.len());
}

#[test]
fn rpc_write_completion_replays_on_concurrent_edit_without_overwriting_it() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let login = rpc_login_write("RPC", "rpc-user", "rpc-pass", &["https://rpc.example"]);
    let job = session
        .prepare_rpc_write(crate::rpc::RpcWriteRequest::Add {
            login,
            parent_uuid: String::new(),
        })
        .unwrap();
    let persisted = persist_rpc_write(job).unwrap();

    session
        .add_entry(&entry_input(
            ROOT_GROUP_UUID,
            "ConcurrentUI",
            "ui-user",
            "ui-pass",
            "https://ui.example",
        ))
        .unwrap();
    let (created, _) = session.complete_rpc_write(persisted).unwrap();
    let state = session.state().unwrap().unwrap();
    assert!(state.dirty);
    assert!(state.root.entries.iter().any(|entry| entry.title == "RPC"));
    assert!(state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentUI"));
    assert_eq!(created.username, "rpc-user");

    // The first persisted snapshot is durable without the concurrent UI edit;
    // the retained dirty state writes both on the next normal save.
    let mut first = VaultSession::default();
    first.open(&path, "master-password", None).unwrap();
    let first_state = first.state().unwrap().unwrap();
    assert!(first_state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "RPC"));
    assert!(!first_state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentUI"));
    drop(first);
    session.save().unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    let final_state = reopened.state().unwrap().unwrap();
    assert!(final_state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "RPC"));
    assert!(final_state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "ConcurrentUI"));
}

#[test]
fn rpc_update_completion_wins_same_entry_fields_and_preserves_ui_history() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let created = session
        .add_login(
            &rpc_login_write(
                "Initial",
                "initial-user",
                "initial-pass",
                &["https://initial"],
            ),
            "",
        )
        .unwrap();
    let job = session
        .prepare_rpc_write(crate::rpc::RpcWriteRequest::Update {
            login: rpc_login_write("RPC-final", "rpc-user", "rpc-pass", &["https://rpc-final"]),
            old_uuid: created.uuid.clone(),
            url_merge_mode: 5,
        })
        .unwrap();
    let persisted = persist_rpc_write(job).unwrap();

    session
        .update_entry(
            &created.uuid,
            &entry_input(
                ROOT_GROUP_UUID,
                "UI-intermediate",
                "ui-user",
                "ui-pass",
                "https://ui-intermediate",
            ),
        )
        .unwrap();
    let (completed, _) = session.complete_rpc_write(persisted).unwrap();

    assert_eq!(completed.title, "RPC-final");
    assert_eq!(completed.username, "rpc-user");
    assert_eq!(completed.password, "rpc-pass");
    assert_eq!(completed.urls, vec!["https://rpc-final".to_owned()]);
    assert!(session.state().unwrap().unwrap().dirty);

    let id = parse_entry_id(&created.uuid).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    let history = entry.history.as_ref().unwrap();
    assert!(history.get_entries().iter().any(|item| {
        item.get_title() == Some("UI-intermediate")
            && item.get_username() == Some("ui-user")
            && item.get_password() == Some("ui-pass")
    }));
}

#[test]
fn rpc_update_completion_reports_persisted_success_after_concurrent_delete() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session
        .add_login(
            &rpc_login_write(
                "Initial",
                "initial-user",
                "initial-pass",
                &["https://initial"],
            ),
            "",
        )
        .unwrap();
    let job = session
        .prepare_rpc_write(crate::rpc::RpcWriteRequest::Update {
            login: rpc_login_write("RPC-final", "rpc-user", "rpc-pass", &["https://rpc-final"]),
            old_uuid: created.uuid.clone(),
            url_merge_mode: 5,
        })
        .unwrap();
    let persisted = persist_rpc_write(job).unwrap();

    session.delete_entry(&created.uuid).unwrap();
    let (completed, _) = session.complete_rpc_write(persisted).unwrap();
    assert_eq!(completed.title, "RPC-final");
    assert_eq!(completed.password, "rpc-pass");
    assert!(session.state().unwrap().unwrap().dirty);
    assert!(session
        .state()
        .unwrap()
        .unwrap()
        .root
        .entries
        .iter()
        .all(|entry| entry.uuid != created.uuid));

    let mut durable = VaultSession::default();
    durable.open(&path, "master-password", None).unwrap();
    let persisted_login = durable
        .find_logins(&[], Some(&created.uuid), None, None)
        .pop()
        .unwrap();
    assert_eq!(persisted_login.title, "RPC-final");
    assert_eq!(persisted_login.password, "rpc-pass");
}

// -----------------------------------------------------------------------
// 官方同步·条目级合并: merge_databases (pure) + VaultSession::merge_remote
// -----------------------------------------------------------------------

use super::merge::merge_databases;
use chrono::NaiveDateTime;
use keepass::db::EntryId;

fn merge_ts(minutes: i64) -> NaiveDateTime {
    NaiveDateTime::parse_from_str("2026-08-01T00:00:00", "%Y-%m-%dT%H:%M:%S").unwrap()
        + chrono::Duration::minutes(minutes)
}

/// Pin every timestamp of an entry to the synthetic timeline so the real
/// "now" that `Times::new()` stamps (creation, last access, location change)
/// cannot leak into merge comparisons.
fn pin_times(db: &mut Database, id: EntryId, modified_at: NaiveDateTime) {
    let mut entry = db.entry_mut(id).unwrap();
    entry.times.creation = Some(merge_ts(0));
    entry.times.last_access = Some(merge_ts(0));
    entry.times.last_modification = Some(modified_at);
    entry.times.location_changed = None;
}

/// Shared base database: one entry "v1" under the root, modified at t10.
/// Both merge sides are clones of this base (same vault lineage).
fn merge_base_db() -> (Database, EntryId) {
    let mut db = Database::new();
    let entry_id = {
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.set_unprotected("Title", "v1");
        entry.set_unprotected("UserName", "alice");
        entry.id()
    };
    pin_times(&mut db, entry_id, merge_ts(10));
    (db, entry_id)
}

fn add_titled_entry(db: &mut Database, title: &str, at: NaiveDateTime) -> EntryId {
    let id = {
        let mut root = db.root_mut();
        let mut entry = root.add_entry();
        entry.set_unprotected("Title", title);
        entry.id()
    };
    pin_times(db, id, at);
    id
}

/// Edit an entry's title through the history-tracking wrapper, then pin the
/// modification time (the tracking wrapper stamps `now`, which tests cannot
/// order against).
fn edit_title(db: &mut Database, id: EntryId, title: &str, at: NaiveDateTime) {
    {
        let mut entry = db.entry_mut(id).unwrap();
        entry.edit_tracking(|tracked| {
            tracked.as_mut().set_unprotected("Title", title);
        });
    }
    db.entry_mut(id).unwrap().times.last_modification = Some(at);
}

/// Move an entry to the recycle bin exactly like `delete_entries` does
/// (move + LocationChanged stamp).
fn bin_entry(db: &mut Database, id: EntryId, bin_id: keepass::db::GroupId, at: NaiveDateTime) {
    let mut entry = db.entry_mut(id).unwrap();
    entry.move_to(bin_id).unwrap();
    entry.times.location_changed = Some(at);
}

fn add_bin(db: &mut Database) -> keepass::db::GroupId {
    let bin_id = {
        let mut root = db.root_mut();
        let mut bin = root.add_group();
        bin.name = "回收站".to_owned();
        bin.id()
    };
    db.meta.recyclebin_uuid = Some(bin_id.uuid());
    bin_id
}

fn history_titles(entry: &keepass::db::EntryRef<'_>) -> Vec<String> {
    let mut titles = Vec::new();
    let mut index = 0;
    while let Some(historical) = entry.historical(index) {
        titles.push(historical.get_title().unwrap_or("").to_owned());
        index += 1;
    }
    titles
}

/// 同改 (remote newer): the newer remote edit wins and the losing local
/// edit is preserved in the entry history.
#[test]
fn merge_attachment_new_entry_sharing_deleted_local_payload_keeps_bytes() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic old owner", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "shared.txt".into(),
        data: Some(BASE64.encode(b"shared-owner-bytes")),
    }];
    let state = session.add_entry(&input).unwrap();
    let old_id = super::helpers::parse_entry_id(&state.root.entries[0].uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), old_id, merge_ts(10));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let base = session.require_db().unwrap().clone();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(old_id)
        .unwrap()
        .remove();
    session
        .require_db_mut()
        .unwrap()
        .deleted_objects
        .insert(old_id.uuid(), Some(merge_ts(20)));
    input.title = "Synthetic new owner".into();
    let state = session.add_entry(&input).unwrap();
    let id = super::helpers::parse_entry_id(&state.root.entries[0].uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(30));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    for (local, remote) in [
        (&base, session.require_db().unwrap()),
        (session.require_db().unwrap(), &base),
    ] {
        let merged = merge_databases(local, remote).unwrap();
        assert!(merged.entry(old_id).is_none());
        assert!(
            merged
                .entry(id)
                .unwrap()
                .attachment_by_name("shared.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"shared-owner-bytes"
        );
        let path = dir.path().join("shared-owner-merged.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        assert!(
            reopened
                .attachment_data(&id.uuid().to_string(), "shared.txt")
                .unwrap()
                == b"shared-owner-bytes"
        );
    }
}

#[test]
fn merge_attachment_branched_histories_keep_payloads_and_protection() {
    let dir = TempDir::new().unwrap();
    let (mut left, left_path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic base", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "same.txt".into(),
        data: Some(BASE64.encode(b"base-bytes")),
    }];
    let state = left.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = super::helpers::parse_entry_id(&uuid).unwrap();
    pin_times(left.require_db_mut().unwrap(), id, merge_ts(10));
    left.save().unwrap();
    left.close();
    left.open(&left_path, "master-password", None).unwrap();
    let right_path = dir.path().join("branch-right.kdbx");
    std::fs::copy(&left_path, &right_path).unwrap();
    let mut right = VaultSession::default();
    right.open(&right_path, "master-password", None).unwrap();
    for (session, path, title, bytes, time, protected) in [
        (
            &mut left,
            &left_path,
            "Synthetic local",
            b"local-version".as_slice(),
            20,
            false,
        ),
        (
            &mut right,
            &right_path,
            "Synthetic remote",
            b"remote-version".as_slice(),
            30,
            true,
        ),
    ] {
        input.title = title.into();
        input.attachments[0].data = Some(BASE64.encode(bytes));
        input.attachments.truncate(1);
        if protected {
            input.attachments.push(AttachmentInput {
                name: "empty.txt".into(),
                data: Some(String::new()),
            });
        }
        session.update_entry(&uuid, &input).unwrap();
        if !protected {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .attachment_by_name_mut("same.txt")
                .unwrap()
                .data = keepass::db::Value::unprotected(bytes.to_vec());
        }
        if protected {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .attachment_by_name_mut("empty.txt")
                .unwrap()
                .data = keepass::db::Value::unprotected(Vec::new());
        }
        pin_times(session.require_db_mut().unwrap(), id, merge_ts(time));
        session.save().unwrap();
        session.close();
        session.open(path, "master-password", None).unwrap();
    }
    for (local, remote) in [
        (left.require_db().unwrap(), right.require_db().unwrap()),
        (right.require_db().unwrap(), left.require_db().unwrap()),
    ] {
        let merged = merge_databases(local, remote).unwrap();
        let entry = merged.entry(id).unwrap();
        assert!(
            entry
                .attachment_by_name("same.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"remote-version"
        );
        assert!(entry.attachment_by_name("same.txt").unwrap().is_protected());
        assert!(entry
            .attachment_by_name("empty.txt")
            .unwrap()
            .get()
            .is_empty());
        assert!(!entry
            .attachment_by_name("empty.txt")
            .unwrap()
            .is_protected());
        let history = entry.history.as_ref().unwrap();
        assert_eq!(history.get_entries().len(), 2);
        let local_index = history
            .get_entries()
            .iter()
            .position(|e| e.get_title() == Some("Synthetic local"))
            .unwrap();
        let historical = entry.historical(local_index).unwrap();
        assert!(
            historical
                .attachment_by_name("same.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"local-version"
        );
        assert!(!historical
            .attachment_by_name("same.txt")
            .unwrap()
            .is_protected());
        let path = dir.path().join("branched-merged.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        reopened
            .restore_history_fixture(&uuid, local_index)
            .unwrap();
        assert!(reopened.attachment_data(&uuid, "same.txt").unwrap() == b"local-version");
        reopened.save().unwrap();
        reopened.close();
        reopened.open(&path, "synthetic-only", None).unwrap();
        assert!(!reopened
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .attachment_by_name("same.txt")
            .unwrap()
            .is_protected());
    }
}

#[test]
fn merge_attachment_source_removal_keeps_only_historical_bytes() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic remove", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "removed.txt".into(),
        data: Some(BASE64.encode(b"retained-history")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = super::helpers::parse_entry_id(&uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(10));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let base = session.require_db().unwrap().clone();
    input.attachments.clear();
    session.update_entry(&uuid, &input).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    for (local, remote) in [
        (&base, session.require_db().unwrap()),
        (session.require_db().unwrap(), &base),
    ] {
        let merged = merge_databases(local, remote).unwrap();
        let entry = merged.entry(id).unwrap();
        assert!(entry.attachment_by_name("removed.txt").is_none());
        assert!(
            entry
                .historical(0)
                .unwrap()
                .attachment_by_name("removed.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"retained-history"
        );
        let path = dir.path().join("removed-merged.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        assert!(reopened.attachment_data(&uuid, "removed.txt").is_err());
        reopened.restore_history_fixture(&uuid, 0).unwrap();
        assert!(reopened.attachment_data(&uuid, "removed.txt").unwrap() == b"retained-history");
    }
}

#[test]
fn merge_attachment_unchanged_payload_survives_header_renumbering() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic spare", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "same.txt".into(),
        data: Some(BASE64.encode(b"spare")),
    }];
    let state = session.add_entry(&input).unwrap();
    let spare = super::helpers::parse_entry_id(&state.root.entries[0].uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), spare, merge_ts(10));
    input.title = "Synthetic unchanged".into();
    input.attachments[0].data = Some(BASE64.encode(b"unchanged"));
    let state = session.add_entry(&input).unwrap();
    let id = super::helpers::parse_entry_id(&state.root.entries[1].uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(10));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let base = session.require_db().unwrap().clone();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(spare)
        .unwrap()
        .remove();
    session
        .require_db_mut()
        .unwrap()
        .deleted_objects
        .insert(spare.uuid(), Some(merge_ts(30)));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    for (local, remote) in [
        (&base, session.require_db().unwrap()),
        (session.require_db().unwrap(), &base),
    ] {
        let merged = merge_databases(local, remote).unwrap();
        assert!(merged.entry(spare).is_none());
        assert!(
            merged
                .entry(id)
                .unwrap()
                .attachment_by_name("same.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"unchanged"
        );
        assert_eq!(
            merged.entry(id).unwrap().times.last_modification,
            Some(merge_ts(10))
        );
    }
}

#[test]
fn merge_attachment_colliding_new_entry_ids_keep_both_payloads() {
    let dir = TempDir::new().unwrap();
    let (mut left, left_path) = create_session(&dir);
    left.close();
    left.open(&left_path, "master-password", None).unwrap();
    let right_path = dir.path().join("right.kdbx");
    std::fs::copy(&left_path, &right_path).unwrap();
    let mut right = VaultSession::default();
    right.open(&right_path, "master-password", None).unwrap();
    let mut expected = Vec::new();
    for (session, path, title, bytes) in [
        (
            &mut left,
            &left_path,
            "Synthetic local",
            b"local-unique".as_slice(),
        ),
        (
            &mut right,
            &right_path,
            "Synthetic remote",
            b"remote-unique".as_slice(),
        ),
    ] {
        let mut input = entry_input(ROOT_GROUP_UUID, title, "", "", "");
        input.attachments = vec![AttachmentInput {
            name: "same.txt".into(),
            data: Some(BASE64.encode(bytes)),
        }];
        let state = session.add_entry(&input).unwrap();
        let uuid = state.root.entries[0].uuid.clone();
        expected.push((super::helpers::parse_entry_id(&uuid).unwrap(), bytes));
        session.save().unwrap();
        session.close();
        session.open(path, "master-password", None).unwrap();
    }
    for (local, remote) in [
        (left.require_db().unwrap(), right.require_db().unwrap()),
        (right.require_db().unwrap(), left.require_db().unwrap()),
    ] {
        let merged = merge_databases(local, remote).unwrap();
        for (id, bytes) in &expected {
            assert!(
                merged
                    .entry(*id)
                    .unwrap()
                    .attachment_by_name("same.txt")
                    .unwrap()
                    .get()
                    .as_slice()
                    == *bytes,
                "independent payloads with colliding binary ids must survive"
            );
        }
        let path = dir.path().join("collision-merged.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        for (id, bytes) in &expected {
            assert!(
                reopened
                    .attachment_data(&id.uuid().to_string(), "same.txt")
                    .unwrap()
                    .as_slice()
                    == *bytes
            );
        }
    }
}

#[test]
fn merge_attachment_bin_preserves_historical_payloads_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic bin history", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "version.txt".into(),
        data: Some(BASE64.encode(b"bin-old")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = super::helpers::parse_entry_id(&uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(10));
    input.attachments[0].data = Some(BASE64.encode(b"bin-current"));
    session.update_entry(&uuid, &input).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let remote = session.require_db().unwrap().clone();
    session.delete_entry(&uuid).unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let merged = merge_databases(session.require_db().unwrap(), &remote).unwrap();
    let entry = merged.entry(id).unwrap();
    assert!(
        entry
            .attachment_by_name("version.txt")
            .unwrap()
            .get()
            .as_slice()
            == b"bin-current"
    );
    assert!(
        entry
            .historical(0)
            .unwrap()
            .attachment_by_name("version.txt")
            .unwrap()
            .get()
            .as_slice()
            == b"bin-old",
        "local bin history must retain original payload"
    );
    let path = dir.path().join("bin-merged.kdbx");
    save_database(
        &merged,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "synthetic-only", None).unwrap();
    reopened.restore_entry(&uuid).unwrap();
    reopened.restore_history_fixture(&uuid, 0).unwrap();
    assert!(reopened.attachment_data(&uuid, "version.txt").unwrap() == b"bin-old");
}

#[test]
fn merge_attachment_updated_source_retains_current_and_history_bytes() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic merge attachment", "", "", "");
    input.attachments = vec![
        AttachmentInput {
            name: "shared.txt".into(),
            data: Some(BASE64.encode(b"synthetic-old")),
        },
        AttachmentInput {
            name: "old-only.txt".into(),
            data: Some(BASE64.encode(b"old-only")),
        },
    ];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = super::helpers::parse_entry_id(&uuid).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(10));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let baseline = session.require_db().unwrap().clone();
    input.attachments = vec![
        AttachmentInput {
            name: "shared.txt".into(),
            data: Some(BASE64.encode(b"synthetic-new")),
        },
        AttachmentInput {
            name: "new-only.txt".into(),
            data: Some(BASE64.encode(b"new-only")),
        },
    ];
    session.update_entry(&uuid, &input).unwrap();
    pin_times(session.require_db_mut().unwrap(), id, merge_ts(20));
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let source = session.require_db().unwrap();
    for (local, remote) in [(&baseline, source), (source, &baseline)] {
        let merged = merge_databases(local, remote).unwrap();
        let entry = merged.entry(id).unwrap();
        assert!(
            entry
                .attachment_by_name("shared.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic-new",
            "merged current must use winning attachment bytes"
        );
        assert!(entry.attachment_by_name("new-only.txt").is_some());
        assert!(entry.attachment_by_name("old-only.txt").is_none());
        let history = entry.historical(0).unwrap();
        assert!(
            history
                .attachment_by_name("shared.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic-old"
        );
        let merged_path = dir.path().join("attachment-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        assert!(reopened.attachment_data(&uuid, "shared.txt").unwrap() == b"synthetic-new");
        reopened.restore_history_fixture(&uuid, 0).unwrap();
        assert!(reopened.attachment_data(&uuid, "shared.txt").unwrap() == b"synthetic-old");
    }
}

#[test]
fn merge_attachment_created_source_retains_new_payload_after_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let baseline = session.require_db().unwrap().clone();
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic new attachment", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "new.txt".into(),
        data: Some(BASE64.encode(b"synthetic-created")),
    }];
    let state = session.add_entry(&input).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    let id = super::helpers::parse_entry_id(&uuid).unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let source = session.require_db().unwrap();
    let merged = merge_databases(&baseline, source).unwrap();
    let entry = merged.entry(id).unwrap();
    assert!(
        entry.attachment_by_name("new.txt").is_some(),
        "new entry must resolve its source attachment"
    );
    assert!(
        entry
            .attachment_by_name("new.txt")
            .unwrap()
            .get()
            .as_slice()
            == b"synthetic-created"
    );
    let merged_path = dir.path().join("created-merged.kdbx");
    save_database(
        &merged,
        &merged_path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut reopened = VaultSession::default();
    reopened.open(&merged_path, "synthetic-only", None).unwrap();
    assert!(reopened.attachment_data(&uuid, "new.txt").unwrap() == b"synthetic-created");
}

#[test]
fn merge_databases_remote_newer_edit_wins_and_preserves_local_history() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    edit_title(&mut local, entry_id, "v1-local", merge_ts(20));
    edit_title(&mut remote, entry_id, "v1-remote", merge_ts(30));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged.entry(entry_id).unwrap();
    assert_eq!(entry.get_title(), Some("v1-remote"));
    let titles = history_titles(&entry);
    assert!(
        titles.contains(&"v1".to_owned()),
        "shared base must stay in history: {titles:?}"
    );
    assert!(
        titles.contains(&"v1-local".to_owned()),
        "losing local edit must land in history: {titles:?}"
    );
}

/// 同改 (local newer): the local edit wins and the remote edit is preserved
/// in the entry history.
#[test]
fn merge_databases_local_newer_edit_wins_and_preserves_remote_history() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    edit_title(&mut local, entry_id, "v1-local", merge_ts(40));
    edit_title(&mut remote, entry_id, "v1-remote", merge_ts(30));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged.entry(entry_id).unwrap();
    assert_eq!(entry.get_title(), Some("v1-local"));
    let titles = history_titles(&entry);
    assert!(
        titles.contains(&"v1-remote".to_owned()),
        "losing remote edit must land in history: {titles:?}"
    );
}

#[test]
fn merge_databases_recycle_bin_reconstruction_keeps_preserved_xml() {
    let xml = r#"<KeePassFile>
        <Meta>
            <Generator>Synthetic</Generator>
            <RecycleBinUUID>BwcHBwcHBwcHBwcHBwcHBw==</RecycleBinUUID>
        </Meta>
        <Root>
            <Group>
                <UUID>AAAAAAAAAAAAAAAAAAAAAA==</UUID>
                <Name>Synthetic root</Name>
                <Group>
                    <UUID>BwcHBwcHBwcHBwcHBwcHBw==</UUID>
                    <Name>Recycle Bin</Name>
                    <Group>
                        <UUID>CAgICAgICAgICAgICAgICA==</UUID>
                        <Name>Deleted group</Name>
                        <FutureBinGroup/>
                    </Group>
                    <Entry>
                        <UUID>CQkJCQkJCQkJCQkJCQkJCQ==</UUID>
                        <String><Key>Title</Key><Value>Deleted entry</Value></String>
                        <History>
                            <Entry>
                                <UUID>CgoKCgoKCgoKCgoKCgoKCg==</UUID>
                                <String><Key>Title</Key><Value>Older deleted entry</Value></String>
                                <FutureBinHistory/>
                            </Entry>
                        </History>
                        <FutureBinEntry/>
                    </Entry>
                </Group>
            </Group>
        </Root>
    </KeePassFile>"#;
    let local = Database::from_unencrypted_inner_xml(xml.as_bytes(), &[]).unwrap();
    let remote = local.clone();
    let merged = merge_databases(&local, &remote).unwrap();
    let plain = String::from_utf8(merged.export_plain_xml().unwrap()).unwrap();

    for marker in [
        "<FutureBinGroup/>",
        "<FutureBinEntry/>",
        "<FutureBinHistory/>",
    ] {
        assert_eq!(plain.matches(marker).count(), 1, "lost {marker}");
    }
}

/// 单改: a remote-only edit applies, and entries created on only one side
/// are kept (local-only) or added (remote-only).
#[test]
fn merge_databases_applies_single_side_changes() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    edit_title(&mut remote, entry_id, "v1-remote-only", merge_ts(30));
    let local_only = add_titled_entry(&mut local, "LocalOnly", merge_ts(20));
    let remote_only = add_titled_entry(&mut remote, "RemoteOnly", merge_ts(25));

    let merged = merge_databases(&local, &remote).unwrap();
    assert_eq!(
        merged.entry(entry_id).unwrap().get_title(),
        Some("v1-remote-only")
    );
    assert_eq!(
        merged.entry(local_only).unwrap().get_title(),
        Some("LocalOnly")
    );
    assert_eq!(
        merged.entry(remote_only).unwrap().get_title(),
        Some("RemoteOnly")
    );
}

/// 删除: an entry deleted locally (moved to the bin) stays deleted when the
/// remote side never touched it after the shared base; the deletion is
/// recorded in `deleted_objects` so it propagates.
#[test]
fn merge_databases_local_deletion_wins_over_older_remote_state() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let remote = base.clone();
    let bin_id = add_bin(&mut local);
    bin_entry(&mut local, entry_id, bin_id, merge_ts(40));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged
        .entry(entry_id)
        .expect("deleted entry must survive in the bin");
    assert_eq!(entry.parent().id(), bin_id, "deletion must win the merge");
    assert!(
        merged.deleted_objects.contains_key(&entry_id.uuid()),
        "the winning deletion must be recorded so it propagates"
    );
}

/// 删除 (reverse): a remote edit newer than the local deletion resurrects
/// the entry with the remote content; the stale bin copy is dropped.
#[test]
fn merge_databases_remote_edit_wins_over_older_local_deletion() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    let bin_id = add_bin(&mut local);
    bin_entry(&mut local, entry_id, bin_id, merge_ts(40));
    edit_title(&mut remote, entry_id, "v1-remote-late", merge_ts(50));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged.entry(entry_id).unwrap();
    assert_eq!(entry.get_title(), Some("v1-remote-late"));
    assert_ne!(
        entry.parent().id(),
        bin_id,
        "a newer remote edit resurrects the entry out of the bin"
    );
}

/// 删除/编辑同秒: an edit at exactly the deletion timestamp keeps the active
/// entry (ties favor the visible edit over a silent drop).
#[test]
fn merge_databases_edit_wins_on_equal_deletion_timestamp() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    let bin_id = add_bin(&mut local);
    bin_entry(&mut local, entry_id, bin_id, merge_ts(40));
    edit_title(&mut remote, entry_id, "v1-remote-tie", merge_ts(40));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged.entry(entry_id).unwrap();
    assert_eq!(entry.get_title(), Some("v1-remote-tie"));
    assert_ne!(
        entry.parent().id(),
        bin_id,
        "a same-second edit must not be silently dropped by the deletion"
    );
}

/// 回收站排除: remote bin contents never merge in; the local bin is kept
/// as-is, and no stray remote bin group leaks into the active tree.
#[test]
fn merge_databases_excludes_recycle_bin_contents() {
    let (base, _) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    // Each side created its own bin after the clone (different bin UUIDs).
    let local_bin = add_bin(&mut local);
    let remote_bin = add_bin(&mut remote);

    let local_binned = add_titled_entry(&mut local, "LocalBinned", merge_ts(20));
    bin_entry(&mut local, local_binned, local_bin, merge_ts(30));
    let remote_binned = add_titled_entry(&mut remote, "RemoteBinned", merge_ts(20));
    bin_entry(&mut remote, remote_binned, remote_bin, merge_ts(30));

    let merged = merge_databases(&local, &remote).unwrap();
    assert!(
        merged.entry(remote_binned).is_none(),
        "remote bin contents must never merge in"
    );
    let entry = merged
        .entry(local_binned)
        .expect("local bin entry must survive the merge");
    assert_eq!(entry.parent().id(), local_bin);
    let root = merged.root();
    let bin_groups: Vec<_> = root.groups().filter(|g| g.name == "回收站").collect();
    assert_eq!(
        bin_groups.len(),
        1,
        "the remote bin shell must not leak into the active tree"
    );
}

/// 历史保留: histories from both sides union without duplicates, sorted
/// semantics preserved (the losing side's current state is pushed last).
#[test]
fn merge_databases_unions_history_from_both_sides() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    edit_title(&mut local, entry_id, "v2", merge_ts(15));
    edit_title(&mut local, entry_id, "v2b", merge_ts(20));
    edit_title(&mut remote, entry_id, "v3", merge_ts(30));

    let merged = merge_databases(&local, &remote).unwrap();
    let entry = merged.entry(entry_id).unwrap();
    assert_eq!(entry.get_title(), Some("v3"));
    let titles = history_titles(&entry);
    assert_eq!(
        titles.len(),
        3,
        "history must dedupe the shared base: {titles:?}"
    );
    for expected in ["v1", "v2", "v2b"] {
        assert!(
            titles.contains(&expected.to_owned()),
            "history must contain {expected}: {titles:?}"
        );
    }
}

#[test]
fn merge_history_equal_current_preserves_both_branches_after_reopen() {
    assert_merge_history_branch_fidelity(true);
}

#[test]
fn merge_expiration_enable_survives_both_directions_and_reopen() {
    assert_expiration_merge(None, Some("2030-01-01T00:00:00"), None, false);
}

#[test]
fn merge_expiration_reschedule_survives_both_directions_and_reopen() {
    assert_expiration_merge(
        Some("2030-01-01T00:00:00"),
        Some("2040-01-01T00:00:00"),
        None,
        false,
    );
}

#[test]
fn merge_expiration_disable_survives_both_directions_and_reopen() {
    assert_expiration_merge(Some("2030-01-01T00:00:00"), None, None, false);
}

#[test]
fn merge_expiration_divergent_updates_preserve_the_losing_settings() {
    assert_expiration_merge(
        Some("2030-01-01T00:00:00"),
        Some("2040-01-01T00:00:00"),
        Some("2035-01-01T00:00:00"),
        false,
    );
}

#[test]
fn merge_expiration_same_time_divergence_is_a_conflict() {
    assert_expiration_merge(
        Some("2030-01-01T00:00:00"),
        Some("2040-01-01T00:00:00"),
        None,
        true,
    );
}

#[test]
fn merge_expiration_permanent_deletion_does_not_resurrect_an_updated_entry() {
    let dir = TempDir::new().unwrap();
    let (mut base, id) = merge_base_db();
    base.entry_mut(id).unwrap().times.expires = Some(true);
    base.entry_mut(id).unwrap().times.expiry = Some(merge_ts(60));
    let mut remote = base.clone();
    {
        let mut entry = remote.entry_mut(id).unwrap();
        entry.times.last_modification = Some(merge_ts(20));
        entry.times.expiry = Some(merge_ts(70));
    }
    remote.entry_mut(id).unwrap().track_changes().remove();
    remote.deleted_objects.insert(id.uuid(), Some(merge_ts(30)));
    for (a, b) in [(&base, &remote), (&remote, &base)] {
        let merged = merge_databases(a, b).unwrap();
        assert!(merged.entry(id).is_none());
        assert_eq!(
            merged.deleted_objects.get(&id.uuid()),
            Some(&Some(merge_ts(30)))
        );
        let path = dir.path().join("expiration-deleted.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        assert!(reopened.require_db().unwrap().entry(id).is_none());
        assert!(merge_databases(reopened.require_db().unwrap(), b)
            .unwrap()
            .entry(id)
            .is_none());
    }
}

fn assert_expiration_merge(
    initial: Option<&str>,
    newer: Option<&str>,
    intermediate: Option<&str>,
    same_time: bool,
) {
    let dir = TempDir::new().unwrap();
    let (mut local, local_path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic expiration", "", "", "");
    input.expires = initial.map(str::to_owned);
    let uuid = local.add_entry(&input).unwrap().root.entries[0]
        .uuid
        .clone();
    let id = parse_entry_id(&uuid).unwrap();
    let initial_time = if same_time { 20 } else { 10 };
    pin_times(local.require_db_mut().unwrap(), id, merge_ts(initial_time));
    local.save().unwrap();
    local.close();
    local.open(&local_path, "master-password", None).unwrap();
    let remote_path = dir.path().join("expiration-remote.kdbx");
    std::fs::copy(&local_path, &remote_path).unwrap();
    let mut remote = VaultSession::default();
    remote.open(&remote_path, "master-password", None).unwrap();
    if let Some(date) = intermediate {
        input.expires = Some(date.into());
        local.update_entry(&uuid, &input).unwrap();
        pin_times(local.require_db_mut().unwrap(), id, merge_ts(15));
    }
    input.expires = newer.map(str::to_owned);
    remote.update_entry(&uuid, &input).unwrap();
    pin_times(remote.require_db_mut().unwrap(), id, merge_ts(20));
    for (session, path) in [(&mut local, &local_path), (&mut remote, &remote_path)] {
        session.save().unwrap();
        session.close();
        session.open(path, "master-password", None).unwrap();
    }
    let date = |value: Option<&str>| {
        value.map(|v| NaiveDateTime::parse_from_str(v, "%Y-%m-%dT%H:%M:%S").unwrap())
    };
    for (a, b) in [
        (local.require_db().unwrap(), remote.require_db().unwrap()),
        (remote.require_db().unwrap(), local.require_db().unwrap()),
    ] {
        let result = merge_databases(a, b);
        if same_time {
            assert!(
                result.is_err(),
                "equal-time expiration divergence must reject merge"
            );
            assert!(result.unwrap_err().contains("同一时间戳"));
            continue;
        }
        let merged = result.unwrap();
        let inspect =
            |db: &Database| {
                let entry = db.entry(id).unwrap();
                assert_eq!(entry.times.expiry, date(newer), "newer expiration must win");
                assert_eq!(entry.times.expires, Some(newer.is_some()));
                assert_eq!(entry.times.last_modification, Some(merge_ts(20)));
                let versions = entry.history.as_ref().unwrap().get_entries();
                assert!(versions.iter().any(|e| e.times.expiry == date(initial)
                    && e.times.expires == Some(initial.is_some())));
                if let Some(expected) = intermediate {
                    assert!(
                        versions
                            .iter()
                            .any(|e| e.times.expiry == date(Some(expected))),
                        "losing expiration settings must remain restorable"
                    );
                    assert_eq!(versions.len(), 2);
                } else {
                    assert_eq!(versions.len(), 1);
                }
            };
        inspect(&merged);
        let path = dir.path().join("expiration-merged.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        inspect(reopened.require_db().unwrap());
        inspect(&merge_databases(reopened.require_db().unwrap(), b).unwrap());
        if let Some(expected) = intermediate {
            let history = reopened
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .history
                .clone()
                .unwrap();
            let index = history
                .get_entries()
                .iter()
                .position(|e| e.times.expiry == date(Some(expected)))
                .unwrap();
            reopened.restore_history_fixture(&uuid, index).unwrap();
            reopened.save().unwrap();
            reopened.close();
            reopened.open(&path, "synthetic-only", None).unwrap();
            let entry = reopened.require_db().unwrap().entry(id).unwrap();
            assert_eq!(entry.times.expiry, date(Some(expected)));
            assert_eq!(entry.times.expires, Some(true));
        }
    }
}

#[test]
fn merge_history_same_time_loser_preserves_both_versions_after_reopen() {
    assert_merge_history_branch_fidelity(false);
}

#[test]
fn merge_history_equal_time_expiration_variants_survive_reopen_and_restore() {
    assert_merge_history_expiration_variants(false);
}

#[test]
fn merge_history_unequal_current_preserves_same_time_expiration_variants() {
    assert_merge_history_expiration_variants(true);
}

fn assert_merge_history_expiration_variants(unequal_current: bool) {
    let dir = TempDir::new().unwrap();
    let (base, id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    for (db, expires_at) in [(&mut local, merge_ts(60)), (&mut remote, merge_ts(70))] {
        edit_title(db, id, "Synthetic expiration", merge_ts(20));
        {
            let mut entry = db.entry_mut(id).unwrap();
            entry.times.expires = Some(true);
            entry.times.expiry = Some(expires_at);
        }
        edit_title(db, id, "Synthetic converged", merge_ts(40));
        let mut entry = db.entry_mut(id).unwrap();
        entry.times.expires = Some(false);
        entry.times.expiry = None;
    }
    if unequal_current {
        // Equal current content does not produce a losing-version backup. The
        // historical expiry variants must survive the ordinary history union.
        pin_times(&mut remote, id, merge_ts(50));
    }
    for (a, b) in [(&local, &remote), (&remote, &local)] {
        let merged = merge_databases(a, b).unwrap();
        let path = dir.path().join("expiration-history.kdbx");
        save_database(
            &merged,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&path, "synthetic-only", None).unwrap();
        let entry = reopened.require_db().unwrap().entry(id).unwrap();
        let versions = entry.history.as_ref().unwrap().get_entries();
        if !unequal_current {
            assert_eq!(versions.len(), 3);
        }
        let version_count = versions.len();
        assert_eq!(
            versions
                .iter()
                .filter(|e| e.times.last_modification == Some(merge_ts(20)))
                .count(),
            2,
            "same-time historical expiry variants must both survive"
        );
        for expected in [merge_ts(60), merge_ts(70)] {
            let index = versions
                .iter()
                .position(|e| e.times.expiry == Some(expected))
                .unwrap();
            let mut restored = VaultSession::default();
            restored.open(&path, "synthetic-only", None).unwrap();
            restored
                .restore_history_fixture(&id.to_string(), index)
                .unwrap();
            let entry = restored.require_db().unwrap().entry(id).unwrap();
            assert_eq!(entry.times.expiry, Some(expected));
            assert_eq!(entry.times.expires, Some(true));
        }
        let repeated = merge_databases(reopened.require_db().unwrap(), b).unwrap();
        assert_eq!(
            repeated
                .entry(id)
                .unwrap()
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .len(),
            version_count
        );
    }
}

fn assert_merge_history_branch_fidelity(equal_current: bool) {
    let dir = TempDir::new().unwrap();
    let (mut local, local_path) = create_session(&dir);
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic common", "", "", "");
    input.attachments = vec![AttachmentInput {
        name: "version.txt".into(),
        data: Some(BASE64.encode(b"synthetic-common")),
    }];
    let uuid = local.add_entry(&input).unwrap().root.entries[0]
        .uuid
        .clone();
    let id = parse_entry_id(&uuid).unwrap();
    pin_times(local.require_db_mut().unwrap(), id, merge_ts(10));
    local.save().unwrap();
    local.close();
    local.open(&local_path, "master-password", None).unwrap();
    let remote_path = dir.path().join("history-remote.kdbx");
    std::fs::copy(&local_path, &remote_path).unwrap();
    let mut remote = VaultSession::default();
    remote.open(&remote_path, "master-password", None).unwrap();
    for (session, title, bytes) in [
        (
            &mut local,
            "Synthetic local branch",
            b"synthetic-local".as_slice(),
        ),
        (
            &mut remote,
            "Synthetic remote branch",
            b"synthetic-remote".as_slice(),
        ),
    ] {
        input.title = title.into();
        input.attachments[0].data = Some(BASE64.encode(bytes));
        session.update_entry(&uuid, &input).unwrap();
        pin_times(session.require_db_mut().unwrap(), id, merge_ts(20));
    }
    input.title = "Synthetic converged".into();
    input.attachments[0].data = Some(BASE64.encode(b"synthetic-current"));
    local.update_entry(&uuid, &input).unwrap();
    pin_times(local.require_db_mut().unwrap(), id, merge_ts(40));
    if equal_current {
        // Distinct historical timestamps separate history-only union from the
        // second regression's same-time, different-content loser collision.
        pin_times(remote.require_db_mut().unwrap(), id, merge_ts(30));
        remote.update_entry(&uuid, &input).unwrap();
        pin_times(remote.require_db_mut().unwrap(), id, merge_ts(40));
    }
    for (session, path) in [(&mut local, &local_path), (&mut remote, &remote_path)] {
        session.save().unwrap();
        session.close();
        session.open(path, "master-password", None).unwrap();
    }
    for (a, b) in [
        (local.require_db().unwrap(), remote.require_db().unwrap()),
        (remote.require_db().unwrap(), local.require_db().unwrap()),
    ] {
        let merged = merge_databases(a, b).unwrap();
        let expected = [
            ("Synthetic common", b"synthetic-common".as_slice()),
            ("Synthetic local branch", b"synthetic-local".as_slice()),
            ("Synthetic remote branch", b"synthetic-remote".as_slice()),
        ];
        let inspect = |db: &Database| {
            let entry = db.entry(id).unwrap();
            assert_eq!(entry.get_title(), Some("Synthetic converged"));
            let titles = history_titles(&entry);
            for (title, bytes) in expected {
                let index = titles.iter().position(|actual| actual == title);
                assert!(
                    index.is_some(),
                    "merge must preserve historical branch {title}"
                );
                assert!(
                    entry
                        .historical(index.unwrap())
                        .unwrap()
                        .attachment_by_name("version.txt")
                        .unwrap()
                        .get()
                        .as_slice()
                        == bytes
                );
            }
            assert_eq!(
                titles.len(),
                expected.len(),
                "shared history must deduplicate"
            );
        };
        inspect(&merged);
        let merged_path = dir.path().join("history-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        inspect(reopened.require_db().unwrap());
        inspect(&merge_databases(reopened.require_db().unwrap(), b).unwrap());
    }
}

/// A move away and back must remain newer than a third device's older move,
/// independently of the content timestamp and through actual KDBX persistence.
fn assert_merge_returned_location(group_subject: bool, changed_content: bool) {
    let dir = TempDir::new().unwrap();
    let (mut source, path) = create_session(&dir);
    let state = source
        .add_group(&GroupInput {
            parent_uuid: None,
            name: "Synthetic archive".into(),
            icon: None,
        })
        .unwrap();
    let archive_uuid = state.root.children[0].uuid.clone();
    let archive_id = super::helpers::parse_group_id(&archive_uuid).unwrap();
    let subject_uuid = if group_subject {
        let state = source
            .add_group(&GroupInput {
                parent_uuid: None,
                name: "Synthetic returned group".into(),
                icon: None,
            })
            .unwrap();
        state
            .root
            .children
            .iter()
            .find(|group| group.name == "Synthetic returned group")
            .unwrap()
            .uuid
            .clone()
    } else {
        source
            .add_entry(&entry_input(
                ROOT_GROUP_UUID,
                "Synthetic returned entry",
                "",
                "",
                "",
            ))
            .unwrap()
            .root
            .entries[0]
            .uuid
            .clone()
    };
    {
        let db = source.require_db_mut().unwrap();
        let ids: Vec<_> = db.iter_all_groups().map(|group| group.id()).collect();
        for id in ids {
            let mut group = db.group_mut(id).unwrap();
            group.times = keepass::db::Times::new();
            group.times.creation = Some(merge_ts(0));
            group.times.last_access = Some(merge_ts(0));
            group.times.last_modification = Some(merge_ts(10));
            group.times.location_changed = Some(merge_ts(10));
        }
        if !group_subject {
            let id = super::helpers::parse_entry_id(&subject_uuid).unwrap();
            pin_times(db, id, merge_ts(10));
            db.entry_mut(id).unwrap().times.location_changed = Some(merge_ts(10));
        }
    }
    source.save().unwrap();
    source.close();
    source.open(&path, "master-password", None).unwrap();
    let baseline = source.require_db().unwrap().clone();
    let root_id = baseline.root().id();
    let mut stale = baseline.clone();
    if group_subject {
        let id = super::helpers::parse_group_id(&subject_uuid).unwrap();
        // The public native move API models an older third-device relocation.
        stale.group_mut(id).unwrap().move_to(archive_id).unwrap();
        stale.group_mut(id).unwrap().times.location_changed = Some(merge_ts(20));
        // Delete/restore are actual application paths that return a root group.
        source.delete_group(&subject_uuid).unwrap();
        source.restore_group(&subject_uuid).unwrap();
        source
            .require_db_mut()
            .unwrap()
            .group_mut(id)
            .unwrap()
            .times
            .location_changed = Some(merge_ts(30));
        if changed_content {
            source
                .rename_group(&subject_uuid, "Synthetic changed group")
                .unwrap();
            source
                .require_db_mut()
                .unwrap()
                .group_mut(id)
                .unwrap()
                .times
                .last_modification = Some(merge_ts(40));
        }
    } else {
        let id = super::helpers::parse_entry_id(&subject_uuid).unwrap();
        stale.entry_mut(id).unwrap().move_to(archive_id).unwrap();
        stale.entry_mut(id).unwrap().times.location_changed = Some(merge_ts(20));
        source.move_entry(&subject_uuid, &archive_uuid).unwrap();
        source.move_entry(&subject_uuid, ROOT_GROUP_UUID).unwrap();
        source
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .times
            .location_changed = Some(merge_ts(30));
        if changed_content {
            source
                .update_entry_flags(&subject_uuid, None, Some(false), None)
                .unwrap();
            source
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .times
                .last_modification = Some(merge_ts(40));
        }
    }
    source.save().unwrap();
    source.close();
    source.open(&path, "master-password", None).unwrap();
    let stale_path = dir.path().join("stale-device.kdbx");
    save_database(
        &stale,
        &stale_path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut stale_reopened = VaultSession::default();
    stale_reopened
        .open(&stale_path, "synthetic-only", None)
        .unwrap();
    let expected_previous_parent = if group_subject {
        source
            .require_db()
            .unwrap()
            .group(super::helpers::parse_group_id(&subject_uuid).unwrap())
            .unwrap()
            .previous_parent()
            .map(|group| group.id())
    } else {
        source
            .require_db()
            .unwrap()
            .entry(super::helpers::parse_entry_id(&subject_uuid).unwrap())
            .unwrap()
            .previous_parent()
            .map(|group| group.id())
    };
    let assert_location = |db: &Database| {
        let (parent, previous_parent, times) = if group_subject {
            let group = db
                .group(super::helpers::parse_group_id(&subject_uuid).unwrap())
                .unwrap();
            (
                group.parent().unwrap().id(),
                group.previous_parent().map(|group| group.id()),
                group.times.clone(),
            )
        } else {
            let entry = db
                .entry(super::helpers::parse_entry_id(&subject_uuid).unwrap())
                .unwrap();
            (
                entry.parent().id(),
                entry.previous_parent().map(|group| group.id()),
                entry.times.clone(),
            )
        };
        assert_eq!(
            parent, root_id,
            "a stale third-device move must not undo the newer return"
        );
        assert_eq!(
            previous_parent,
            expected_previous_parent.filter(|id| db.group(*id).is_some()),
            "resolvable previous parent belongs to the winning move"
        );
        assert_eq!(
            times.location_changed,
            Some(merge_ts(30)),
            "merge must retain the newer same-parent move time"
        );
        assert_eq!(
            times.last_modification,
            Some(merge_ts(if changed_content { 40 } else { 10 }))
        );
    };
    for (a, b) in [
        (&baseline, source.require_db().unwrap()),
        (source.require_db().unwrap(), &baseline),
    ] {
        let merged = merge_databases(a, b).unwrap();
        assert_location(&merged);
        let merged_path = dir.path().join("returned-merged.kdbx");
        save_database(
            &merged,
            &merged_path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut reopened = VaultSession::default();
        reopened.open(&merged_path, "synthetic-only", None).unwrap();
        assert_location(reopened.require_db().unwrap());
        for (current, old) in [
            (
                reopened.require_db().unwrap(),
                stale_reopened.require_db().unwrap(),
            ),
            (
                stale_reopened.require_db().unwrap(),
                reopened.require_db().unwrap(),
            ),
        ] {
            let repeated = merge_databases(current, old).unwrap();
            assert_location(&repeated);
        }
    }
}

#[test]
fn merge_location_entry_return_without_content_edit_survives_third_device() {
    assert_merge_returned_location(false, false);
}

#[test]
fn merge_location_entry_return_with_content_edit_survives_third_device() {
    assert_merge_returned_location(false, true);
}

#[test]
fn merge_location_group_return_without_content_edit_survives_third_device() {
    assert_merge_returned_location(true, false);
}

#[test]
fn merge_location_group_return_with_content_edit_survives_third_device() {
    assert_merge_returned_location(true, true);
}

fn merge_location_fixture() -> (
    Database,
    EntryId,
    keepass::db::GroupId,
    keepass::db::GroupId,
) {
    let (mut db, entry) = merge_base_db();
    let archive = db.root_mut().add_group().id();
    let subject = db.root_mut().add_group().id();
    for id in [db.root().id(), archive, subject] {
        let mut group = db.group_mut(id).unwrap();
        group.times.last_modification = Some(merge_ts(10));
        group.times.location_changed = Some(merge_ts(10));
    }
    db.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(10));
    (db, entry, archive, subject)
}

#[test]
fn merge_location_different_parent_equal_content_keeps_move_provenance() {
    let (base, entry, archive, subject) = merge_location_fixture();
    let root = base.root().id();
    let mut moved = base.clone();
    moved.entry_mut(entry).unwrap().move_to(archive).unwrap();
    moved.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(30));
    moved.group_mut(subject).unwrap().move_to(archive).unwrap();
    moved.group_mut(subject).unwrap().times.location_changed = Some(merge_ts(30));
    for (a, b) in [(&base, &moved), (&moved, &base)] {
        let merged = merge_databases(a, b).unwrap();
        let entry = merged.entry(entry).unwrap();
        assert_eq!(entry.parent().id(), archive);
        assert_eq!(entry.previous_parent().unwrap().id(), root);
        assert_eq!(entry.times.location_changed, Some(merge_ts(30)));
        let group = merged.group(subject).unwrap();
        assert_eq!(group.parent().unwrap().id(), archive);
        assert_eq!(group.previous_parent().unwrap().id(), root);
        assert_eq!(group.times.location_changed, Some(merge_ts(30)));
    }
}

#[test]
fn merge_location_group_parent_swap_keeps_original_previous_parents() {
    let (mut base, _, a, b) = merge_location_fixture();
    let root = base.root().id();
    base.group_mut(b).unwrap().move_to(a).unwrap();
    base.group_mut(b).unwrap().times.location_changed = Some(merge_ts(10));
    let mut moved = base.clone();
    moved.group_mut(b).unwrap().move_to(root).unwrap();
    moved.group_mut(b).unwrap().times.location_changed = Some(merge_ts(30));
    moved.group_mut(a).unwrap().move_to(b).unwrap();
    moved.group_mut(a).unwrap().times.location_changed = Some(merge_ts(30));
    for (a_db, b_db) in [(&base, &moved), (&moved, &base)] {
        let merged = merge_databases(a_db, b_db).unwrap();
        assert_eq!(merged.group(a).unwrap().parent().unwrap().id(), b);
        assert_eq!(
            merged.group(a).unwrap().previous_parent().unwrap().id(),
            root
        );
        assert_eq!(merged.group(b).unwrap().parent().unwrap().id(), root);
        assert_eq!(merged.group(b).unwrap().previous_parent().unwrap().id(), a);
    }
}

#[test]
fn merge_location_metadata_never_masks_equal_time_content_conflicts() {
    let (base, entry, archive, subject) = merge_location_fixture();
    for group_subject in [false, true] {
        let mut source = base.clone();
        if group_subject {
            source.group_mut(subject).unwrap().move_to(archive).unwrap();
            source.group_mut(subject).unwrap().times.location_changed = Some(merge_ts(30));
            source.group_mut(subject).unwrap().name = "Actual changed content".into();
        } else {
            source.entry_mut(entry).unwrap().move_to(archive).unwrap();
            source.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(30));
            source
                .entry_mut(entry)
                .unwrap()
                .set_unprotected("Password", "synthetic-conflict");
        }
        for (a, b) in [(&base, &source), (&source, &base)] {
            assert!(merge_databases(a, b).unwrap_err().contains("同一时间戳"));
        }
    }
}

#[test]
fn merge_location_newer_deletion_does_not_resurrect_returned_objects() {
    let (base, entry, _, subject) = merge_location_fixture();
    let mut deleted = base.clone();
    deleted.entry_mut(entry).unwrap().track_changes().remove();
    deleted
        .group_mut(subject)
        .unwrap()
        .track_changes()
        .remove()
        .unwrap();
    deleted
        .deleted_objects
        .insert(entry.uuid(), Some(merge_ts(40)));
    deleted
        .deleted_objects
        .insert(subject.uuid(), Some(merge_ts(40)));
    let mut returned = base.clone();
    returned.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(30));
    returned.group_mut(subject).unwrap().times.location_changed = Some(merge_ts(30));
    for (a, b) in [(&deleted, &returned), (&returned, &deleted)] {
        let merged = merge_databases(a, b).unwrap();
        assert!(merged.entry(entry).is_none());
        assert!(merged.group(subject).is_none());
    }
}

#[test]
fn merge_location_missing_time_never_fabricates_different_parent_provenance() {
    let (mut local, entry, archive, subject) = merge_location_fixture();
    local.entry_mut(entry).unwrap().times.location_changed = None;
    local.group_mut(subject).unwrap().times.location_changed = None;
    let root = local.root().id();
    let mut source = local.clone();
    source.entry_mut(entry).unwrap().move_to(archive).unwrap();
    source.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(30));
    source.entry_mut(entry).unwrap().times.last_modification = Some(merge_ts(40));
    source.group_mut(subject).unwrap().move_to(archive).unwrap();
    source.group_mut(subject).unwrap().times.location_changed = Some(merge_ts(30));
    source.group_mut(subject).unwrap().times.last_modification = Some(merge_ts(40));
    let merged = merge_databases(&local, &source).unwrap();
    assert_eq!(merged.entry(entry).unwrap().parent().id(), root);
    assert_eq!(merged.entry(entry).unwrap().times.location_changed, None);
    assert_eq!(merged.group(subject).unwrap().parent().unwrap().id(), root);
    assert_eq!(merged.group(subject).unwrap().times.location_changed, None);
    // When the parent agrees there is no unknown relocation to perform.
    source.entry_mut(entry).unwrap().move_to(root).unwrap();
    source.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(50));
    source.group_mut(subject).unwrap().move_to(root).unwrap();
    source.group_mut(subject).unwrap().times.location_changed = Some(merge_ts(50));
    let merged = merge_databases(&local, &source).unwrap();
    assert_eq!(
        merged.entry(entry).unwrap().times.location_changed,
        Some(merge_ts(50))
    );
    assert_eq!(
        merged.group(subject).unwrap().times.location_changed,
        Some(merge_ts(50))
    );
}

#[test]
fn merge_location_history_deduplicates_content_from_different_parents() {
    let (base, entry, archive, _) = merge_location_fixture();
    let mut local = base.clone();
    let mut source = base.clone();
    let local_snapshot = (*base.entry(entry).unwrap()).clone();
    source.entry_mut(entry).unwrap().move_to(archive).unwrap();
    let source_snapshot = (*source.entry(entry).unwrap()).clone();
    source
        .entry_mut(entry)
        .unwrap()
        .move_to(base.root().id())
        .unwrap();
    source.entry_mut(entry).unwrap().times.location_changed = Some(merge_ts(30));
    local.entry_mut(entry).unwrap().history =
        Some(keepass::db::History::from_entries(vec![local_snapshot]));
    source.entry_mut(entry).unwrap().history =
        Some(keepass::db::History::from_entries(vec![source_snapshot]));
    for (a, b) in [(&local, &source), (&source, &local)] {
        let merged = merge_databases(a, b).unwrap();
        assert_eq!(
            merged
                .entry(entry)
                .unwrap()
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .len(),
            1
        );
    }
}

/// A genuine conflict: same UUID edited on both sides at the same timestamp
/// with different content cannot be auto-merged.
#[test]
fn merge_databases_same_timestamp_divergence_is_an_error() {
    let (base, entry_id) = merge_base_db();
    let mut local = base.clone();
    let mut remote = base.clone();
    edit_title(&mut local, entry_id, "v1-local", merge_ts(20));
    edit_title(&mut remote, entry_id, "v1-remote", merge_ts(20));

    let err = merge_databases(&local, &remote).unwrap_err();
    assert!(err.contains("同一时间戳"), "unexpected: {err}");
}

/// Moving an entry (drag / bin / restore) stamps LocationChanged, which the
/// merge relies on to resolve deletion-vs-edit conflicts.
#[test]
fn move_and_delete_stamp_location_changed() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    session.add_entry(&merge_test_input("ToMove")).unwrap();
    let uuid = session.state().unwrap().unwrap().root.entries[0]
        .uuid
        .clone();

    session.delete_entry(&uuid).unwrap();
    {
        let db = session.require_db().unwrap();
        let id = parse_entry_id(&uuid).unwrap();
        let entry = db.entry(id).unwrap();
        assert!(
            entry.times.location_changed.is_some(),
            "move-to-bin must stamp LocationChanged"
        );
    }

    session.restore_entry(&uuid).unwrap();
    {
        let db = session.require_db().unwrap();
        let id = parse_entry_id(&uuid).unwrap();
        let entry = db.entry(id).unwrap();
        assert!(
            entry.times.location_changed.is_some(),
            "restore must keep the LocationChanged stamp"
        );
    }
}

fn merge_test_input(title: &str) -> EntryInput {
    EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: "pw".into(),
        url: String::new(),
        notes: String::new(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    }
}

/// Session-level: merge combines the local unsaved edit with another
/// device's uploaded edit, persists the merged database back, and advances
/// the base hash so the next save succeeds without a conflict.
#[test]
fn merge_remote_vault_merges_both_sides_and_advances_base_hash() {
    let dir = TempDir::new().unwrap();
    let (storage, seed_path) = seed_remote_storage(&dir);
    let local = dir.path().join("local");

    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();

    // Another device: open the same seed, add an entry, save, upload.
    let mut other = VaultSession::default();
    other.open(&seed_path, "pw", None).unwrap();
    other.add_entry(&merge_test_input("RemoteAdded")).unwrap();
    other.save().unwrap();
    storage
        .put("vaults/seed.kdbx", &std::fs::read(&seed_path).unwrap())
        .unwrap();

    // Local unsaved edit.
    session.add_entry(&merge_test_input("LocalAdded")).unwrap();

    let job = session.prepare_remote_merge().unwrap();
    let revision = job.revision;
    let merged = session
        .complete_remote_merge(revision, persist_remote_merge(job).unwrap())
        .unwrap();
    assert!(!merged.dirty);
    let titles: Vec<&str> = merged
        .root
        .entries
        .iter()
        .map(|e| e.title.as_str())
        .collect();
    assert!(
        titles.contains(&"LocalAdded"),
        "local edit must survive: {titles:?}"
    );
    assert!(
        titles.contains(&"RemoteAdded"),
        "remote edit must merge in: {titles:?}"
    );

    // The merged bytes were uploaded: another device opening the remote file
    // sees both entries.
    let key = crate::vault::helpers::build_database_key("pw", None).unwrap();
    let uploaded = Database::parse(&storage.get("vaults/seed.kdbx").unwrap(), key).unwrap();
    let uploaded_titles: Vec<String> = uploaded
        .root()
        .entries()
        .filter_map(|e| e.get_title().map(|t| t.to_owned()))
        .collect();
    assert!(uploaded_titles.contains(&"LocalAdded".to_owned()));
    assert!(uploaded_titles.contains(&"RemoteAdded".to_owned()));

    // Base hash advanced: a later save no longer reports REMOTE_CHANGED.
    session.add_entry(&merge_test_input("PostMerge")).unwrap();
    session.save().unwrap();
}

#[test]
fn remote_merge_completion_rejects_newer_local_edits() {
    let dir = TempDir::new().unwrap();
    let (storage, seed_path) = seed_remote_storage(&dir);
    let local = dir.path().join("local");
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    session
        .add_entry(&merge_test_input("LocalBeforeMerge"))
        .unwrap();

    let mut other = VaultSession::default();
    other.open(&seed_path, "pw", None).unwrap();
    other.add_entry(&merge_test_input("RemoteAdded")).unwrap();
    other.save().unwrap();
    storage
        .put("vaults/seed.kdbx", &std::fs::read(&seed_path).unwrap())
        .unwrap();

    let job = session.prepare_remote_merge().unwrap();
    let revision = job.revision;
    let merged = persist_remote_merge(job).unwrap();
    session
        .add_entry(&merge_test_input("EditDuringMerge"))
        .unwrap();

    let err = session.complete_remote_merge(revision, merged).unwrap_err();
    assert!(err.contains("已发生修改"));
    let state = session.state().unwrap().unwrap();
    assert!(state.dirty);
    assert!(state
        .root
        .entries
        .iter()
        .any(|entry| entry.title == "EditDuringMerge"));

    // The remote upload did succeed and contains the snapshot merge, while
    // the newer local edit remains only in memory for the next sync.
    let key = crate::vault::helpers::build_database_key("pw", None).unwrap();
    let uploaded = Database::parse(&storage.get("vaults/seed.kdbx").unwrap(), key).unwrap();
    let titles: Vec<String> = uploaded
        .root()
        .entries()
        .filter_map(|entry| entry.get_title().map(ToOwned::to_owned))
        .collect();
    assert!(titles.contains(&"LocalBeforeMerge".to_owned()));
    assert!(titles.contains(&"RemoteAdded".to_owned()));
    assert!(!titles.contains(&"EditDuringMerge".to_owned()));
}

#[test]
fn remote_merge_pre_persist_errors_do_not_trigger_read_only() {
    let dir = TempDir::new().unwrap();
    let (storage, seed_path) = seed_remote_storage(&dir);
    let local = dir.path().join("local");
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "pw",
            None,
            RemoteMode::InMemory,
            &local,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();

    let revision = session.revision;
    let save_failures = session.save_failures;
    let state = serde_json::to_value(session.state().unwrap()).unwrap();
    // Unsupported fixed headers and supported headers with a missing payload
    // fail at different stages before upload. Three retries of each must not
    // degrade the session or replace its live contents.
    let supported_header_only = std::fs::read(seed_path).unwrap()[..12].to_vec();
    for (bytes, expected_error) in [
        (vec![7u8; 32], crate::vault::open_file::VERSION_INVALID),
        (
            supported_header_only,
            concat!(
                "无法打开数据库: Unexpected end of file while parsing outer header；",
                "若文件损坏，可在 KeePass 中导出为 XML 后通过「导入 XML」恢复"
            ),
        ),
    ] {
        storage.put("vaults/seed.kdbx", &bytes).unwrap();
        for _ in 0..3 {
            let err = match persist_remote_merge(session.prepare_remote_merge().unwrap()) {
                Ok(_) => panic!("malformed remote bytes unexpectedly merged"),
                Err(err) => err,
            };
            if err.persist_failure {
                session.note_save_failure();
            }
            assert!(!err.persist_failure);
            assert_eq!(err.message, expected_error);
            assert_eq!(session.revision, revision);
            assert_eq!(session.save_failures, save_failures);
            assert_eq!(
                serde_json::to_value(session.state().unwrap()).unwrap(),
                state
            );
            assert_eq!(storage.get("vaults/seed.kdbx").unwrap(), bytes);
        }
        assert!(!session.is_read_only());
    }
    assert!(!session.is_read_only());
}

#[test]
fn change_timeline_lists_transitions_newest_first_and_skips_recycle_bin() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let mk = |title: &str, password: &str, notes: &str| EntryInput {
        group_uuid: ROOT_GROUP_UUID.to_owned(),
        title: title.into(),
        username: "u".into(),
        password: password.into(),
        url: String::new(),
        notes: notes.into(),
        totp: None,
        expires: None,
        custom_icon: None,
        custom_icon_fallback: None,
        icon: Some(None),
        color: None,
        tags: None,
        custom_fields: vec![],
        attachments: vec![],
    };
    let state = session.add_entry(&mk("E", "pw1", "")).unwrap();
    let uuid = state.root.entries[0].uuid.clone();
    session.update_entry(&uuid, &mk("E2", "pw2", "")).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    session
        .update_entry(&uuid, &mk("E2", "pw3", "note"))
        .unwrap();

    // A second entry with history that moves to the recycle bin must not
    // contribute events.
    session.add_entry(&mk("Bin", "bin1", "")).unwrap();
    let state_after = session.snapshot_without_icons().unwrap();
    let bin_uuid = state_after
        .root
        .entries
        .iter()
        .find(|e| e.title == "Bin")
        .unwrap()
        .uuid
        .clone();
    session
        .update_entry(&bin_uuid, &mk("Bin", "bin2", ""))
        .unwrap();
    session.delete_entry(&bin_uuid).unwrap();

    let events = session.change_timeline().unwrap();
    assert_eq!(events.len(), 2);
    assert!(events.iter().all(|e| e.uuid == uuid));
    assert!(events.windows(2).all(|w| w[0].time >= w[1].time));

    // Newest event: newest snapshot -> current (notes + password changed).
    assert_eq!(events[0].title, "E2");
    assert!(events[0].diff.notes);
    assert!(events[0].diff.password);
    assert!(!events[0].diff.title);

    // Oldest event: oldest snapshot -> newer snapshot (title + password).
    assert_eq!(events[1].title, "E2");
    assert!(events[1].diff.title);
    assert!(events[1].diff.password);
    assert!(!events[1].diff.notes);

    // No secrets ever cross the wire.
    let serialized = format!("{events:?}");
    assert!(!serialized.contains("pw1"));
    assert!(!serialized.contains("pw2"));
    assert!(!serialized.contains("pw3"));

    // Clearing the history empties the timeline.
    session.clear_all_history().unwrap();
    assert!(session.change_timeline().unwrap().is_empty());
}

/// An IP literal has no registrable domain, so it must only ever match itself.
/// Without the early return in `registrable_domain`, `10.0.0.1` and
/// `192.168.0.1` both reduced to the two-label string `0.1` and cross-matched,
/// handing one host's credentials to an unrelated one.
#[test]
fn ip_literal_hosts_never_cross_match() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "内网开发机",
        "http://10.0.0.1:3000/",
        serde_json::json!({ "version": 1, "altURLs": ["http://10.0.0.1:3000/"] }),
    );
    session.match_registrable_domain = true;
    assert_eq!(
        session.logins_for("http://10.0.0.1:3000/login", None).len(),
        1,
        "the entry must still match its own address"
    );
    assert!(
        session
            .logins_for("http://192.168.0.1:3000/login", None)
            .is_empty(),
        "a different address in the same /24 must not match"
    );
    assert!(
        session.logins_for("http://172.16.0.1/", None).is_empty(),
        "an unrelated address must not match"
    );
}

/// A multi-label public suffix missing from the curated table used to collapse
/// both hosts onto the bare suffix, so `bank.co.il` credentials were offered to
/// `evil.co.il`. Pin the family for a few suffixes from each list.
#[test]
fn unrelated_hosts_under_a_multi_label_suffix_do_not_cross_match() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    for (title, host) in [
        ("以色列银行", "bank.co.il"),
        ("土耳其银行", "bank.com.tr"),
        ("印度银行", "bank.co.in"),
        ("韩国银行", "bank.co.kr"),
        ("新西兰银行", "bank.co.nz"),
    ] {
        let url = format!("https://{host}/login");
        entry_with_kprpc_config(
            &mut session,
            title,
            &url,
            serde_json::json!({ "version": 1, "altURLs": [&url] }),
        );
    }
    session.match_registrable_domain = true;
    for (title, other) in [
        ("以色列银行", "evil.co.il"),
        ("土耳其银行", "evil.com.tr"),
        ("印度银行", "evil.co.in"),
        ("韩国银行", "evil.co.kr"),
        ("新西兰银行", "evil.co.nz"),
    ] {
        assert!(
            session
                .logins_for(&format!("https://{other}/login"), None)
                .is_empty(),
            "{title} credentials must never be offered to {other}"
        );
    }
    // Sibling subdomains of the *same* registrable domain still match — that is
    // the feature this setting exists for.
    assert_eq!(
        session
            .logins_for("https://www.bank.co.il/login", None)
            .len(),
        1,
        "sibling subdomains must still share the registrable domain"
    );
}

/// A fully-qualified host with a trailing dot is the same host; without
/// normalization it reduced to a different registrable domain than the plain
/// form and stopped matching itself.
#[test]
fn trailing_dot_hosts_match_their_plain_form() {
    let dir = TempDir::new().unwrap();
    let (mut session, _path) = create_session(&dir);
    entry_with_kprpc_config(
        &mut session,
        "示例站点",
        "https://example.com/login",
        serde_json::json!({ "version": 1, "altURLs": ["https://example.com/login"] }),
    );
    session.match_registrable_domain = true;
    assert_eq!(
        session.logins_for("https://example.com./login", None).len(),
        1,
        "a trailing root dot names the same host"
    );
}

/// Storage settings must survive a create -> close -> reopen round trip for every
/// KDF / cipher the UI offers, because these are exactly the values a wrongly
/// built vault writes. The default KDF for newly created vaults is Argon2id
/// (`config::settings::database::kdf`), yet the string "Argon2id" never appeared
/// anywhere in this suite: the `apply_kdf` branch every new vault takes was
/// executed zero times, so a mistake in the Argon2 parameters (memory in KiB vs
/// MiB, parallelism, `Version13`) would have left every other test green while
/// each created vault wrote a header no other KeePass client accepts.
#[test]
fn every_supported_kdf_and_cipher_round_trips_through_reopen() {
    let dir = TempDir::new().unwrap();
    for kdf in ["Aes", "Argon2", "Argon2id"] {
        for cipher in ["Aes256", "ChaCha20"] {
            let name = format!("{kdf}-{cipher}.kdbx");
            let path = dir.path().join(&name);

            let mut session = VaultSession::default();
            session
                .create(&path, "master-password", kdf, cipher, "None", None)
                .unwrap_or_else(|e| panic!("create {name}: {e}"));
            let reported = session.database_settings().unwrap().unwrap();
            assert_eq!(reported.kdf, kdf, "{name} must report its KDF");
            assert_eq!(reported.cipher, cipher, "{name} must report its cipher");
            session.close();

            // Reopening with the same credentials: a header this code cannot read
            // back is a header other KeePass clients may reject too.
            let mut reopened = VaultSession::default();
            reopened
                .open(&path, "master-password", None)
                .unwrap_or_else(|e| panic!("reopen {name} declared as {kdf}/{cipher}: {e}"));
            let round_tripped = reopened.database_settings().unwrap().unwrap();
            assert_eq!(round_tripped.kdf, kdf, "{name} KDF must round trip");
            assert_eq!(
                round_tripped.cipher, cipher,
                "{name} cipher must round trip"
            );
        }
    }
}

/// The Argon2id parameters SecPivot writes for new vaults are fixed by
/// `vault::ARGON2_*`; pin them so a unit slip (KiB vs MiB) fails here instead of
/// producing a vault no other client can open. `memory` is stored in bytes.
#[test]
fn argon2id_vaults_use_the_documented_owasp_parameters() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("argon2id-params.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "master-password", "Argon2id", "Aes256", "None", None)
        .unwrap();
    let db = session.require_db().expect("open database");
    match &db.config.kdf_config {
        keepass::config::KdfConfig::Argon2id {
            iterations,
            memory,
            parallelism,
            version,
        } => {
            assert_eq!(*iterations, super::ARGON2_ITERATIONS);
            assert_eq!(
                *memory,
                u64::from(super::ARGON2_MEMORY_KIB) * 1024,
                "Argon2id memory must be KiB * 1024 (64 MiB), not raw KiB"
            );
            assert_eq!(*parallelism, super::ARGON2_PARALLELISM);
            assert_eq!(*version, argon2::Version::Version13);
        }
        other => panic!("expected Argon2id, got {other:?}"),
    }
}

/// The settings a fresh install creates a vault with must be ones this build can
/// actually write. `config::settings` owns the UI default; this keeps it and
/// `apply_kdf` from drifting apart.
#[test]
fn the_shipped_default_kdf_creates_a_reopenable_vault() {
    let default_kdf = crate::config::AppConfig::default().database.kdf;
    assert_eq!(default_kdf, "Argon2id", "the shipped default is Argon2id");
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("default-kdf.kdbx");
    let mut session = VaultSession::default();
    session
        .create(
            &path,
            "master-password",
            &default_kdf,
            "Aes256",
            "None",
            None,
        )
        .unwrap_or_else(|e| panic!("create with the shipped default {default_kdf}: {e}"));
    session.close();
    let mut reopened = VaultSession::default();
    reopened.open(&path, "master-password", None).unwrap();
    assert_eq!(
        reopened.database_settings().unwrap().unwrap().kdf,
        default_kdf
    );
}

#[test]
fn empty_kprpc_allow_regex_does_not_grant_unrelated_browser_credentials() {
    for registrable in [false, true] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let id = entry_with_kprpc_config(
            &mut session,
            "Synthetic blank regex",
            "https://authorized.example",
            serde_json::json!({"version":1,"regExURLs":[""]}),
        );
        session.match_registrable_domain = registrable;
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        session.match_registrable_domain = registrable;
        assert_eq!(
            session.logins_for("https://authorized.example", None).len(),
            1
        );
        let bridge = session.logins_for("https://unrelated.example.net/login", None);
        let rpc = session.find_logins(
            &["https://unrelated.example.net/login".to_owned()],
            None,
            None,
            None,
        );
        let candidates = session
            .autotype_match_candidates_with_options(
                "Unrelated public window",
                &crate::config::AutoTypeMatchingSettings {
                    match_host: true,
                    ..Default::default()
                },
            )
            .unwrap_or_else(|e| {
                assert_eq!(e, "没有找到匹配的条目");
                Vec::new()
            });
        assert_eq!(
            (bridge.len(), rpc.len(), candidates.len()),
            (0, 0, 0),
            "empty rule broadened Bridge/RPC/auto-type"
        );
        assert_eq!(
            session
                .autotype_match_with_options(
                    "Dashboard · authorized.example",
                    &crate::config::AutoTypeMatchingSettings {
                        match_host: true,
                        ..Default::default()
                    }
                )
                .unwrap(),
            id
        );
        assert!(
            session
                .autotype_match_with_options(
                    "Unrelated public window",
                    &crate::config::AutoTypeMatchingSettings {
                        match_host: true,
                        ..Default::default()
                    }
                )
                .is_err(),
            "empty allow regex granted unrelated auto-type"
        );
    }
}

#[test]
fn empty_kprpc_block_regex_does_not_hide_legitimate_matches() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let id = entry_with_kprpc_config(
        &mut session,
        "Synthetic blank block",
        "https://authorized.example",
        serde_json::json!({"version":1,"regExBlockedURLs":[""]}),
    );
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    let bridge = session.logins_for("https://authorized.example", None);
    let rpc = session.find_logins(&["https://authorized.example".to_owned()], None, None, None);
    let candidates = session
        .autotype_match_candidates_with_options(
            "Dashboard · authorized.example",
            &crate::config::AutoTypeMatchingSettings {
                match_host: true,
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| {
            assert_eq!(e, "没有找到匹配的条目");
            Vec::new()
        });
    assert_eq!(
        (bridge.len(), rpc.len(), candidates.len()),
        (1, 1, 1),
        "empty block rule vetoed legitimate Bridge/RPC/auto-type"
    );
    assert_eq!(
        session
            .autotype_match_with_options(
                "Dashboard · authorized.example",
                &crate::config::AutoTypeMatchingSettings {
                    match_host: true,
                    ..Default::default()
                }
            )
            .unwrap(),
        id
    );
}

#[test]
fn kprpc_regex_empty_guard_preserves_meaningful_whitespace_and_explicit_wildcards() {
    assert!(!super::helpers::regex_matches(
        "",
        "https://unrelated.example"
    ));
    assert!(
        super::helpers::regex_matches(" ", "Window with spaces"),
        "whitespace pattern must not be trimmed away"
    );
    assert!(!super::helpers::regex_matches(
        " ",
        "https://unrelated.example"
    ));
    assert!(
        super::helpers::regex_matches(".*", "https://unrelated.example"),
        "explicit wildcard remains intentional"
    );
    assert!(!super::helpers::regex_matches(
        "[",
        "https://unrelated.example"
    ));
}

#[test]
fn kdbx_carriage_entry_history_groups_and_metadata_survive_save_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let old = "synthetic old\r\nline\rtab\t😀";
    let new = "synthetic new\r\nline\rtab\t😀";
    let input = |text: &str| {
        let mut value = entry_input(ROOT_GROUP_UUID, text, text, text, text);
        value.notes = text.into();
        value.custom_fields = vec![
            CustomField {
                name: "Plain\r\nlabel".into(),
                value: text.into(),
                protected: false,
            },
            CustomField {
                name: "Hidden".into(),
                value: text.into(),
                protected: true,
            },
            CustomField {
                name: "Literal".into(),
                value: "literal &#xD; &amp; <tag>".into(),
                protected: false,
            },
        ];
        value
    };
    let state = session.add_entry(&input(old)).unwrap();
    let id = state.root.entries[0].uuid.clone();
    session.update_entry(&id, &input(new)).unwrap();
    let state = session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.into()),
            name: new.into(),
            icon: None,
        })
        .unwrap();
    let group_id = state.root.children[0].uuid.clone();
    session
        .update_group_meta(ROOT_GROUP_UUID, Some(new.into()), None, None)
        .unwrap();
    session
        .update_group_meta(&group_id, Some(new.into()), None, None)
        .unwrap();
    session.require_db_mut().unwrap().meta.database_description = Some(new.into());
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.get_entry_password(&id).unwrap(), new);
    let db = session.require_db().unwrap();
    let entry = db.entry(parse_entry_id(&id).unwrap()).unwrap();
    let historical = entry.historical(0).unwrap();
    let mut mismatches = 0;
    for (version, expected) in [(&entry, new), (&historical, old)] {
        assert_eq!(version.fields[FIELD_PASSWORD].get(), expected);
        assert!(version.fields[FIELD_PASSWORD].is_protected());
        assert_eq!(version.fields["Hidden"].get(), expected);
        assert!(version.fields["Hidden"].is_protected());
        assert_eq!(version.fields["Literal"].get(), "literal &#xD; &amp; <tag>");
        for name in [
            FIELD_TITLE,
            FIELD_USERNAME,
            FIELD_URL,
            FIELD_NOTES,
            "Plain\r\nlabel",
        ] {
            mismatches += usize::from(version.get(name) != Some(expected));
        }
    }
    let group = db
        .group(super::helpers::parse_group_id(&group_id).unwrap())
        .unwrap();
    mismatches += usize::from(group.name != new);
    mismatches += usize::from(group.notes.as_deref() != Some(new));
    mismatches += usize::from(db.root().notes.as_deref() != Some(new));
    mismatches += usize::from(db.meta.database_description.as_deref() != Some(new));
    assert_eq!(
        mismatches, 0,
        "ordinary current/history/group/meta CR content was changed"
    );
}

#[test]
fn kdbx_carriage_bitwarden_command_wire_import_survives_save_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let expected = "synthetic\r\nline\rtab\t😀";
    let text = serde_json::json!({"items":[{"type":1,"name":expected,"notes":expected,
        "login":{"username":expected,"password":expected},
        "fields":[{"name":"Plain","value":expected,"type":0},{"name":"Hidden","value":expected,"type":1}]}]}).to_string();
    let rows = crate::commands::parse_bitwarden_json(text).unwrap();
    let mut wire = serde_json::to_value(&rows[0]).unwrap();
    wire["groupUuid"] = serde_json::json!(ROOT_GROUP_UUID);
    wire["attachments"] = serde_json::json!([]);
    let input: ImportEntryInput = serde_json::from_value(wire).unwrap();
    let state = session.import_entries(&[input]).unwrap();
    let id = state.root.entries[0].uuid.clone();
    session.save().unwrap();
    session.close();
    session.open(&path, "master-password", None).unwrap();
    assert_eq!(session.get_entry_password(&id).unwrap(), expected);
    let entry = session
        .require_db()
        .unwrap()
        .entry(parse_entry_id(&id).unwrap())
        .unwrap();
    assert_eq!(entry.fields["Bitwarden Hidden"].get(), expected);
    assert!(entry.fields["Bitwarden Hidden"].is_protected());
    let mut mismatches = 0;
    for name in [FIELD_TITLE, FIELD_USERNAME, FIELD_NOTES, "Bitwarden Plain"] {
        mismatches += usize::from(entry.get(name) != Some(expected));
    }
    assert_eq!(
        mismatches, 0,
        "valid imported CR strings were changed by KDBX persistence"
    );
}

#[test]
fn kdbx_whitespace_entry_values_and_history_survive_native_save_reopen() {
    let mut mismatches = 0;
    for expected in [" ", "\t", "\n", "\r", " \t\r\n ", "\u{a0}\u{2003}"] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let input = |text: &str| {
            let mut value = entry_input(ROOT_GROUP_UUID, "Synthetic", text, text, text);
            value.notes = text.into();
            value.custom_fields = vec![
                CustomField {
                    name: "Plain".into(),
                    value: text.into(),
                    protected: false,
                },
                CustomField {
                    name: "Hidden".into(),
                    value: text.into(),
                    protected: true,
                },
            ];
            value
        };
        let state = session.add_entry(&input(expected)).unwrap();
        let id = state.root.entries[0].uuid.clone();
        let current = format!("{expected}{expected}");
        session.update_entry(&id, &input(&current)).unwrap();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let entry = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(&id).unwrap())
            .unwrap();
        let historical = entry.historical(0).unwrap();
        assert_eq!(historical.fields[FIELD_PASSWORD].get(), expected);
        assert!(historical.fields[FIELD_PASSWORD].is_protected());
        assert_eq!(historical.fields["Hidden"].get(), expected);
        assert!(historical.fields["Hidden"].is_protected());
        assert_eq!(entry.fields[FIELD_PASSWORD].get(), &current);
        assert!(entry.fields[FIELD_PASSWORD].is_protected());
        assert_eq!(entry.fields["Hidden"].get(), &current);
        assert!(entry.fields["Hidden"].is_protected());
        for name in [FIELD_USERNAME, FIELD_URL, FIELD_NOTES, "Plain"] {
            mismatches += usize::from(entry.get(name) != Some(current.as_str()));
            mismatches += usize::from(historical.get(name) != Some(expected));
        }
    }
    assert_eq!(
        mismatches, 0,
        "whitespace-only historical values were emptied after persistence"
    );
}

#[test]
fn kdbx_whitespace_original_registry_fixture_survives_native_open_and_rewrite() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("external.kdbx");
    std::fs::write(
        &path,
        include_bytes!("../../../tests/fixtures/kdbx-whitespace.kdbx"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    let mut mismatches = 0;
    for rewrite in [false, true] {
        if rewrite {
            session.save().unwrap();
            session.close();
            session.open(&path, "synthetic-only", None).unwrap();
        }
        let db = session.require_db().unwrap();
        let root = db.root();
        for (index, expected) in [
            " ",
            "\t",
            "\n",
            " \t\n ",
            "\u{a0}\u{2003}",
            "",
            "synthetic normal",
        ]
        .iter()
        .enumerate()
        {
            let title = format!("Synthetic {index}");
            let entry = root
                .entries()
                .find(|entry| entry.get(FIELD_TITLE) == Some(title.as_str()))
                .unwrap();
            assert_eq!(entry.fields["ProtectedControl"].get(), expected);
            assert!(entry.fields["ProtectedControl"].is_protected());
            for name in [
                FIELD_USERNAME,
                FIELD_PASSWORD,
                FIELD_URL,
                FIELD_NOTES,
                "Plain",
            ] {
                assert!(!entry.fields[name].is_protected());
                mismatches += usize::from(entry.get(name) != Some(*expected));
            }
        }
    }
    assert_eq!(
        mismatches, 0,
        "valid external whitespace values were emptied by native open/rewrite"
    );
}

fn kdbx_scalar_import_input(plain: &str, protected: &str) -> ImportEntryInput {
    let text = serde_json::json!({"items":[{"type":1,"name":"Synthetic scalar","notes":plain,
        "login":{"username":plain,"password":protected},
        "fields":[{"name":"Plain","value":plain,"type":0},{"name":"Hidden","value":protected,"type":1}]}]}).to_string();
    let rows = crate::commands::parse_bitwarden_json(text).unwrap();
    let mut wire = serde_json::to_value(&rows[0]).unwrap();
    wire["groupUuid"] = serde_json::json!(ROOT_GROUP_UUID);
    wire["attachments"] = serde_json::json!([]);
    serde_json::from_value(wire).unwrap()
}

#[test]
fn kdbx_scalar_bitwarden_save_rejects_invalid_xml_atomically() {
    for scalar in [0u32, 1, 8, 11, 12, 14, 31, 0xfffe, 0xffff] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let previous = std::fs::read(&path).unwrap();
        let expected = format!("synthetic{}tail", char::from_u32(scalar).unwrap());
        let state = session
            .import_entries(&[kdbx_scalar_import_input(&expected, &expected)])
            .unwrap();
        let id = state.root.entries[0].uuid.clone();
        let error = session.save().unwrap_err();
        assert!(error.contains("not allowed in XML 1.0"));
        assert!(!error.contains(&expected));
        assert!(session.snapshot().unwrap().dirty);
        assert_eq!(std::fs::read(&path).unwrap(), previous);
        let loaded = Database::parse(
            &previous,
            DatabaseKey::new().with_password("master-password"),
        )
        .unwrap();
        assert_eq!(loaded.root().entries().count(), 0);
        let entry = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(&id).unwrap())
            .unwrap();
        for field in [FIELD_USERNAME, FIELD_NOTES, "Bitwarden Plain"] {
            assert_eq!(entry.get(field), Some(expected.as_str()));
        }
        for field in [FIELD_PASSWORD, "Bitwarden Hidden"] {
            assert_eq!(entry.fields[field].get(), &expected);
            assert!(entry.fields[field].is_protected());
        }
    }
}

#[test]
fn kdbx_scalar_legal_and_protected_values_survive_native_save_reopen() {
    for scalar in [
        0u32, 1, 8, 11, 12, 14, 31, 0xfffe, 0xffff, 9, 10, 13, 0x85, 0x1fffe, 0x10ffff,
    ] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let expected = format!("synthetic{}tail", char::from_u32(scalar).unwrap());
        let plain = if [9, 10, 13, 0x85, 0x1fffe, 0x10ffff].contains(&scalar) {
            expected.as_str()
        } else {
            "synthetic ordinary"
        };
        let state = session
            .import_entries(&[kdbx_scalar_import_input(plain, &expected)])
            .unwrap();
        let id = state.root.entries[0].uuid.clone();
        session.save().unwrap();
        session.close();
        session.open(&path, "master-password", None).unwrap();
        let entry = session
            .require_db()
            .unwrap()
            .entry(parse_entry_id(&id).unwrap())
            .unwrap();
        for field in [FIELD_USERNAME, FIELD_NOTES, "Bitwarden Plain"] {
            assert_eq!(entry.get(field), Some(plain));
        }
        for field in [FIELD_PASSWORD, "Bitwarden Hidden"] {
            assert_eq!(entry.fields[field].get(), &expected);
            assert!(entry.fields[field].is_protected());
        }
    }
}

#[test]
fn kdbx_scalar_historical_invalid_text_prevents_publication_without_losing_edits() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let previous = std::fs::read(&path).unwrap();
    let mut input = entry_input(ROOT_GROUP_UUID, "Synthetic history", "", "", "");
    input.notes = "synthetic\0history".into();
    let state = session.add_entry(&input).unwrap();
    let id = state.root.entries[0].uuid.clone();
    input.notes = "synthetic corrected".into();
    session.update_entry(&id, &input).unwrap();
    assert!(session
        .save()
        .unwrap_err()
        .contains("not allowed in XML 1.0"));
    assert_eq!(std::fs::read(&path).unwrap(), previous);
    assert!(session.snapshot().unwrap().dirty);
    let entry = session
        .require_db()
        .unwrap()
        .entry(parse_entry_id(&id).unwrap())
        .unwrap();
    assert_eq!(entry.get(FIELD_NOTES), Some("synthetic corrected"));
    assert_eq!(
        entry.historical(0).unwrap().get(FIELD_NOTES),
        Some("synthetic\0history")
    );
}

/// The KeePass "Password Modified (Based on History)" column: walk history
/// newest→oldest while the password is unchanged; the first differing
/// snapshot marks the change. `lastAccessTime` comes straight from Times.
#[test]
fn snapshot_exposes_last_access_and_password_mod_time_from_history() {
    use chrono::NaiveDate;
    use keepass::db::History;

    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let added = session
        .add_entry(&EntryInput {
            group_uuid: ROOT_GROUP_UUID.to_owned(),
            title: "History".into(),
            username: "u".into(),
            password: "current".into(),
            url: String::new(),
            notes: String::new(),
            totp: None,
            expires: None,
            custom_icon: None,
            custom_icon_fallback: None,
            icon: Some(None),
            color: None,
            tags: None,
            custom_fields: vec![],
            attachments: vec![],
        })
        .unwrap();
    let uuid = added.root.entries[0].uuid.clone();

    let at = |day: u32| {
        NaiveDate::from_ymd_opt(2026, 1, day)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
    };
    let id = parse_entry_id(&uuid).unwrap();
    {
        let db = session.require_db_mut().unwrap();
        let base = db.entry(id).unwrap().clone();
        // Snapshots: h1(3) has the OLD password, h2(5)/h3(7) carry the current
        // one. The helper sorts by time then walks newest→oldest while the
        // password matches, so the change is dated at the oldest matching
        // snapshot (5), not at the differing one (3).
        let mut h1 = base.clone();
        h1.set_unprotected(FIELD_PASSWORD, "previous");
        h1.times.last_modification = Some(at(3));
        let mut h2 = base.clone();
        h2.set_unprotected(FIELD_PASSWORD, "current");
        h2.times.last_modification = Some(at(5));
        let mut h3 = base.clone();
        h3.set_unprotected(FIELD_PASSWORD, "current");
        h3.times.last_modification = Some(at(7));
        let mut h = History::default();
        h.add_entry(h1);
        h.add_entry(h2);
        h.add_entry(h3);

        let mut entry = db.entry_mut(id).unwrap();
        entry.times.last_access = Some(at(10));
        entry.times.last_modification = Some(at(9));
        entry.history = Some(h);
    }
    let state = session.snapshot().unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert_eq!(entry.last_access.as_deref(), Some("2026-01-10T12:00:00Z"));
    assert_eq!(
        entry.last_password_mod.as_deref(),
        Some("2026-01-05T12:00:00Z")
    );

    // With no history the fallback is the entry's own last modification.
    {
        let db = session.require_db_mut().unwrap();
        db.entry_mut(id).unwrap().history = None;
        session.bump_revision();
    }
    let state = session.snapshot().unwrap();
    let entry = state.root.entries.iter().find(|e| e.uuid == uuid).unwrap();
    assert_eq!(
        entry.last_password_mod.as_deref(),
        Some("2026-01-09T12:00:00Z")
    );
}
