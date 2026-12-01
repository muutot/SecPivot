//! Synthetic encrypted export, source invariance and destination admission.
use super::*;
use keepass::{
    config::{CompressionConfig, KdfConfig, OuterCipherConfig},
    db::{EntryId, GroupId, Value},
    DatabaseKey,
};
use sha2::{Digest, Sha256};
use std::{io::Cursor, path::PathBuf};

const SOURCE_PASSWORD: &str = "synthetic-source-export-only";
const OUTPUT_PASSWORD: &str = "synthetic-output-export-only";
const SOURCE_KEYFILE: &[u8] = &[37; 32];
const OUTPUT_KEYFILE: &[u8] = &[83; 32];
fn gid(n: u128) -> GroupId {
    GroupId::from_uuid(uuid::Uuid::from_u128(n))
}
fn eid(n: u128) -> EntryId {
    EntryId::from_uuid(uuid::Uuid::from_u128(n))
}
fn group(n: u128) -> XmlExportScope {
    XmlExportScope::Group {
        uuid: gid(n).uuid().to_string(),
    }
}
fn entries(ids: &[u128]) -> XmlExportScope {
    XmlExportScope::Entries {
        uuids: ids.iter().map(|n| eid(*n).uuid().to_string()).collect(),
    }
}
fn fixture() -> VaultSession {
    let mut session = super::scoped_export_tests::fixture();
    session.password = Some(SOURCE_PASSWORD.into());
    session.keyfile = Some(SOURCE_KEYFILE.to_vec());
    session.dirty = true;
    session.revision = 9;
    session.status_revision = 4;
    session.history_lifetime = uuid::Uuid::new_v4();
    session.local_base_hash = Some([19; 32]);
    session.path = Some("C:/synthetic/source-export.kdbx".into());
    let db = session.require_db_mut().unwrap();
    db.config.kdf_config = KdfConfig::Aes { rounds: 1 };
    db.meta.master_key_changed = Some(keepass::db::Times::epoch());
    db.deleted_objects.insert(
        uuid::Uuid::from_u128(999),
        Some(keepass::db::Times::epoch()),
    );
    // Clone while a real tracked attachment lease is live to construct a legacy orphan.
    let id = db.root_mut().add_entry_with_id(eid(108)).unwrap().id();
    db.entry_mut(id).unwrap().add_attachment(
        "orphan.bin",
        Value::unprotected(b"synthetic-orphan-export".to_vec()),
    );
    let copy = {
        let mut entry = db.entry_mut(id).unwrap();
        let mut tracked = entry.track_changes();
        tracked.as_mut().remove_attachment_by_name("orphan.bin");
        tracked.as_mut().database_mut().clone()
    };
    session.db = Some(copy);
    session
}
fn key(password: &str, keyfile: Option<&[u8]>) -> DatabaseKey {
    helpers::build_database_key(password, keyfile).unwrap()
}
fn reopen(bytes: &[u8], password: &str, keyfile: Option<&[u8]>) -> keepass::Database {
    keepass::Database::open(&mut Cursor::new(bytes), key(password, keyfile)).unwrap()
}
fn order(db: &keepass::Database) -> Vec<uuid::Uuid> {
    fn visit(db: &keepass::Database, id: GroupId, result: &mut Vec<uuid::Uuid>) {
        let group = db.group(id).unwrap();
        result.extend(group.entry_ids().map(|id| id.uuid()));
        for child in group.groups() {
            visit(db, child.id(), result);
        }
    }
    let mut result = Vec::new();
    visit(db, db.root().id(), &mut result);
    result
}
fn assert_unchanged(
    session: &VaultSession,
    db: &keepass::Database,
    origin: (uuid::Uuid, u64, [u8; 32]),
    password: Option<&str>,
    keyfile: Option<&[u8]>,
) {
    assert!(
        session.require_db().unwrap() == db,
        "source database unchanged"
    );
    assert!(
        session.password.as_deref() == password,
        "source password unchanged"
    );
    assert!(
        session.keyfile.as_deref() == keyfile,
        "source keyfile unchanged"
    );
    assert_eq!(session.source_read_origin().unwrap(), origin);
    assert!(session.dirty);
    assert_eq!(session.status_revision, 4);
}
#[test]
fn encrypted_export_scopes_reopen_real_kdbx_with_source_order_resources_and_no_mutation() {
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let origin = session.source_read_origin().unwrap();
    for parents in [false, true] {
        for (scope, expected) in [
            (
                XmlExportScope::All {},
                vec![101, 108, 102, 103, 107, 104, 106, 105],
            ),
            (group(1), vec![101, 108, 102, 103, 107, 104, 106, 105]),
            (group(3), vec![103, 107, 104]),
            (group(5), vec![]),
            (entries(&[104, 103, 103]), vec![103, 104]),
            (entries(&[101]), vec![101]),
        ] {
            let bytes = session
                .export_scoped_kdbx_content(&scope, parents, None)
                .unwrap();
            assert_eq!(&bytes[..8], &[3, 217, 162, 154, 103, 251, 75, 181]);
            let db = reopen(&bytes, SOURCE_PASSWORD, Some(SOURCE_KEYFILE));
            assert_eq!(
                order(&db),
                expected
                    .iter()
                    .map(|n| uuid::Uuid::from_u128(*n))
                    .collect::<Vec<_>>()
            );
            let whole = matches!(&scope, XmlExportScope::All {})
                || matches!(&scope,XmlExportScope::Group{uuid} if uuid==&gid(1).uuid().to_string());
            assert_eq!(db.deleted_objects.len(), usize::from(whole));
            if whole || parents {
                assert_eq!(db.root().id(), gid(1));
            } else {
                match &scope {
                    XmlExportScope::Group { uuid } => assert_eq!(
                        db.root().id(),
                        GroupId::from_uuid(uuid::Uuid::parse_str(uuid).unwrap())
                    ),
                    XmlExportScope::Entries { .. } => assert_eq!(db.root().name, "Entries"),
                    _ => unreachable!(),
                }
            }
            if expected.contains(&103) {
                let current = db.entry(eid(103)).unwrap();
                assert!(
                    current.get("Password") == Some("synthetic-current\r\n😀"),
                    "current protected field fidelity"
                );
                assert!(
                    current.get("Empty secret") == Some(""),
                    "empty protected field fidelity"
                );
                assert!(
                    current.get("Notes")
                        == Some("{REF:P@I:00000000000000000000000000000069}{S:PIN}{TOTP}"),
                    "references remain literal"
                );
                assert!(current.fields["Password"].is_protected());
                assert!(
                    current.attachment_by_name("new.bin").unwrap().data.get()
                        == &vec![0, 255, 13, 10]
                );
                assert!(current
                    .attachment_by_name("empty.bin")
                    .unwrap()
                    .data
                    .get()
                    .is_empty());
                let old = current.historical(0).unwrap();
                assert!(old.get("Password") == Some("synthetic-previous"));
                assert!(
                    old.attachment_by_name("old.bin").unwrap().data.get() == &vec![1, 2, 3, 255]
                );
                assert!(current.custom_icon().is_some());
            }
            if whole {
                assert_eq!(db.num_attachments(), before.num_attachments());
                assert_eq!(db.num_custom_icons(), before.num_custom_icons());
            } else if expected.contains(&103) {
                assert_eq!(db.num_attachments(), 3);
                assert!(db.entry(eid(105)).is_none());
            }
            if matches!(&scope,XmlExportScope::Group{uuid} if uuid==&gid(3).uuid().to_string()) {
                assert!(db.group(gid(5)).unwrap().entries().next().is_none());
                if parents {
                    assert!(db.group(gid(2)).unwrap().entries().next().is_none());
                    assert!(db.group(gid(6)).is_none());
                }
            }
            assert_unchanged(
                &session,
                &before,
                origin,
                Some(SOURCE_PASSWORD),
                Some(SOURCE_KEYFILE),
            );
        }
    }
}
#[test]
fn encrypted_export_output_password_keyfile_and_composite_keys_never_adopt_and_wrong_keys_refuse() {
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let origin = session.source_read_origin().unwrap();
    for output in [
        None,
        Some((OUTPUT_PASSWORD, None)),
        Some(("", Some(OUTPUT_KEYFILE))),
        Some((OUTPUT_PASSWORD, Some(OUTPUT_KEYFILE))),
    ] {
        let bytes = session
            .export_scoped_kdbx_content(&group(3), true, output)
            .unwrap();
        let (password, keyfile) = output.unwrap_or((SOURCE_PASSWORD, Some(SOURCE_KEYFILE)));
        let exported = reopen(&bytes, password, keyfile);
        assert_eq!(
            order(&exported),
            vec![eid(103).uuid(), eid(107).uuid(), eid(104).uuid()]
        );
        assert!(keepass::Database::open(
            &mut Cursor::new(&bytes),
            key("synthetic-wrong-key", keyfile)
        )
        .is_err());
        if output.is_some() {
            assert!(keepass::Database::open(
                &mut Cursor::new(&bytes),
                key(SOURCE_PASSWORD, Some(SOURCE_KEYFILE))
            )
            .is_err());
            assert!(exported.meta.master_key_changed > before.meta.master_key_changed);
        } else {
            assert_eq!(
                exported.meta.master_key_changed,
                before.meta.master_key_changed
            );
        }
        assert_unchanged(
            &session,
            &before,
            origin,
            Some(SOURCE_PASSWORD),
            Some(SOURCE_KEYFILE),
        );
    }
    assert!(session
        .export_scoped_kdbx_content(&XmlExportScope::All {}, false, Some(("", None)))
        .is_err());
}
#[test]
fn encrypted_export_preserves_cipher_kdf_compression_and_emits_kdbx41() {
    for cipher in [
        OuterCipherConfig::AES256,
        OuterCipherConfig::Twofish,
        OuterCipherConfig::ChaCha20,
    ] {
        for compression in [CompressionConfig::None, CompressionConfig::GZip] {
            let mut session = fixture();
            let db = session.require_db_mut().unwrap();
            db.config.outer_cipher_config = cipher.clone();
            db.config.compression_config = compression.clone();
            db.config.version = keepass::config::DatabaseVersion::KDB4(0);
            let expected = db.config.clone();
            let bytes = session
                .export_scoped_kdbx_content(&XmlExportScope::All {}, false, None)
                .unwrap();
            assert_eq!(
                u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
                0x00040001
            );
            let actual = reopen(&bytes, SOURCE_PASSWORD, Some(SOURCE_KEYFILE));
            assert_eq!(
                actual.config.outer_cipher_config,
                expected.outer_cipher_config
            );
            assert_eq!(actual.config.kdf_config, expected.kdf_config);
            assert_eq!(
                actual.config.compression_config,
                expected.compression_config
            );
            assert_eq!(session.require_db().unwrap().config, expected);
        }
    }
}
#[test]
fn encrypted_export_invalid_scope_and_missing_resources_refuse_without_fallback_or_source_mutation()
{
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let origin = session.source_read_origin().unwrap();
    for scope in [
        group(9999),
        XmlExportScope::Group {
            uuid: "malformed".into(),
        },
        entries(&[]),
        entries(&[103, 9999]),
        XmlExportScope::Entries {
            uuids: vec![eid(103).uuid().to_string(); 4097],
        },
    ] {
        assert!(session
            .export_scoped_kdbx_content(&scope, false, None)
            .is_err());
        assert_unchanged(
            &session,
            &before,
            origin,
            Some(SOURCE_PASSWORD),
            Some(SOURCE_KEYFILE),
        );
    }
    let mut corrupt = fixture();
    let db = corrupt.require_db_mut().unwrap();
    let mut entry = db.entry_mut(eid(103)).unwrap();
    let snapshot = (*entry).clone();
    entry.remove_attachment_by_name("new.bin");
    *entry = snapshot;
    let before = corrupt.require_db().unwrap().clone();
    assert!(corrupt
        .export_scoped_kdbx_content(&entries(&[103]), false, None)
        .is_err());
    assert!(corrupt.require_db().unwrap() == &before);
}
#[test]
fn encrypted_export_source_file_and_saved_hash_remain_identical_after_real_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-source.kdbx");
    let source = fixture();
    let mut bytes = Vec::new();
    source
        .require_db()
        .unwrap()
        .save(&mut bytes, key(SOURCE_PASSWORD, Some(SOURCE_KEYFILE)))
        .unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let keyfile = dir.path().join("synthetic-source.keyx");
    std::fs::write(&keyfile, SOURCE_KEYFILE).unwrap();
    let mut session = VaultSession::default();
    session
        .open(&path, SOURCE_PASSWORD, Some(&keyfile))
        .unwrap();
    session.dirty = true;
    session.revision = 9;
    session.status_revision = 4;
    let db = session.require_db().unwrap().clone();
    let origin = session.source_read_origin().unwrap();
    for parents in [false, true] {
        let exported = session
            .export_scoped_kdbx_content(
                &entries(&[103]),
                parents,
                Some((OUTPUT_PASSWORD, Some(OUTPUT_KEYFILE))),
            )
            .unwrap();
        reopen(&exported, OUTPUT_PASSWORD, Some(OUTPUT_KEYFILE));
        assert!(std::fs::read(&path).unwrap() == bytes);
        assert_unchanged(
            &session,
            &db,
            origin,
            Some(SOURCE_PASSWORD),
            Some(SOURCE_KEYFILE),
        );
    }
    assert!(session.local_base_hash == Some(Sha256::digest(&bytes).into()));
}
#[test]
fn encrypted_export_saved_master_key_policy_defaults_strict_bool_and_fresh_store_round_trip() {
    use crate::config::{AppConfig, ConfigStore};
    use serde_json::json;
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    for value in [json!({}), json!({"database":{}})] {
        std::fs::write(
            dir.path().join("conf/config.json"),
            serde_json::to_vec(&value).unwrap(),
        )
        .unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().database.export_master_key_spec);
    }
    for invalid in [json!(null), json!("true"), json!(1), json!([]), json!({})] {
        assert!(serde_json::from_value::<AppConfig>(
            json!({"database":{"exportMasterKeySpec":invalid}})
        )
        .is_err());
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for enabled in [true, false] {
        let mut config = store.get().unwrap();
        config.database.export_master_key_spec = enabled;
        store.set(config).unwrap();
        let fresh = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(fresh.encrypted_export_preferences().unwrap().1, enabled);
        assert_eq!(
            fresh.get().unwrap().database.export_master_key_spec,
            enabled
        );
    }
}
#[test]
fn encrypted_export_destination_rejects_open_sources_uris_bad_names_and_preserves_failed_write_bytes(
) {
    use super::export_destination::*;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("synthetic-source.kdbx");
    std::fs::write(&source, b"synthetic-existing-source").unwrap();
    let out = dir.path().join("synthetic-export.kdbx");
    let resolved = resolve_destination(&out).unwrap();
    assert!(refuse_open_sources(&resolved, std::slice::from_ref(&source)).is_ok());
    assert!(refuse_open_sources(
        &resolve_destination(&source).unwrap(),
        std::slice::from_ref(&source)
    )
    .is_err());
    for bad in [
        PathBuf::from("relative.kdbx"),
        PathBuf::from("content://synthetic/file"),
        dir.path().to_owned(),
        dir.path().join("missing/export.kdbx"),
    ] {
        assert!(resolve_destination(&bad).is_err());
    }
    let missing = dir.path().join("deleted-parent/source.kdbx");
    assert!(refuse_open_sources(&resolved, &[missing]).is_ok());
    let deleted = dir.path().join("deleted-file.kdbx");
    assert!(refuse_open_sources(&resolve_destination(&deleted).unwrap(), &[deleted]).is_err());
    #[cfg(windows)]
    {
        for name in ["export.kdbx.", "export.kdbx ", "export.kdbx:stream"] {
            assert!(resolve_destination(&dir.path().join(name)).is_err());
        }
        let unicode = dir.path().join("ÉxPort.kdbx");
        std::fs::write(&unicode, b"synthetic-unicode-source").unwrap();
        assert!(refuse_open_sources(
            &resolve_destination(&dir.path().join("éXPORT.kdbx")).unwrap(),
            &[unicode]
        )
        .is_err());
    }
    let before = std::fs::read(&source).unwrap();
    assert!(file_io::write_named(
        &dir.path().join("missing/export.kdbx"),
        b"synthetic-output",
        "synthetic"
    )
    .is_err());
    assert!(std::fs::read(&source).unwrap() == before);
}
#[test]
fn encrypted_export_destination_refuses_symbolic_target_when_host_permission_allows_creation() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("source.kdbx");
    let link = dir.path().join("link.kdbx");
    std::fs::write(&source, b"synthetic-source").unwrap();
    #[cfg(windows)]
    let result = std::os::windows::fs::symlink_file(&source, &link);
    #[cfg(unix)]
    let result = std::os::unix::fs::symlink(&source, &link);
    match result {
        Ok(()) => assert!(export_destination::resolve_destination(&link).is_err()),
        Err(error)
            if error.kind() == std::io::ErrorKind::PermissionDenied
                || (cfg!(windows) && error.raw_os_error() == Some(1314)) =>
        {
            eprintln!("Synthetic symlink creation unavailable; no symlink runtime evidence")
        }
        Err(_) => panic!("Synthetic symlink setup failed"),
    }
}
#[test]
#[ignore = "requires a new synthetic encrypted-export oracle directory"]
fn encrypted_export_emit_official_reopen_artifacts() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let root = PathBuf::from(std::env::var("SECPIVOT_ENCRYPTED_EXPORT_EVIDENCE_DIR").unwrap());
    std::fs::create_dir(&root).unwrap();
    let session = fixture();
    let source = zeroize::Zeroizing::new(session.export_xml_content().unwrap());
    std::fs::write(root.join("source.xml"), source.as_bytes()).unwrap();
    std::fs::write(root.join("source.keyx"), SOURCE_KEYFILE).unwrap();
    std::fs::write(root.join("output.keyx"), OUTPUT_KEYFILE).unwrap();
    let mut cases = Vec::new();
    for parents in [false, true] {
        for (name, scope, groups, entry_ids) in [
            ("all", XmlExportScope::All {}, vec![1], vec![]),
            ("group", group(3), vec![3], vec![]),
            ("empty", group(5), vec![5], vec![]),
            (
                "entries",
                entries(&[103, 104, 105]),
                vec![],
                vec![103, 104, 105],
            ),
        ] {
            for (mode, output) in [
                ("session", None),
                ("password", Some((OUTPUT_PASSWORD, None))),
                ("keyfile", Some(("", Some(OUTPUT_KEYFILE)))),
                ("composite", Some((OUTPUT_PASSWORD, Some(OUTPUT_KEYFILE)))),
            ] {
                let filename = format!("{name}-{parents}-{mode}.kdbx");
                let encrypted = session
                    .export_scoped_kdbx_content(&scope, parents, output)
                    .unwrap();
                std::fs::write(root.join(&filename), encrypted).unwrap();
                cases.push(serde_json::json!({"name":name,"parents":parents,"mode":mode,"native":filename,"groups":groups.iter().map(|n|STANDARD.encode(uuid::Uuid::from_u128(*n).as_bytes())).collect::<Vec<_>>(),"entries":entry_ids.iter().map(|n|STANDARD.encode(uuid::Uuid::from_u128(*n).as_bytes())).collect::<Vec<_>>() }));
            }
        }
    }
    std::fs::write(
        root.join("cases.json"),
        serde_json::to_vec_pretty(&cases).unwrap(),
    )
    .unwrap();
}
#[test]
fn encrypted_export_source_password_only_and_keyfile_only_sessions_reopen_without_adopting_new_keys(
) {
    for (password, keyfile) in [(Some(SOURCE_PASSWORD), None), (None, Some(SOURCE_KEYFILE))] {
        let mut session = fixture();
        session.password = password.map(str::to_owned);
        session.keyfile = keyfile.map(<[u8]>::to_vec);
        let before = session.require_db().unwrap().clone();
        let origin = session.source_read_origin().unwrap();
        let bytes = session
            .export_scoped_kdbx_content(&group(3), false, None)
            .unwrap();
        reopen(&bytes, password.unwrap_or_default(), keyfile);
        assert_unchanged(&session, &before, origin, password, keyfile);
    }
}
#[test]
fn encrypted_export_retains_aes_argon2d_and_argon2id_parameters() {
    for kdf in [
        KdfConfig::Aes { rounds: 7 },
        KdfConfig::Argon2 {
            iterations: 1,
            memory: 8192,
            parallelism: 1,
            version: argon2::Version::Version13,
        },
        KdfConfig::Argon2id {
            iterations: 1,
            memory: 8192,
            parallelism: 1,
            version: argon2::Version::Version13,
        },
    ] {
        let mut session = fixture();
        session.require_db_mut().unwrap().config.kdf_config = kdf.clone();
        let bytes = session
            .export_scoped_kdbx_content(&entries(&[103]), false, None)
            .unwrap();
        let loaded = reopen(&bytes, SOURCE_PASSWORD, Some(SOURCE_KEYFILE));
        assert_eq!(loaded.config.kdf_config, kdf);
        assert_eq!(session.require_db().unwrap().config.kdf_config, kdf);
    }
}
#[test]
fn encrypted_export_actual_registry_reserves_active_parked_and_save_local_mirrors() {
    use crate::remote::MemoryStorage;
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    let mut paths = Vec::new();
    for n in 0..3 {
        let path = dir.path().join(format!("synthetic-reserved-{n}.kdbx"));
        std::fs::write(&path, b"synthetic-reserved-bytes").unwrap();
        paths.push(path.clone());
        registry
            .open(&mut active, |fresh| {
                *fresh = fixture();
                fresh.path = Some(path.to_str().unwrap().into());
                if n == 2 {
                    fresh.remote = Some(RemoteTarget {
                        storage: std::sync::Arc::new(MemoryStorage::default()),
                        key: "folder/synthetic-mirror.kdbx".into(),
                        mode: RemoteMode::SaveLocal,
                        local_dir: dir.path().to_owned(),
                        backup_count: 0,
                        backup_template: crate::config::DEFAULT_BACKUP_TEMPLATE.into(),
                        base_hash: [23; 32],
                    });
                }
                Ok(fresh.state().unwrap().unwrap())
            })
            .unwrap();
    }
    let mirror = dir.path().join("synthetic-mirror.kdbx");
    std::fs::write(&mirror, b"synthetic-mirror").unwrap();
    let id = registry.active_id().unwrap();
    let before = active.require_db().unwrap().clone();
    registry
        .with_export_session(&mut active, &id, |_, reserved| {
            assert_eq!(reserved.len(), 3);
            for path in [&paths[0], &paths[1], &mirror] {
                let destination = export_destination::resolve_destination(path).unwrap();
                assert!(export_destination::refuse_open_sources(&destination, reserved).is_err());
            }
            assert!(export_destination::refuse_open_sources(
                &export_destination::resolve_destination(&dir.path().join("unrelated.kdbx"))
                    .unwrap(),
                reserved
            )
            .is_ok());
            Ok(())
        })
        .unwrap();
    assert!(active.require_db().unwrap() == &before);
}
#[cfg(windows)]
#[test]
fn encrypted_export_windows_short_path_identity_uses_actual_metadata_api_when_alias_available() {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;
    let dir = tempfile::tempdir().unwrap();
    let long = dir.path().join("Synthetic Export Source With Spaces.kdbx");
    std::fs::write(&long, b"synthetic-short-path-source").unwrap();
    let input: Vec<u16> = long.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut output = vec![0u16; 32768];
    let size =
        unsafe { GetShortPathNameW(input.as_ptr(), output.as_mut_ptr(), output.len() as u32) };
    assert!(size > 0 && (size as usize) < output.len());
    output.truncate(size as usize);
    let short = PathBuf::from(std::ffi::OsString::from_wide(&output));
    let resolved = export_destination::resolve_destination(&short).unwrap();
    assert!(
        export_destination::refuse_open_sources(&resolved, std::slice::from_ref(&long)).is_err()
    );
    if short == long {
        eprintln!("Synthetic filesystem has no short alias; 8.3 alias coverage unavailable");
    }
}
