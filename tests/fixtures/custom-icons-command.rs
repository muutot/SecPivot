//! Complete icon command/guard/permit/decoder bodies against synthetic session,
//! source watcher and IPC boundaries. Files live only in explicit TempDirs.
#![allow(dead_code)]
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::Duration;
use uuid::Uuid;

const ID: &str = "synthetic-session";
fn lifetime() -> Uuid {
    Uuid::from_u128(10)
}
fn icon_id(n: u128) -> String {
    Uuid::from_u128(n).to_string()
}
struct Block {
    started: tokio::sync::Notify,
    release: Mutex<Option<mpsc::Receiver<()>>>,
    done: AtomicBool,
}
impl Block {
    fn new() -> (Arc<Self>, mpsc::Sender<()>) {
        let (tx, rx) = mpsc::channel();
        (
            Arc::new(Self {
                started: tokio::sync::Notify::new(),
                release: Mutex::new(Some(rx)),
                done: AtomicBool::new(false),
            }),
            tx,
        )
    }
    fn run(&self) {
        self.started.notify_one();
        if let Some(rx) = self.release.lock().unwrap().take() {
            rx.recv_timeout(Duration::from_secs(5))
                .expect("bounded synthetic release");
        }
        self.done.store(true, Ordering::Release);
    }
}
mod config {
    use super::*;
    use serde::{Deserialize, Serialize};
    // PRODUCTION_GROUP_DUPLICATION_SETTINGS
    #[derive(Clone)]
    pub(crate) struct General {
        pub language: String,
    }
    #[derive(Clone)]
    pub(crate) struct Database {
        pub duplication: EntryDuplicationSettings,
    }
    #[derive(Clone)]
    pub(crate) struct Settings {
        pub general: General,
        pub database: Database,
    }
    pub(crate) struct ConfigStore {
        pub settings: Mutex<Settings>,
        pub reads: AtomicUsize,
        pub refuse: AtomicBool,
    }
    impl ConfigStore {
        pub(crate) fn get(&self) -> Result<Settings, String> {
            self.reads.fetch_add(1, Ordering::AcqRel);
            if self.refuse.load(Ordering::Acquire) {
                return Err("synthetic persisted config refusal".into());
            }
            Ok(self.settings.lock().unwrap().clone())
        }
    }
    pub(crate) static STORE: std::sync::LazyLock<ConfigStore> =
        std::sync::LazyLock::new(|| ConfigStore {
            settings: Mutex::new(Settings {
                general: General {
                    language: "en".into(),
                },
                database: Database {
                    duplication: EntryDuplicationSettings::default(),
                },
            }),
            reads: AtomicUsize::new(0),
            refuse: AtomicBool::new(false),
        });
}
mod vault {
    // PRODUCTION_SEQUENCE_DTO
    // PRODUCTION_CUSTOM_DATA_DTO
    pub(crate) mod group_properties {
        use super::CustomDataEntry;
        use chrono::{Datelike, NaiveDateTime, Timelike};
        use std::collections::HashSet;
        use uuid::Uuid;
        // PRODUCTION_GROUP_PROPERTY_TYPES
    }
    use super::*;
    pub(crate) use group_properties::{GroupPropertiesOffer, GroupPropertiesPatch};
    use std::sync::Condvar;
    use std::time::Instant;
    // PRODUCTION_PERSISTENCE_GATE
    pub(crate) struct SessionEndSignal(Arc<AtomicBool>);
    impl SessionEndSignal {
        pub(crate) fn is_pending(&self) -> bool {
            self.0.load(Ordering::Acquire)
        }
    }
    pub(crate) mod open_file {
        pub(crate) const CANCELLED: &str = "synthetic-source-cancelled";
    }
    pub(crate) struct VaultSessions {
        persistence: Arc<PersistenceGate>,
        active: Mutex<String>,
        ended: Mutex<Arc<AtomicBool>>,
        closing: AtomicBool,
        pub(crate) watched: AtomicBool,
        pub(crate) reserved: Mutex<Vec<std::path::PathBuf>>,
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                persistence: Arc::default(),
                active: Mutex::new(ID.into()),
                ended: Mutex::new(Arc::new(AtomicBool::new(true))),
                closing: AtomicBool::new(false),
                watched: AtomicBool::new(false),
                reserved: Mutex::new(Vec::new()),
            }
        }
    }
    impl VaultSessions {
        // PRODUCTION_ASYNC_ACQUISITION
        pub(crate) fn active_id(&self) -> Option<String> {
            Some(self.active.lock().unwrap().clone())
        }
        pub(crate) fn is_closing(&self) -> bool {
            self.closing.load(Ordering::Acquire)
        }
        pub(crate) fn watch_active_end(
            &self,
            _callback: impl FnOnce() + Send + 'static,
        ) -> Arc<SessionEndSignal> {
            self.watched.store(true, Ordering::Release);
            Arc::new(SessionEndSignal(self.ended.lock().unwrap().clone()))
        }
        pub(crate) fn switch(&self, id: &str) {
            self.ended.lock().unwrap().store(false, Ordering::Release);
            *self.ended.lock().unwrap() = Arc::new(AtomicBool::new(true));
            *self.active.lock().unwrap() = id.into();
        }
        pub(crate) fn busy(&self) -> bool {
            *self.persistence.busy.lock().unwrap()
        }
        pub(crate) fn persistence_owners(&self) -> usize {
            Arc::strong_count(&self.persistence)
        }
        pub(crate) fn with_export_session<T>(
            &self,
            active: &mut VaultSession,
            id: &str,
            job: impl FnOnce(&mut VaultSession, &[std::path::PathBuf]) -> Result<T, String>,
        ) -> Result<T, String> {
            if self.active_id().as_deref() != Some(id) {
                return Err("synthetic parked refusal".into());
            }
            job(active, &self.reserved.lock().unwrap())
        }
    }
    #[derive(Debug, serde::Serialize)]
    pub(crate) struct CustomIconCatalog {
        token: String,
        revision: u64,
        icons: Vec<String>,
    }
    #[derive(Debug, serde::Serialize)]
    pub(crate) struct EntryQuickEditResult {
        changed: usize,
    }
    #[derive(Debug, serde::Serialize)]
    pub(crate) struct CustomIconImportResult {
        uuids: Vec<String>,
    }
    #[derive(Debug, PartialEq)]
    pub(crate) enum EntryIconSelection {
        BuiltIn { index: u32 },
        Custom { uuid: String },
    }
    #[derive(serde::Serialize)]
    pub struct VaultState;
    pub type MutationDelta = serde_json::Value;
    #[derive(serde::Serialize)]
    pub struct EntryQuickEditOffer {
        pub token: String,
        pub revision: u64,
    }
    // PRODUCTION_ENTRY_REORDER_TYPES
    // PRODUCTION_GROUP_BATCH_TYPES
    // PRODUCTION_GROUP_REORDER_TYPES
    pub(crate) struct VaultSession {
        pub(crate) revision: u64,
        pub(crate) lifetime: Uuid,
        pub(crate) readonly: bool,
        pub(crate) inputs: Vec<(String, Vec<u8>)>,
        pub(crate) names: Vec<Option<String>>,
        pub(crate) publications: Arc<AtomicUsize>,
        pub(crate) requests: Vec<String>,
        pub(crate) outcome: u8,
    }
    impl Default for VaultSession {
        fn default() -> Self {
            Self {
                revision: 7,
                lifetime: lifetime(),
                readonly: false,
                inputs: Vec::new(),
                names: Vec::new(),
                publications: Arc::default(),
                requests: Vec::new(),
                outcome: 0,
            }
        }
    }
    impl VaultSession {
        pub(crate) fn auto_type_sequence_suggestions(
            &self,
            id: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<AutoTypeSequenceSuggestions, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            if id != "root" && Uuid::parse_str(id).is_err() {
                return Err("synthetic missing source".into());
            }
            if self.outcome == 1 {
                return Err("synthetic domain refusal".into());
            }
            if self.outcome == 2 {
                panic!("synthetic domain unwind");
            }
            Ok(AutoTypeSequenceSuggestions {
                revision,
                group_uuid: icon_id(2),
                group_sequence: " raw ".into(),
                sequences: vec![
                    "{USERNAME}{TAB}{PASSWORD}{ENTER}".into(),
                    "{PASSWORD}".into(),
                    " raw ".into(),
                ],
            })
        }
        pub(crate) fn group_properties_offer(
            &self,
            id: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<GroupPropertiesOffer, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            if id != "root" && Uuid::parse_str(id).is_err() {
                return Err("synthetic missing group".into());
            }
            Ok(GroupPropertiesOffer {
                token: token.to_string(),
                revision,
                group: group_properties::GroupPropertyValues {
                    uuid: icon_id(2),
                    name: " exact group ".into(),
                    notes: None,
                    tags: vec!["one".into(), "one".into()],
                    inherited_tags: Vec::new(),
                    searching_setting: None,
                    expiry_enabled: None,
                    expiry: Some("2026-01-02T03:04:05.123456789Z".into()),
                    auto_type_setting: None,
                    auto_type_sequence: Some(" ".into()),
                    searching_inherited: false,
                    auto_type_inherited: true,
                    auto_type_inherited_sequence: "parent".into(),
                    icon_index: Some(7),
                    custom_icon: None,
                    custom_data: vec![CustomDataEntry {
                        key: String::new(),
                        value: None,
                        binary: Some(String::new()),
                        modified: Some("2026-01-02T03:04:05.123456789Z".into()),
                    }],
                },
            })
        }
        pub(crate) fn update_group_properties(
            &mut self,
            id: &str,
            patch: &GroupPropertiesPatch,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            group_properties::validate_group_properties_patch(patch)?;
            if id != "root" && Uuid::parse_str(id).is_err() {
                return Err("synthetic missing group".into());
            }
            self.mutate(format!("properties:{id}"))
        }

        pub(crate) fn custom_icon_catalog_origin(&self, revision: u64) -> Result<Uuid, String> {
            if self.revision != revision || self.lifetime.is_nil() {
                Err("synthetic revision refusal".into())
            } else {
                Ok(self.lifetime)
            }
        }
        pub(crate) fn check_entry_quick_edit_origin(
            &self,
            revision: u64,
            token: Uuid,
        ) -> Result<(), String> {
            if self.readonly || self.custom_icon_catalog_origin(revision)? != token {
                Err("synthetic writable origin refusal".into())
            } else {
                Ok(())
            }
        }
        fn mutate(&mut self, request: String) -> Result<EntryQuickEditResult, String> {
            self.requests.push(request);
            match self.outcome {
                1 => return Err("synthetic publication refusal".into()),
                2 => panic!("synthetic publication panic"),
                _ => {}
            }
            self.publications.fetch_add(1, Ordering::AcqRel);
            Ok(EntryQuickEditResult { changed: 1 })
        }
        pub(crate) fn get_custom_icon_catalog(
            &self,
            revision: u64,
            token: Uuid,
        ) -> Result<CustomIconCatalog, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            Ok(CustomIconCatalog {
                token: token.to_string(),
                revision,
                icons: self.inputs.iter().map(|i| i.0.clone()).collect(),
            })
        }
        pub(crate) fn rename_custom_icon(
            &mut self,
            id: &str,
            name: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("rename:{id}:{name}"))
        }
        pub(crate) fn delete_custom_icons(
            &mut self,
            ids: &[String],
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("delete:{ids:?}"))
        }
        pub(crate) fn sort_groups(
            &mut self,
            id: &str,
            scope: GroupSort,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!(
                "sort:{id}:{}",
                match scope {
                    GroupSort::Children => "children",
                    GroupSort::Recursive => "recursive",
                }
            ))
        }
        pub(crate) fn move_group_previous_parent(
            &mut self,
            id: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("previous:{id}"))
        }
        pub(crate) fn duplicate_group(
            &mut self,
            id: &str,
            options: &crate::config::EntryDuplicationSettings,
            suffix: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<GroupDuplicationResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!(
                "duplicate:{id}:{suffix}:{}{}{}",
                u8::from(options.extend_title),
                u8::from(options.create_field_references),
                u8::from(options.copy_history)
            ))?;
            Ok(GroupDuplicationResult {
                uuid: icon_id(3),
                entry_count: 2,
                state: VaultState,
            })
        }
        pub(crate) fn group_expansion_offer(
            &self,
            revision: u64,
        ) -> Result<EntryQuickEditOffer, String> {
            let token = self.custom_icon_catalog_origin(revision)?;
            Ok(EntryQuickEditOffer {
                token: token.to_string(),
                revision,
            })
        }
        pub(crate) fn set_group_subtree_expanded(
            &mut self,
            id: &str,
            expanded: bool,
            revision: u64,
            token: Uuid,
        ) -> Result<GroupExpansionResult, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            if self.outcome == 1 {
                return Err("synthetic domain refusal".into());
            }
            if self.outcome == 2 {
                panic!("synthetic domain unwind")
            }
            self.requests.push(format!("expand:{id}:{expanded}"));
            self.publications.fetch_add(1, Ordering::AcqRel);
            Ok(GroupExpansionResult {
                changed: 1,
                delta: serde_json::json!({"kind":"groupsExpanded","groups":{id:expanded}}),
            })
        }

        pub(crate) fn reorder_entries(
            &mut self,
            ids: &[String],
            movement: EntryReorder,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            let movement = match movement {
                EntryReorder::Top => "top",
                EntryReorder::Up => "up",
                EntryReorder::Down => "down",
                EntryReorder::Bottom => "bottom",
            };
            self.mutate(format!("entry-reorder:{movement}:{}", ids.join(",")))
        }
        pub(crate) fn move_entries_previous_parent(
            &mut self,
            ids: &[String],
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("entry-previous:{}", ids.join(",")))
        }
        pub(crate) fn move_entries_to_group(
            &mut self,
            ids: &[String],
            target: &str,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("entry-move:{target}:{}", ids.join(",")))
        }

        pub(crate) fn reorder_group(
            &mut self,
            id: &str,
            _movement: GroupReorder,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("reorder:{id}"))
        }
        pub(crate) fn set_group_icon_selection(
            &mut self,
            id: &str,
            pick: Option<&EntryIconSelection>,
            revision: u64,
            token: Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            self.mutate(format!("group:{id}:{pick:?}"))
        }
        pub(crate) fn custom_icon_preview_inputs(
            &self,
            revision: u64,
            token: Uuid,
        ) -> Result<Vec<(String, zeroize::Zeroizing<Vec<u8>>)>, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            Ok(self
                .inputs
                .iter()
                .map(|(id, bytes)| (id.clone(), zeroize::Zeroizing::new(bytes.clone())))
                .collect())
        }
        pub(crate) fn custom_icon_export_inputs(
            &self,
            ids: &[String],
            revision: u64,
            token: Uuid,
        ) -> Result<Vec<custom_icons::CustomIconImageSource>, String> {
            assert_eq!(self.custom_icon_catalog_origin(revision)?, token);
            ids.iter()
                .map(|id| {
                    let i = self
                        .inputs
                        .iter()
                        .position(|i| &i.0 == id)
                        .ok_or("synthetic missing icon")?;
                    Ok(custom_icons::CustomIconImageSource {
                        name: self.names.get(i).cloned().flatten(),
                        bytes: self.inputs[i].1.clone(),
                    })
                })
                .collect()
        }
        pub(crate) fn import_custom_icons(
            &mut self,
            icons: Vec<custom_icons::PreparedCustomIcon>,
            revision: u64,
            token: Uuid,
        ) -> Result<CustomIconImportResult, String> {
            self.check_entry_quick_edit_origin(revision, token)?;
            let mut ids = Vec::new();
            for icon in icons {
                let id = Uuid::new_v4().to_string();
                self.inputs.push((id.clone(), icon.png));
                self.names.push(icon.name);
                ids.push(id);
            }
            self.mutate("import".into())?;
            Ok(CustomIconImportResult { uuids: ids })
        }
    }
    pub(crate) mod custom_icons {
        use super::*;
        pub(crate) mod images { // PRODUCTION_ICON_IMAGES
        }
        pub(crate) mod metafiles {
            pub(crate) use secpivot_custom_icon_decoder::{decode, recognizes};
        }
        pub(crate) const MAX_ICON_INPUT_BYTES: usize = images::MAX_INPUT_BYTES;
        pub(crate) struct PreparedCustomIcon {
            pub(crate) name: Option<String>,
            pub(crate) png: Vec<u8>,
        }
        pub(crate) struct CustomIconImageSource {
            pub(crate) name: Option<String>,
            pub(crate) bytes: Vec<u8>,
        }
        pub(crate) static HOOK: Mutex<Option<(Arc<Mutex<VaultSession>>, Arc<Block>)>> =
            Mutex::new(None);
        fn decoder_boundary() {
            let hook = HOOK.lock().unwrap().take();
            if let Some((session, block)) = hook {
                assert!(
                    session.try_lock().is_ok(),
                    "decode occurs outside session lock"
                );
                block.run();
            }
        }
        pub(crate) fn prepare_custom_icon(
            bytes: &[u8],
            name: Option<&str>,
        ) -> Result<PreparedCustomIcon, String> {
            decoder_boundary();
            Ok(PreparedCustomIcon {
                name: name.map(str::to_owned),
                png: images::import_png(bytes)?,
            })
        }
        pub(crate) fn encode_custom_icon_preview(bytes: &[u8]) -> Result<Vec<u8>, String> {
            decoder_boundary();
            images::preview_png(bytes)
        }
        pub(crate) fn encode_custom_icon_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
            decoder_boundary();
            images::export_png(bytes)
        }
    }
    pub(crate) mod file_io {
        use std::path::Path;
        pub(crate) fn is_document_uri(path: &Path) -> bool {
            path.to_string_lossy().starts_with("content:")
        }
        pub(crate) fn read_with_limit(
            path: &Path,
            _kind: &str,
            limit: u64,
        ) -> Result<Vec<u8>, String> {
            use std::io::Read;
            let f = std::fs::File::open(path).map_err(|_| "synthetic read refusal")?;
            let mut bytes = Vec::new();
            f.take(limit + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "synthetic read refusal")?;
            if bytes.len() as u64 > limit {
                Err("synthetic read limit".into())
            } else {
                Ok(bytes)
            }
        }
        pub(crate) fn write_named(path: &Path, bytes: &[u8], _kind: &str) -> Result<(), String> {
            std::fs::write(path, bytes).map_err(|_| "synthetic write refusal".into())
        }
    }
    pub(crate) mod export_destination {
        use std::path::{Path, PathBuf};
        pub(crate) fn resolve_destination(path: &Path) -> Result<PathBuf, String> {
            let parent = path
                .parent()
                .ok_or("synthetic parent refusal")?
                .canonicalize()
                .map_err(|_| "synthetic canonical refusal")?;
            Ok(parent.join(path.file_name().ok_or("synthetic filename refusal")?))
        }
        pub(crate) fn refuse_open_sources(path: &Path, reserved: &[PathBuf]) -> Result<(), String> {
            if reserved.contains(&path.to_path_buf()) {
                Err("synthetic protected destination refusal".into())
            } else {
                Ok(())
            }
        }
    }
}
mod tauri {
    use super::*;
    #[derive(Clone)]
    pub(crate) struct AppHandle {
        pub(crate) vaults: Arc<vault::VaultSessions>,
        pub(crate) session: Arc<Mutex<vault::VaultSession>>,
    }
    pub(crate) struct State<'a, T>(&'a T);
    impl<'a, T> State<'a, T> {
        pub(crate) fn inner(&self) -> &'a T {
            self.0
        }
    }
    impl<T> std::ops::Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    pub(crate) trait Resource {
        fn from_app(app: &AppHandle) -> &Self;
    }
    impl Resource for vault::VaultSessions {
        fn from_app(app: &AppHandle) -> &Self {
            &app.vaults
        }
    }
    impl Resource for Mutex<vault::VaultSession> {
        fn from_app(app: &AppHandle) -> &Self {
            &app.session
        }
    }
    impl Resource for crate::config::ConfigStore {
        fn from_app(_app: &AppHandle) -> &Self {
            &crate::config::STORE
        }
    }
    pub(crate) trait Manager {
        fn state<T: Resource>(&self) -> State<'_, T>;
    }
    impl Manager for AppHandle {
        fn state<T: Resource>(&self) -> State<'_, T> {
            State(T::from_app(self))
        }
    }
    pub(crate) mod async_runtime {
        use super::*;
        pub(crate) static QUEUE: Mutex<Option<Arc<Block>>> = Mutex::new(None);
        pub(crate) fn spawn_blocking<F, R>(f: F) -> tokio::task::JoinHandle<R>
        where
            F: FnOnce() -> R + Send + 'static,
            R: Send + 'static,
        {
            let block = QUEUE.lock().unwrap().take();
            tokio::task::spawn_blocking(move || {
                if let Some(block) = block {
                    block.run();
                }
                f()
            })
        }
    }
}
mod command {
    use super::*;
    pub(crate) fn with_vault_session<T>(
        vaults: &vault::VaultSessions,
        session: &Mutex<vault::VaultSession>,
        id: Option<&str>,
        job: impl FnOnce(&mut vault::VaultSession) -> Result<T, String>,
    ) -> Result<T, String> {
        if id != vaults.active_id().as_deref() {
            return Err("synthetic parked refusal".into());
        }
        let mut target = session.lock().map_err(|_| "synthetic poisoned session")?;
        job(&mut target)
    }
    pub(crate) mod vault_open {
        use super::*;
        use crate::vault::{self, VaultSession, VaultSessions};
        // PRODUCTION_OPEN_GUARD
    }
    pub(crate) mod custom_icons { // PRODUCTION_CUSTOM_ICONS
    }
    pub(crate) mod custom_icon_files {
        // PRODUCTION_CUSTOM_ICON_FILES
        #[cfg(test)]
        mod private_tests {
            use super::*;
            #[test]
            fn complete_filename_filter_vectors_and_unicode_boundaries() {
                for (name, fallback, expected) in [
                    ("A/\\|<B>*?:\"\u{1} .", "Export", "A---(B)"),
                    ("con.txt", "Export", "_con.txt"),
                    ("LPT³", "Export", "_LPT³"),
                    ("", "..", "Export"),
                    ("名字", "Export", "名字"),
                ] {
                    assert_eq!(file_stem(name, fallback), expected);
                }
                assert_eq!(file_stem(&"中".repeat(54), "Export"), "中".repeat(53));
                assert_eq!(file_stem("COM0", "Export"), "COM0");
            }
            #[test]
            fn actual_no_replace_png_publication_preserves_existing_and_raced_destinations() {
                let dir = tempfile::tempdir().unwrap();
                let path = dir.path().join("icon.png");
                std::fs::write(&path, b"existing").unwrap();
                assert_eq!(
                    write_new_png(&path, b"new").unwrap_err().kind(),
                    std::io::ErrorKind::AlreadyExists
                );
                assert_eq!(std::fs::read(&path).unwrap(), b"existing");
                let next = dir.path().join("next.png");
                write_new_png(&next, b"one").unwrap();
                let tmp = dir.path().join("synthetic.tmp");
                std::fs::write(&tmp, b"two").unwrap();
                assert!(publish_new_png(&tmp, &next).is_err());
                assert_eq!(std::fs::read(&next).unwrap(), b"one");
                assert!(!std::fs::read_dir(dir.path()).unwrap().any(|e| e
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".secpivot-icon-")));
            }
            #[test]
            fn actual_input_path_name_and_unknown_fields_admission() {
                for bad in ["", "relative.png", "bad\0path", "content://synthetic"] {
                    assert!(checked_path(bad).is_err());
                }
                let dir = tempfile::tempdir().unwrap();
                let p = dir.path().join("Exact 名称.jpg");
                let file = CustomIconFile {
                    path: p.to_string_lossy().into_owned(),
                    name: Some("ignored".into()),
                };
                assert_eq!(
                    input_name(&file, &p).unwrap().as_deref(),
                    Some("Exact 名称")
                );
                assert!(serde_json::from_str::<CustomIconFile>(
                    r#"{"path":"x","name":null,"extra":true}"#
                )
                .is_err());
                assert!(serde_json::from_str::<CustomIconExportDestination>(
                    r#"{"kind":"file","path":"x","extra":true}"#
                )
                .is_err());
            }
        }
    }
    pub(crate) mod custom_icon_previews { // PRODUCTION_CUSTOM_ICON_PREVIEWS
    }
    pub(crate) mod entry_reorder { // PRODUCTION_ENTRY_REORDER_COMMAND
    }
    pub(crate) mod entry_previous_parent { // PRODUCTION_ENTRY_PREVIOUS_PARENT_COMMAND
    }
    pub(crate) mod entry_move_group { // PRODUCTION_ENTRY_MOVE_GROUP_COMMAND
    }
    pub(crate) mod groups {
        use super::custom_icons::{capture_icon_origin, reserve_icon_worker};
        use super::with_vault_session;
        use crate::config::ConfigStore;
        use crate::tauri::Manager;
        use crate::vault::{
            AutoTypeSequenceSuggestions, EntryIconSelection, EntryQuickEditResult,
            GroupPropertiesOffer, GroupPropertiesPatch, GroupReorder, VaultSession, VaultSessions,
        };
        use crate::vault::{
            EntryQuickEditOffer, GroupDuplicationResult, GroupExpansionResult, GroupSort,
        };
        use std::sync::Mutex;
        // PRODUCTION_GROUP_BATCH_COMMANDS
        // PRODUCTION_GROUP_REORDER_COMMAND
        // PRODUCTION_GROUP_ICON_COMMAND
        // PRODUCTION_GROUP_READ_COMMAND
        // PRODUCTION_GROUP_WRITE_COMMAND
        // PRODUCTION_SEQUENCE_COMMAND
    }
    #[cfg(test)]
    mod tests {
        use crate::tauri::Manager;
        use crate::*;
        async fn group_read(app: tauri::AppHandle) -> Result<vault::GroupPropertiesOffer, String> {
            command::groups::get_group_properties(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                "root".into(),
                7,
            )
            .await
        }
        async fn group_write(
            app: tauri::AppHandle,
            patch: serde_json::Value,
        ) -> Result<vault::EntryQuickEditResult, String> {
            command::groups::update_group_properties(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                "root".into(),
                serde_json::from_value(patch).unwrap(),
                7,
                lifetime().to_string(),
            )
            .await
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_properties_raw_readonly_offer_and_one_combined_write_use_actual_dto(
        ) {
            let app = fixture_app();
            app.session.lock().unwrap().readonly = true;
            let value = serde_json::to_value(group_read(app.clone()).await.unwrap()).unwrap();
            assert_eq!(value["group"]["uuid"], icon_id(2));
            assert_eq!(value["group"]["tags"], serde_json::json!(["one", "one"]));
            assert_eq!(value["group"]["customData"][0]["binary"], "");
            assert!(value["group"]["customData"][0].get("value").is_none());
            assert_eq!(value["group"]["expiry"], "2026-01-02T03:04:05.123456789Z");
            assert!(
                group_write(app.clone(), serde_json::json!({"name":"changed"}))
                    .await
                    .is_err()
            );
            assert!(!app.vaults.busy());
            app.session.lock().unwrap().readonly = false;
            group_write(app.clone(),serde_json::json!({"name":" literal ","tags":["one","two"],"searching":"inherit","expiry":{"kind":"at","value":"2028-02-29T00:00:00Z"},"autoType":{"enabled":"disabled","sequence":{"kind":"override","value":" "}},"icon":{"kind":"builtIn","index":68},"customDataRemove":[""]})).await.unwrap();
            assert_eq!(
                app.session
                    .lock()
                    .unwrap()
                    .publications
                    .load(Ordering::Acquire),
                1
            );
            assert!(!app.vaults.busy());
            assert!(command::custom_icons::reserve_icon_worker().is_ok());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_properties_validate_entire_patch_before_watching_or_worker_admission(
        ) {
            for patch in [
                serde_json::json!({"name":"changed","customDataRemove":["a","a"]}),
                serde_json::json!({"expiry":{"kind":"at","value":"bad"}}),
                serde_json::json!({"icon":{"kind":"builtIn","index":69}}),
                serde_json::json!({"autoType":{"sequence":{"kind":"override","value":"x\0y"}}}),
            ] {
                let app = fixture_app();
                assert!(group_write(app.clone(), patch).await.is_err());
                assert!(!app.vaults.watched.load(Ordering::Acquire));
                assert!(!app.vaults.busy());
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
            }
            let app = fixture_app();
            let permit = command::custom_icons::reserve_icon_worker().unwrap();
            assert!(group_read(app.clone()).await.is_err());
            assert!(!app.vaults.busy());
            drop(permit);
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_properties_queued_caller_abort_releases_slot_without_mutation() {
            for write in [false, true] {
                let app = fixture_app();
                let persistence_owners = app.vaults.persistence_owners();
                let persistence = app.vaults.acquire_persistence_async().await.unwrap();
                let task = tokio::spawn({
                    let app = app.clone();
                    async move {
                        if write {
                            group_write(app, serde_json::json!({"name":"changed"}))
                                .await
                                .map(|_| ())
                        } else {
                            group_read(app).await.map(|_| ())
                        }
                    }
                });
                wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                assert!(command::custom_icons::reserve_icon_worker().is_err());
                wait(|| app.vaults.persistence_owners() == persistence_owners + 2).await;
                task.abort();
                assert!(task.await.unwrap_err().is_cancelled());
                drop(persistence);
                wait(|| app.vaults.persistence_owners() == persistence_owners).await;
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_properties_running_abort_awayback_and_revision_refuse_after_worker_ownership(
        ) {
            for write in [false, true] {
                for refusal in ["abort", "awayback", "revision", "lifetime"] {
                    let app = fixture_app();
                    let (block, release) = Block::new();
                    *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                    let task = tokio::spawn({
                        let app = app.clone();
                        async move {
                            if write {
                                group_write(app, serde_json::json!({"name":"changed"}))
                                    .await
                                    .map(|_| ())
                            } else {
                                group_read(app).await.map(|_| ())
                            }
                        }
                    });
                    block.started.notified().await;
                    assert!(app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_err());
                    let task = if refusal == "abort" {
                        task.abort();
                        assert!(task.await.unwrap_err().is_cancelled());
                        None
                    } else {
                        if refusal == "awayback" {
                            app.vaults.switch("other");
                            app.vaults.switch(ID);
                        }
                        if refusal == "revision" {
                            app.session.lock().unwrap().revision += 1;
                        }
                        if refusal == "lifetime" {
                            app.session.lock().unwrap().lifetime = Uuid::new_v4();
                        }
                        Some(task)
                    };
                    assert!(app.vaults.busy());
                    release.send(()).unwrap();
                    if let Some(task) = task {
                        assert!(task.await.unwrap().is_err());
                    }
                    wait(|| !app.vaults.busy()).await;
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap()
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(command::custom_icons::reserve_icon_worker().is_ok());
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_properties_domain_failure_and_panic_release_both_owned_permits() {
            for outcome in [1, 2] {
                let app = fixture_app();
                app.session.lock().unwrap().outcome = outcome;
                assert!(
                    group_write(app.clone(), serde_json::json!({"name":"changed"}))
                        .await
                        .is_err()
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }

        fn fixture_app() -> tauri::AppHandle {
            crate::config::STORE.reads.store(0, Ordering::Release);
            crate::config::STORE.refuse.store(false, Ordering::Release);
            crate::config::STORE
                .settings
                .lock()
                .unwrap()
                .general
                .language = "en".into();
            crate::config::STORE
                .settings
                .lock()
                .unwrap()
                .database
                .duplication = crate::config::EntryDuplicationSettings::default();
            tauri::AppHandle {
                vaults: Arc::default(),
                session: Arc::default(),
            }
        }
        async fn sequences(
            app: tauri::AppHandle,
        ) -> Result<vault::AutoTypeSequenceSuggestions, String> {
            command::groups::get_auto_type_sequence_suggestions(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                "root".into(),
                7,
            )
            .await
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_sequence_command_readonly_dto_and_domain_refusals_do_not_publish() {
            for outcome in [0, 1, 2] {
                let app = fixture_app();
                app.session.lock().unwrap().readonly = true;
                app.session.lock().unwrap().outcome = outcome;
                let result = sequences(app.clone()).await;
                if outcome == 0 {
                    let value = serde_json::to_value(result.unwrap()).unwrap();
                    assert_eq!(value["groupSequence"], " raw ");
                    assert_eq!(value["groupUuid"], icon_id(2));
                } else {
                    assert!(result.is_err());
                }
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_sequence_command_queued_abort_and_running_origin_refusals_release_permits(
        ) {
            let app = fixture_app();
            let persistence = app.vaults.acquire_persistence_async().await.unwrap();
            let task_app = app.clone();
            let task = tokio::spawn(async move { sequences(task_app).await.map(|_| ()) });
            wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            drop(persistence);
            assert!(!app.vaults.busy());
            assert!(command::custom_icons::reserve_icon_worker().is_ok());
            for stage in ["abort", "revision", "lifetime", "awayback"] {
                let app = fixture_app();
                let (block, release) = Block::new();
                *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                let task_app = app.clone();
                let task = tokio::spawn(async move { sequences(task_app).await.map(|_| ()) });
                block.started.notified().await;
                assert!(app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_err());
                let task = if stage == "abort" {
                    task.abort();
                    assert!(task.await.unwrap_err().is_cancelled());
                    None
                } else {
                    if stage == "revision" {
                        app.session.lock().unwrap().revision += 1;
                    }
                    if stage == "lifetime" {
                        app.session.lock().unwrap().lifetime = Uuid::new_v4();
                    }
                    if stage == "awayback" {
                        app.vaults.switch("other");
                        app.vaults.switch(ID);
                    }
                    Some(task)
                };
                release.send(()).unwrap();
                if let Some(task) = task {
                    assert!(task.await.unwrap().is_err());
                }
                wait(|| !app.vaults.busy()).await;
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }
        fn raster(format: image::ImageFormat) -> Vec<u8> {
            let image =
                image::DynamicImage::ImageRgba8(image::RgbaImage::from_fn(256, 64, |x, y| {
                    image::Rgba([x as u8, y as u8, 7, 255])
                }));
            let image = if format == image::ImageFormat::Jpeg {
                image::DynamicImage::ImageRgb8(image.to_rgb8())
            } else {
                image
            };
            let mut bytes = std::io::Cursor::new(Vec::new());
            image.write_to(&mut bytes, format).unwrap();
            bytes.into_inner()
        }
        fn files(paths: &[std::path::PathBuf]) -> Vec<command::custom_icon_files::CustomIconFile> {
            paths
                .iter()
                .map(|p| serde_json::from_value(serde_json::json!({"path":p,"name":null})).unwrap())
                .collect()
        }
        fn folder(
            path: &std::path::Path,
        ) -> command::custom_icon_files::CustomIconExportDestination {
            serde_json::from_value(
                serde_json::json!({"kind":"folder","path":path,"fallbackName":"Export"}),
            )
            .unwrap()
        }
        fn archive(
            path: &std::path::Path,
            fallback_name: &str,
        ) -> command::custom_icon_files::CustomIconExportDestination {
            serde_json::from_value(serde_json::json!({
                "kind": "archive",
                "path": path,
                "fallbackName": fallback_name,
            }))
            .unwrap()
        }
        async fn catalog(app: tauri::AppHandle) -> Result<vault::CustomIconCatalog, String> {
            command::custom_icons::get_custom_icon_catalog(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                7,
            )
            .await
        }
        async fn previews(
            app: tauri::AppHandle,
        ) -> Result<command::custom_icon_previews::CustomIconPreviews, String> {
            command::custom_icon_previews::get_custom_icon_previews(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                7,
            )
            .await
        }
        async fn imported(
            app: tauri::AppHandle,
            paths: Vec<std::path::PathBuf>,
        ) -> Result<vault::CustomIconImportResult, String> {
            command::custom_icon_files::import_custom_icons(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                files(&paths),
                7,
                lifetime().to_string(),
            )
            .await
        }
        async fn exported(
            app: tauri::AppHandle,
            ids: Vec<String>,
            destination: command::custom_icon_files::CustomIconExportDestination,
        ) -> Result<command::custom_icon_files::CustomIconExportResult, String> {
            command::custom_icon_files::export_custom_icons(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                ids,
                destination,
                7,
                lifetime().to_string(),
            )
            .await
        }
        async fn wait(flag: impl Fn() -> bool) {
            tokio::time::timeout(Duration::from_secs(5), async {
                while !flag() {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await
            .unwrap();
        }
        #[test]
        fn complete_origin_checks_keep_readonly_reads_and_refuse_stale_and_abandoned_owners() {
            let app = fixture_app();
            app.session.lock().unwrap().readonly = true;
            let (owner, origin) = command::custom_icons::capture_icon_origin(
                &app.vaults,
                &app.session,
                ID.into(),
                7,
                None,
                false,
            )
            .unwrap();
            assert!(origin.with_target(&app, |_, _| Ok(())).is_ok());
            assert!(command::custom_icons::capture_icon_origin(
                &app.vaults,
                &app.session,
                ID.into(),
                7,
                Some(lifetime().to_string()),
                true
            )
            .is_err());
            drop(owner);
            assert!(origin.with_target(&app, |_, _| Ok(())).is_err());
            for (id, revision, token) in [
                ("", 7, None),
                ("other", 7, None),
                (ID, 8, None),
                (ID, 7, Some(Uuid::new_v4().to_string())),
            ] {
                assert!(command::custom_icons::capture_icon_origin(
                    &app.vaults,
                    &app.session,
                    id.into(),
                    revision,
                    token,
                    false
                )
                .is_err());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_origin_away_back_revision_and_lifetime_changes_refuse_actual_worker() {
            for stage in [0, 1, 2] {
                let app = fixture_app();
                let (block, release) = Block::new();
                *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                let task = tokio::spawn(catalog(app.clone()));
                block.started.notified().await;
                match stage {
                    0 => {
                        app.vaults.switch("other");
                        app.vaults.switch(ID);
                    }
                    1 => app.session.lock().unwrap().revision = 8,
                    _ => app.session.lock().unwrap().lifetime = Uuid::new_v4(),
                };
                release.send(()).unwrap();
                assert!(task.await.unwrap().is_err());
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                assert!(!app.vaults.busy());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_queued_caller_abort_retains_icon_and_persistence_permits_then_refuses_domain(
        ) {
            let app = fixture_app();
            let (block, release) = Block::new();
            *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
            let task = tokio::spawn(catalog(app.clone()));
            block.started.notified().await;
            assert!(app.vaults.busy());
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled());
            assert!(command::custom_icons::reserve_icon_worker().is_err());
            assert!(app.vaults.busy());
            release.send(()).unwrap();
            wait(|| !app.vaults.busy()).await;
            assert!(command::custom_icons::reserve_icon_worker().is_ok());
            assert_eq!(
                app.session
                    .lock()
                    .unwrap()
                    .publications
                    .load(Ordering::Acquire),
                0
            );
            catalog(app).await.unwrap();
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_previews_decode_seven_formats_partial_siblings_readonly_and_unchanged_source(
        ) {
            let app = fixture_app();
            let formats = [
                image::ImageFormat::Png,
                image::ImageFormat::Jpeg,
                image::ImageFormat::Gif,
                image::ImageFormat::Bmp,
                image::ImageFormat::Ico,
                image::ImageFormat::Tiff,
                image::ImageFormat::WebP,
            ];
            {
                let mut session = app.session.lock().unwrap();
                session.readonly = true;
                session.inputs = formats
                    .iter()
                    .enumerate()
                    .map(|(n, f)| (icon_id(n as u128 + 100), raster(*f)))
                    .collect();
                session.inputs.push((icon_id(200), b"<svg/>".to_vec()));
            }
            let before = app.session.lock().unwrap().inputs.clone();
            let reply = serde_json::to_value(previews(app.clone()).await.unwrap()).unwrap();
            assert_eq!(
                reply["icons"].as_object().unwrap().len(),
                7,
                "complete reply {reply:?}"
            );
            assert_eq!(reply["unavailable"], serde_json::json!([icon_id(200)]));
            for url in reply["icons"].as_object().unwrap().values() {
                use base64::Engine;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(
                        url.as_str()
                            .unwrap()
                            .strip_prefix("data:image/png;base64,")
                            .unwrap(),
                    )
                    .unwrap();
                let image = image::load_from_memory(&bytes).unwrap();
                assert_eq!((image.width(), image.height()), (128, 32));
            }
            assert_eq!(app.session.lock().unwrap().inputs, before);
            assert_eq!(
                app.session
                    .lock()
                    .unwrap()
                    .publications
                    .load(Ordering::Acquire),
                0
            );
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_decode_caller_abort_and_source_switch_refuse_preview_final_reply_and_import_publication(
        ) {
            for import in [false, true] {
                for abort in [false, true] {
                    let app = fixture_app();
                    app.session
                        .lock()
                        .unwrap()
                        .inputs
                        .push((icon_id(100), raster(image::ImageFormat::Png)));
                    let dir = tempfile::tempdir().unwrap();
                    let path = dir.path().join("Synthetic.png");
                    std::fs::write(&path, raster(image::ImageFormat::Png)).unwrap();
                    let (block, release) = Block::new();
                    *vault::custom_icons::HOOK.lock().unwrap() =
                        Some((app.session.clone(), block.clone()));
                    let mut task = Some(tokio::spawn({
                        let app = app.clone();
                        async move {
                            if import {
                                imported(app, vec![path]).await.map(|_| ())
                            } else {
                                previews(app).await.map(|_| ())
                            }
                        }
                    }));
                    block.started.notified().await;
                    if abort {
                        let task = task.take().unwrap();
                        task.abort();
                        assert!(task.await.unwrap_err().is_cancelled());
                    } else {
                        app.vaults.switch("other");
                        app.vaults.switch(ID);
                    }
                    assert!(app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_err());
                    release.send(()).unwrap();
                    if let Some(task) = task {
                        assert!(task.await.unwrap().is_err());
                    }
                    wait(|| !app.vaults.busy()).await;
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap()
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_import_all_files_before_single_publication_and_invalid_sibling_refuses_entire_batch(
        ) {
            for invalid in [false, true] {
                let app = fixture_app();
                let dir = tempfile::tempdir().unwrap();
                let paths = [dir.path().join("First.png"), dir.path().join("Second.jpg")];
                std::fs::write(&paths[0], raster(image::ImageFormat::Png)).unwrap();
                std::fs::write(
                    &paths[1],
                    if invalid {
                        b"<svg/>".to_vec()
                    } else {
                        raster(image::ImageFormat::Jpeg)
                    },
                )
                .unwrap();
                let result = imported(app.clone(), paths.to_vec()).await;
                let session = app.session.lock().unwrap();
                if invalid {
                    assert!(result.is_err());
                    assert_eq!(session.publications.load(Ordering::Acquire), 0);
                    assert!(session.inputs.is_empty());
                } else {
                    let reply = result.unwrap();
                    let reply = serde_json::to_value(reply).unwrap();
                    assert_eq!(reply["uuids"].as_array().unwrap().len(), 2);
                    assert_ne!(reply["uuids"][0], reply["uuids"][1]);
                    assert_eq!(session.publications.load(Ordering::Acquire), 1);
                    assert_eq!(
                        session.names,
                        vec![Some("First".into()), Some("Second".into())]
                    );
                    for (_, bytes) in &session.inputs {
                        let image = image::load_from_memory(bytes).unwrap();
                        assert_eq!((image.width(), image.height()), (128, 128));
                    }
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_export_decodes_all_before_write_and_obeys_collisions_protected_destinations_and_partial_counts(
        ) {
            for stage in [0, 1, 2] {
                let app = fixture_app();
                let dir = tempfile::tempdir().unwrap();
                let a = icon_id(100);
                let b = icon_id(101);
                {
                    let mut session = app.session.lock().unwrap();
                    session.readonly = true;
                    session.inputs = vec![
                        (a.clone(), raster(image::ImageFormat::Png)),
                        (
                            b.clone(),
                            if stage == 1 {
                                b"invalid".to_vec()
                            } else {
                                raster(image::ImageFormat::Png)
                            },
                        ),
                    ];
                    session.names = vec![Some("Same".into()), Some("Same".into())];
                }
                let existing = dir.path().join("Same.png");
                std::fs::write(&existing, b"existing").unwrap();
                std::fs::create_dir(dir.path().join("Same (1).png")).unwrap();
                if stage == 2 {
                    app.vaults.reserved.lock().unwrap().push(
                        std::fs::canonicalize(dir.path())
                            .unwrap()
                            .join("Same (2).png"),
                    );
                }
                let result = exported(app.clone(), vec![a, b], folder(dir.path())).await;
                assert_eq!(std::fs::read(&existing).unwrap(), b"existing");
                if stage == 1 {
                    assert!(result.is_err());
                    assert!(!dir.path().join("Same (2).png").exists());
                } else {
                    let value = serde_json::to_value(result.unwrap()).unwrap();
                    assert_eq!(value["exported"], if stage == 2 { 0 } else { 2 });
                    assert_eq!(value["failed"], if stage == 2 { 2 } else { 0 });
                    if stage == 0 {
                        for name in ["Same (2).png", "Same (3).png"] {
                            let image = image::open(dir.path().join(name)).unwrap();
                            assert_eq!((image.width(), image.height()), (256, 64));
                        }
                    }
                }
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_archive_export_is_portable_atomic_and_refuses_invalid_images_before_write(
        ) {
            for invalid in [false, true] {
                let app = fixture_app();
                let dir = tempfile::tempdir().unwrap();
                let target = dir.path().join("icons.zip");
                let ids = (100..104).map(icon_id).collect::<Vec<_>>();
                {
                    let mut session = app.session.lock().unwrap();
                    session.readonly = true;
                    session.inputs = ids
                        .iter()
                        .enumerate()
                        .map(|(index, id)| {
                            (
                                id.clone(),
                                if invalid && index == 3 {
                                    b"invalid".to_vec()
                                } else {
                                    raster(image::ImageFormat::Png)
                                },
                            )
                        })
                        .collect();
                    session.names = vec![
                        None,
                        Some("Same".into()),
                        Some("same".into()),
                        Some("bad/name:?".into()),
                    ];
                }
                let result = exported(app.clone(), ids, archive(&target, "导出")).await;
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                if invalid {
                    assert!(result.is_err());
                    assert!(!target.exists());
                    continue;
                }
                let value = serde_json::to_value(result.unwrap()).unwrap();
                assert_eq!(value["exported"], 4);
                assert_eq!(value["failed"], 0);
                let archive = std::fs::read(&target).unwrap();
                let mut zip = zip::ZipArchive::new(std::io::Cursor::new(archive)).unwrap();
                assert_eq!(zip.len(), 4);
                let expected = ["导出.png", "Same.png", "same (1).png", "bad-name.png"];
                for (index, name) in expected.into_iter().enumerate() {
                    use std::io::Read;
                    let mut member = zip.by_index(index).unwrap();
                    assert_eq!(member.name().unwrap(), name);
                    assert_eq!(member.compression(), zip::CompressionMethod::Stored);
                    let mut bytes = Vec::new();
                    member.read_to_end(&mut bytes).unwrap();
                    let image = image::load_from_memory(&bytes).unwrap();
                    assert_eq!((image.width(), image.height()), (256, 64));
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_catalog_rename_delete_share_one_slot_and_refusal_panic_release_both_permits(
        ) {
            let app = fixture_app();
            for index in [0, 68] {
                command::groups::set_group_icon_selection(
                    app.clone(),
                    app.state(),
                    app.state(),
                    ID.into(),
                    icon_id(2),
                    Some(vault::EntryIconSelection::BuiltIn { index }),
                    7,
                    lifetime().to_string(),
                )
                .await
                .unwrap();
            }
            command::groups::set_group_icon_selection(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                icon_id(2),
                None,
                7,
                lifetime().to_string(),
            )
            .await
            .unwrap();
            command::custom_icons::rename_custom_icon(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                icon_id(100),
                "exact".into(),
                7,
                lifetime().to_string(),
            )
            .await
            .unwrap();
            command::custom_icons::delete_custom_icons(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                vec![icon_id(100)],
                7,
                lifetime().to_string(),
            )
            .await
            .unwrap();
            assert_eq!(
                app.session
                    .lock()
                    .unwrap()
                    .publications
                    .load(Ordering::Acquire),
                5
            );
            let permit = command::custom_icons::reserve_icon_worker().unwrap();
            assert!(catalog(app.clone()).await.is_err());
            assert!(!app.vaults.busy());
            drop(permit);
            for outcome in [1, 2] {
                let app = fixture_app();
                app.session.lock().unwrap().outcome = outcome;
                assert!(command::custom_icons::rename_custom_icon(
                    app.clone(),
                    app.state(),
                    app.state(),
                    ID.into(),
                    icon_id(100),
                    "exact".into(),
                    7,
                    lifetime().to_string()
                )
                .await
                .is_err());
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }

        async fn group_batch(
            app: tauri::AppHandle,
            action: &str,
        ) -> Result<serde_json::Value, String> {
            let result = match action {
                "duplicate" => serde_json::to_value(
                    command::groups::duplicate_group(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        icon_id(2),
                        7,
                        lifetime().to_string(),
                    )
                    .await?,
                ),
                "sort" => serde_json::to_value(
                    command::groups::sort_groups(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        icon_id(2),
                        vault::GroupSort::Recursive,
                        7,
                        lifetime().to_string(),
                    )
                    .await?,
                ),
                "previous" => serde_json::to_value(
                    command::groups::move_group_previous_parent(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        icon_id(2),
                        7,
                        lifetime().to_string(),
                    )
                    .await?,
                ),
                _ => serde_json::to_value(
                    command::groups::set_group_subtree_expanded(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        icon_id(2),
                        false,
                        7,
                        lifetime().to_string(),
                    )
                    .await?,
                ),
            };
            result.map_err(|e| e.to_string())
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_batch_commands_publish_exact_domains_and_release_both_permits() {
            for action in ["duplicate", "sort", "previous", "expand"] {
                let app = fixture_app();
                let value = group_batch(app.clone(), action).await.unwrap();
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    1
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
                if action == "duplicate" {
                    assert_eq!(value["entryCount"], 2);
                    assert_eq!(crate::config::STORE.reads.load(Ordering::Acquire), 1);
                } else {
                    assert_eq!(value["changed"], 1);
                    assert_eq!(crate::config::STORE.reads.load(Ordering::Acquire), 0);
                }
            }
            let app = fixture_app();
            app.session.lock().unwrap().readonly = true;
            let offer =
                command::groups::group_expansion_offer(app.state(), app.state(), ID.into(), 7)
                    .unwrap();
            assert_eq!(offer.token, lifetime().to_string());
            assert_eq!(offer.revision, 7);
            assert!(group_batch(app, "expand").await.is_ok());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_batch_commands_readonly_stale_refusal_and_panic_leave_no_publication(
        ) {
            for action in ["duplicate", "sort", "previous", "expand"] {
                for stage in ["readonly", "revision", "lifetime", "refusal", "panic"] {
                    if action == "expand" && stage == "readonly" {
                        continue;
                    }
                    let app = fixture_app();
                    {
                        let mut s = app.session.lock().unwrap();
                        match stage {
                            "readonly" => s.readonly = true,
                            "revision" => s.revision = 8,
                            "lifetime" => s.lifetime = Uuid::new_v4(),
                            "refusal" => s.outcome = 1,
                            _ => s.outcome = 2,
                        }
                    }
                    assert!(group_batch(app.clone(), action).await.is_err());
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(!app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_ok());
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn complete_group_batch_queued_worker_abort_aba_and_source_loss_refuse() {
            for action in ["duplicate", "sort", "previous", "expand"] {
                for stage in ["abort", "aba", "revision", "lifetime"] {
                    let app = fixture_app();
                    let (block, release) = Block::new();
                    *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                    let task_app = app.clone();
                    let owned = action.to_owned();
                    let task = tokio::spawn(async move { group_batch(task_app, &owned).await });
                    block.started.notified().await;
                    assert!(app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_err());
                    let task = if stage == "abort" {
                        task.abort();
                        assert!(task.await.unwrap_err().is_cancelled());
                        None
                    } else {
                        if stage == "aba" {
                            app.vaults.switch("other");
                            app.vaults.switch(ID);
                        } else {
                            let mut s = app.session.lock().unwrap();
                            if stage == "revision" {
                                s.revision = 8
                            } else {
                                s.lifetime = Uuid::new_v4()
                            }
                        }
                        Some(task)
                    };
                    release.send(()).unwrap();
                    if let Some(task) = task {
                        assert!(task.await.unwrap().is_err());
                    }
                    wait(|| !app.vaults.busy()).await;
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap()
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(command::custom_icons::reserve_icon_worker().is_ok());
                    assert_eq!(crate::config::STORE.reads.load(Ordering::Acquire), 0);
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn duplicate_reads_latest_persisted_locale_and_options_only_after_final_source_admission(
        ) {
            let app = fixture_app();
            let (block, release) = Block::new();
            *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
            let task_app = app.clone();
            let task = tokio::spawn(async move { group_batch(task_app, "duplicate").await });
            block.started.notified().await;
            assert_eq!(crate::config::STORE.reads.load(Ordering::Acquire), 0);
            {
                let mut settings = crate::config::STORE.settings.lock().unwrap();
                settings.general.language = "zh-CN".into();
                settings.database.duplication = crate::config::EntryDuplicationSettings {
                    extend_title: false,
                    create_field_references: true,
                    copy_history: false,
                };
            }
            release.send(()).unwrap();
            task.await.unwrap().unwrap();
            assert_eq!(
                app.session.lock().unwrap().requests,
                vec![format!("duplicate:{}:副本:010", icon_id(2))]
            );
            assert_eq!(crate::config::STORE.reads.load(Ordering::Acquire), 1);
            let app = fixture_app();
            crate::config::STORE.refuse.store(true, Ordering::Release);
            assert!(group_batch(app.clone(), "duplicate").await.is_err());
            assert_eq!(
                app.session
                    .lock()
                    .unwrap()
                    .publications
                    .load(Ordering::Acquire),
                0
            );
            assert!(!app.vaults.busy());
        }
        async fn reorder(
            app: tauri::AppHandle,
            movement: vault::GroupReorder,
        ) -> Result<vault::EntryQuickEditResult, String> {
            command::groups::reorder_group(
                app.clone(),
                app.state(),
                app.state(),
                ID.into(),
                icon_id(2),
                movement,
                7,
                lifetime().to_string(),
            )
            .await
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn actual_reorder_command_four_directions_and_refusal_panic_release_both_permits() {
            for movement in [
                vault::GroupReorder::Top,
                vault::GroupReorder::Up,
                vault::GroupReorder::Down,
                vault::GroupReorder::Bottom,
            ] {
                let app = fixture_app();
                assert_eq!(
                    serde_json::to_value(reorder(app.clone(), movement).await.unwrap()).unwrap()
                        ["changed"],
                    serde_json::json!(1)
                );
                assert_eq!(
                    app.session.lock().unwrap().requests,
                    vec![format!("reorder:{}", icon_id(2))]
                );
                assert!(!app.vaults.busy());
            }
            for stage in ["readonly", "revision", "lifetime", "refusal", "panic"] {
                let app = fixture_app();
                {
                    let mut s = app.session.lock().unwrap();
                    match stage {
                        "readonly" => s.readonly = true,
                        "revision" => s.revision = 8,
                        "lifetime" => s.lifetime = Uuid::new_v4(),
                        "refusal" => s.outcome = 1,
                        _ => s.outcome = 2,
                    }
                }
                assert!(reorder(app.clone(), vault::GroupReorder::Up).await.is_err());
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn actual_reorder_worker_queued_abort_readonly_stale_lifetime_and_aba_refuse_without_publication(
        ) {
            for stage in ["abort", "readonly", "revision", "lifetime", "aba"] {
                let app = fixture_app();
                let (block, release) = Block::new();
                *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                let task_app = app.clone();
                let task = tokio::spawn(async move {
                    reorder(task_app, vault::GroupReorder::Up).await.map(|_| ())
                });
                block.started.notified().await;
                assert!(app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_err());
                let task = if stage == "abort" {
                    task.abort();
                    assert!(task.await.unwrap_err().is_cancelled());
                    None
                } else {
                    if stage == "aba" {
                        app.vaults.switch("other");
                        app.vaults.switch(ID);
                    } else {
                        let mut s = app.session.lock().unwrap();
                        match stage {
                            "readonly" => s.readonly = true,
                            "revision" => s.revision = 8,
                            _ => s.lifetime = Uuid::new_v4(),
                        }
                    }
                    Some(task)
                };
                release.send(()).unwrap();
                if let Some(task) = task {
                    assert!(task.await.unwrap().is_err());
                }
                wait(|| !app.vaults.busy()).await;
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
        }
        async fn entry_batch(
            app: tauri::AppHandle,
            action: &str,
            movement: vault::EntryReorder,
            ids: Vec<String>,
            destination: String,
        ) -> Result<vault::EntryQuickEditResult, String> {
            match action {
                "reorder" => {
                    command::entry_reorder::reorder_entries(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        ids,
                        movement,
                        7,
                        lifetime().to_string(),
                    )
                    .await
                }
                "previous" => {
                    command::entry_previous_parent::move_entries_previous_parent(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        ids,
                        7,
                        lifetime().to_string(),
                    )
                    .await
                }
                _ => {
                    command::entry_move_group::move_entries_to_group(
                        app.clone(),
                        app.state(),
                        app.state(),
                        ID.into(),
                        ids,
                        destination,
                        7,
                        lifetime().to_string(),
                    )
                    .await
                }
            }
        }
        async fn entry_batch_default(
            app: tauri::AppHandle,
            action: &str,
        ) -> Result<vault::EntryQuickEditResult, String> {
            entry_batch(
                app,
                action,
                vault::EntryReorder::Up,
                vec![icon_id(1), icon_id(2), icon_id(1)],
                "root".into(),
            )
            .await
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn actual_entry_batch_command_complete_bodies_forward_ids_destination_four_movements()
        {
            for action in ["reorder", "previous", "move"] {
                let app = fixture_app();
                assert_eq!(
                    serde_json::to_value(entry_batch_default(app.clone(), action).await.unwrap())
                        .unwrap()["changed"],
                    serde_json::json!(1)
                );
                let ids = vec![icon_id(1), icon_id(2), icon_id(1)].join(",");
                assert_eq!(
                    app.session.lock().unwrap().requests,
                    vec![match action {
                        "reorder" => format!("entry-reorder:up:{ids}"),
                        "previous" => format!("entry-previous:{ids}"),
                        _ => format!("entry-move:root:{ids}"),
                    }]
                );
                assert!(!app.vaults.busy());
                assert!(command::custom_icons::reserve_icon_worker().is_ok());
            }
            for movement in [
                vault::EntryReorder::Top,
                vault::EntryReorder::Up,
                vault::EntryReorder::Down,
                vault::EntryReorder::Bottom,
            ] {
                let app = fixture_app();
                assert!(entry_batch(
                    app.clone(),
                    "reorder",
                    movement,
                    vec![icon_id(1)],
                    "root".into()
                )
                .await
                .is_ok());
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    1
                );
                assert!(!app.vaults.busy());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn actual_entry_batch_empty_oversize_invalid_token_policy_and_domain_refusals_release_permits(
        ) {
            for action in ["reorder", "previous", "move"] {
                for ids in [
                    Vec::new(),
                    vec![icon_id(1); 10_001],
                    vec!["".into()],
                    vec!["x".repeat(37)],
                ] {
                    let app = fixture_app();
                    assert!(entry_batch(
                        app.clone(),
                        action,
                        vault::EntryReorder::Up,
                        ids,
                        "root".into()
                    )
                    .await
                    .is_err());
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap()
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(!app.vaults.busy());
                }
                for stage in ["readonly", "revision", "lifetime", "refusal", "panic"] {
                    let app = fixture_app();
                    {
                        let mut s = app.session.lock().unwrap();
                        match stage {
                            "readonly" => s.readonly = true,
                            "revision" => s.revision = 8,
                            "lifetime" => s.lifetime = Uuid::new_v4(),
                            "refusal" => s.outcome = 1,
                            _ => s.outcome = 2,
                        }
                    }
                    assert!(entry_batch_default(app.clone(), action).await.is_err());
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(!app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_ok());
                }
            }
            for destination in ["".to_owned(), "x".repeat(37)] {
                let app = fixture_app();
                assert!(entry_batch(
                    app.clone(),
                    "move",
                    vault::EntryReorder::Up,
                    vec![icon_id(1)],
                    destination
                )
                .await
                .is_err());
                assert_eq!(
                    app.session
                        .lock()
                        .unwrap()
                        .publications
                        .load(Ordering::Acquire),
                    0
                );
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn actual_entry_batch_queued_caller_abort_source_aba_revision_lifetime_readonly_reject_publication(
        ) {
            for action in ["reorder", "previous", "move"] {
                for stage in ["abort", "readonly", "revision", "lifetime", "aba"] {
                    let app = fixture_app();
                    let (block, release) = Block::new();
                    *tauri::async_runtime::QUEUE.lock().unwrap() = Some(block.clone());
                    let task_app = app.clone();
                    let action = action.to_owned();
                    let task = tokio::spawn(async move {
                        entry_batch_default(task_app, &action).await.map(|_| ())
                    });
                    block.started.notified().await;
                    assert!(app.vaults.busy());
                    assert!(command::custom_icons::reserve_icon_worker().is_err());
                    let task = if stage == "abort" {
                        task.abort();
                        assert!(task.await.unwrap_err().is_cancelled());
                        None
                    } else {
                        if stage == "aba" {
                            app.vaults.switch("other");
                            app.vaults.switch(ID);
                        } else {
                            let mut s = app.session.lock().unwrap();
                            match stage {
                                "readonly" => s.readonly = true,
                                "revision" => s.revision = 8,
                                _ => s.lifetime = Uuid::new_v4(),
                            }
                        }
                        Some(task)
                    };
                    release.send(()).unwrap();
                    if let Some(task) = task {
                        assert!(task.await.unwrap().is_err());
                    }
                    wait(|| !app.vaults.busy()).await;
                    assert_eq!(
                        app.session
                            .lock()
                            .unwrap()
                            .publications
                            .load(Ordering::Acquire),
                        0
                    );
                    assert!(command::custom_icons::reserve_icon_worker().is_ok());
                }
            }
        }
    }
}
