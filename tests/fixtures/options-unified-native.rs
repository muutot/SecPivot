#![allow(dead_code, unused_imports, non_snake_case)]
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};
use zeroize::Zeroize;

mod config {
    pub const RECENT_FILES_MAX: usize = 12;
    pub mod settings { /* SETTINGS_SOURCE */
    }
    use super::*;
    pub struct ConfigStore {
        pub value: Mutex<settings::AppConfig>,
        pub failed: AtomicBool,
    }
    impl Default for ConfigStore {
        fn default() -> Self {
            Self {
                value: Mutex::new(settings::AppConfig::default()),
                failed: AtomicBool::new(false),
            }
        }
    }
    impl ConfigStore {
        pub fn get(&self) -> Result<settings::AppConfig, String> {
            if self.failed.load(Ordering::SeqCst) {
                return Err("synthetic-config-refusal".into());
            }
            Ok(self.value.lock().unwrap().clone())
        }
        /* CONFIG_SCALARS */
    }
}

mod tauri {
    use super::*;
    use std::any::{Any, TypeId};
    pub trait Manager {}
    pub trait Emitter {}
    #[derive(Clone)]
    pub struct AppHandle(pub Arc<Shared>);
    pub struct Shared {
        pub states: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
        pub events: Mutex<Vec<(String, serde_json::Value)>>,
        pub dialogs: Mutex<Vec<crate::dialog::Pending>>,
        pub actions: Mutex<Vec<String>>,
        pub main_tasks: Mutex<Vec<Box<dyn FnOnce() + Send>>>,
        pub inline: AtomicBool,
        pub missing: AtomicBool,
        pub write_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        pub opener_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
        pub writes: AtomicUsize,
        pub fail_write: AtomicBool,
        pub fail_open: AtomicBool,
        pub min_fail: AtomicBool,
    }
    impl Manager for AppHandle {}
    impl Emitter for AppHandle {}
    pub struct State<'a, T: ?Sized>(pub &'a T);
    impl<T: ?Sized> std::ops::Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    impl<T: ?Sized> State<'_, T> {
        pub fn inner(&self) -> &T {
            self.0
        }
    }
    #[derive(Clone)]
    pub struct WebviewWindow(pub AppHandle);
    #[derive(Clone, Copy)]
    pub struct Hwnd(pub *mut std::ffi::c_void);
    impl AppHandle {
        pub fn state<T: Any + Send + Sync>(&self) -> State<'_, T> {
            State(
                self.0
                    .states
                    .get(&TypeId::of::<T>())
                    .unwrap()
                    .downcast_ref()
                    .unwrap(),
            )
        }
        pub fn try_state<T: Any + Send + Sync>(&self) -> Option<State<'_, T>> {
            self.0
                .states
                .get(&TypeId::of::<T>())
                .and_then(|v| v.downcast_ref())
                .map(State)
        }
        pub fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            (!self.0.missing.load(Ordering::SeqCst) && label == "main")
                .then(|| WebviewWindow(self.clone()))
        }
        pub fn emit(&self, name: &str, value: impl serde::Serialize) -> Result<(), String> {
            self.0
                .events
                .lock()
                .unwrap()
                .push((name.into(), serde_json::to_value(value).unwrap()));
            Ok(())
        }
        pub fn emit_to(
            &self,
            _label: &str,
            name: &str,
            value: impl serde::Serialize,
        ) -> Result<(), String> {
            self.emit(name, value)
        }
        pub fn run_on_main_thread(
            &self,
            job: impl FnOnce() + Send + 'static,
        ) -> Result<(), String> {
            if self.0.inline.load(Ordering::SeqCst) {
                job()
            } else {
                self.0.main_tasks.lock().unwrap().push(Box::new(job))
            }
            Ok(())
        }
        pub fn drain_main(&self) {
            loop {
                let jobs = std::mem::take(&mut *self.0.main_tasks.lock().unwrap());
                if jobs.is_empty() {
                    break;
                }
                for job in jobs {
                    job();
                }
            }
        }
    }
    impl WebviewWindow {
        pub fn label(&self) -> &str {
            "main"
        }
        pub fn app_handle(&self) -> &AppHandle {
            &self.0
        }
        pub fn hwnd(&self) -> Result<Hwnd, String> {
            Ok(Hwnd(100usize as _))
        }
        pub fn show(&self) -> Result<(), String> {
            self.0 .0.actions.lock().unwrap().push("show".into());
            Ok(())
        }
        pub fn unminimize(&self) -> Result<(), String> {
            self.0 .0.actions.lock().unwrap().push("unminimize".into());
            Ok(())
        }
        pub fn set_focus(&self) -> Result<(), String> {
            self.0 .0.actions.lock().unwrap().push("focus".into());
            Ok(())
        }
        pub fn minimize(&self) -> Result<(), String> {
            if self.0 .0.min_fail.load(Ordering::SeqCst) {
                return Err("synthetic-min-refusal".into());
            }
            let app = self.0.clone();
            self.0
                .run_on_main_thread(move || app.0.actions.lock().unwrap().push("minimize".into()))
        }
        pub fn is_minimized(&self) -> Result<bool, String> {
            Ok(false)
        }
        pub fn set_always_on_top(&self, value: bool) -> Result<(), String> {
            crate::windows_sys::win().lock().unwrap().topmost = value;
            self.0
                 .0
                .actions
                .lock()
                .unwrap()
                .push(format!("topmost:{value}"));
            Ok(())
        }
        pub fn emit(&self, name: &str, value: impl serde::Serialize) -> Result<(), String> {
            self.0.emit(name, value)
        }
        pub fn run_on_main_thread(
            &self,
            job: impl FnOnce() + Send + 'static,
        ) -> Result<(), String> {
            self.0.run_on_main_thread(job)
        }
    }
    pub mod async_runtime {
        pub use tokio::task::{spawn, spawn_blocking};
    }
}

mod dialog {
    use super::*;
    #[derive(Clone, Debug)]
    pub enum MessageDialogResult {
        Yes,
        No,
        Cancel,
        Custom(String),
    }
    #[derive(Clone, Debug)]
    pub enum MessageDialogButtons {
        YesNoCancelCustom(String, String, String),
    }
    #[derive(Clone, Debug)]
    pub enum MessageDialogKind {
        Warning,
        Error,
    }
    pub struct Pending {
        pub text: String,
        pub buttons: Option<MessageDialogButtons>,
        pub callback: Box<dyn FnOnce(MessageDialogResult) + Send>,
    }
    pub trait DialogExt {
        fn dialog(&self) -> Builder;
    }
    pub struct Builder {
        app: tauri::AppHandle,
        text: String,
        buttons: Option<MessageDialogButtons>,
    }
    impl DialogExt for tauri::AppHandle {
        fn dialog(&self) -> Builder {
            Builder {
                app: self.clone(),
                text: String::new(),
                buttons: None,
            }
        }
    }
    impl Builder {
        pub fn message(mut self, text: impl Into<String>) -> Self {
            self.text = text.into();
            self
        }
        pub fn title(self, _title: &str) -> Self {
            self
        }
        pub fn kind(self, _kind: MessageDialogKind) -> Self {
            self
        }
        pub fn buttons(mut self, buttons: MessageDialogButtons) -> Self {
            self.buttons = Some(buttons);
            self
        }
        pub fn parent(self, _parent: &tauri::WebviewWindow) -> Self {
            self
        }
        pub fn show_with_result(self, callback: impl FnOnce(MessageDialogResult) + Send + 'static) {
            self.app.0.dialogs.lock().unwrap().push(Pending {
                text: self.text,
                buttons: self.buttons,
                callback: Box::new(callback),
            });
        }
    }
}
mod tauri_plugin_opener {
    use super::*;
    pub trait OpenerExt {
        fn opener(&self) -> Opener;
    }
    pub struct Opener(tauri::AppHandle);
    impl OpenerExt for tauri::AppHandle {
        fn opener(&self) -> Opener {
            Opener(self.clone())
        }
    }
    impl Opener {
        fn action(&self, name: &str) -> Result<(), String> {
            self.0 .0.actions.lock().unwrap().push(name.into());
            if let Some(hook) = self.0 .0.opener_hook.lock().unwrap().take() {
                hook()
            }
            if self.0 .0.fail_open.load(Ordering::SeqCst) {
                Err("synthetic-opener-refusal".into())
            } else {
                Ok(())
            }
        }
        pub fn open_path(&self, _path: &str, _with: Option<&str>) -> Result<(), String> {
            self.action("open-path")
        }
        pub fn reveal_item_in_dir(&self, _path: impl AsRef<std::path::Path>) -> Result<(), String> {
            self.action("reveal-path")
        }
        pub fn open_url(&self, _url: &str, _with: Option<&str>) -> Result<(), String> {
            self.action("open-url")
        }
    }
}
mod synthetic {
    use super::*;
    pub fn current_exe() -> std::io::Result<std::path::PathBuf> {
        Ok("C:/synthetic/SecPivot.exe".into())
    }
    pub struct Command {
        program: String,
        args: Vec<String>,
    }
    impl Command {
        pub fn new(program: &str) -> Self {
            Self {
                program: program.into(),
                args: vec![],
            }
        }
        pub fn args(&mut self, args: &[String]) -> &mut Self {
            self.args = args.to_vec();
            self
        }
        pub fn spawn(&mut self) -> Result<(), String> {
            COMMANDS
                .lock()
                .unwrap()
                .push((self.program.clone(), self.args.clone()));
            Ok(())
        }
    }
    pub static COMMANDS: Mutex<Vec<(String, Vec<String>)>> = Mutex::new(Vec::new());
}

mod vault {
    use super::*;
    /* XML_EXPORT_SCOPE_SOURCE */
    pub struct SessionEndSignal {
        pending: AtomicBool,
        callback: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    }
    impl SessionEndSignal {
        pub fn is_pending(&self) -> bool {
            self.pending.load(Ordering::SeqCst)
        }
        pub fn end(&self) {
            if self.pending.swap(false, Ordering::SeqCst) {
                if let Some(f) = self.callback.lock().unwrap().take() {
                    f()
                }
            }
        }
    }
    pub struct VaultSession {
        pub history_lifetime: uuid::Uuid,
        pub revision: u64,
        pub hash: [u8; 32],
        pub open: bool,
        pub dirty: bool,
        pub url: String,
        pub override_url: Option<String>,
        pub preparation_hook: Option<Box<dyn FnOnce() + Send>>,
        pub change_during_preparation: bool,
        pub scoped_preparations: Vec<(String, bool)>,
        pub source_reads: AtomicUsize,
    }
    impl Default for VaultSession {
        fn default() -> Self {
            Self {
                history_lifetime: uuid::Uuid::new_v4(),
                revision: 0,
                hash: [1; 32],
                open: true,
                dirty: false,
                url: "https://synthetic.example".into(),
                override_url: None,
                preparation_hook: None,
                change_during_preparation: false,
                scoped_preparations: Vec::new(),
                source_reads: AtomicUsize::new(0),
            }
        }
    }
    impl VaultSession {
        pub fn is_open(&self) -> bool {
            self.open
        }
        pub fn has_unsaved_changes(&self) -> bool {
            self.dirty
        }
        pub fn has_lifetime(&self, lifetime: uuid::Uuid) -> bool {
            self.is_open() && self.history_lifetime == lifetime
        }
        pub fn source_read_origin(&self) -> Result<(uuid::Uuid, u64, [u8; 32]), String> {
            self.source_reads.fetch_add(1, Ordering::Release);
            if !self.open {
                return Err(open_file::CANCELLED.into());
            }
            Ok((self.history_lifetime, self.revision, self.hash))
        }
        pub fn autotype_origin(&self) -> (uuid::Uuid, u64) {
            (self.history_lifetime, self.revision)
        }
        pub fn autotype_context(
            &self,
            _id: &str,
        ) -> Result<crate::platform::autotype::AutotypeContext, String> {
            Ok(crate::platform::autotype::AutotypeContext {
                url: self.url.clone(),
                password: "synthetic-private-value".into(),
                ..Default::default()
            })
        }
        pub fn get_entry_override_url(&self, _id: &str) -> Result<Option<String>, String> {
            Ok(self.override_url.clone())
        }
        pub fn export_csv_content(&mut self) -> Result<String, String> {
            self.prepare("csv")
        }
        pub fn export_xml_content(&mut self) -> Result<String, String> {
            self.prepare("xml")
        }
        pub fn export_scoped_xml_content(
            &mut self,
            scope: &XmlExportScope,
            parents: bool,
        ) -> Result<String, String> {
            let selection = match scope {
                XmlExportScope::All {} => "all".to_owned(),
                XmlExportScope::Group { uuid } => format!("group:{uuid}"),
                XmlExportScope::Entries { uuids } => format!("entries:{}", uuids.join(",")),
            };
            self.scoped_preparations.push((selection, parents));
            self.prepare("xml-scoped")
        }
        pub fn emergency_sheet_content(&mut self, include: bool) -> Result<String, String> {
            self.prepare(if include {
                "html-private"
            } else {
                "html-public"
            })
        }
        fn prepare(&mut self, kind: &str) -> Result<String, String> {
            if let Some(hook) = self.preparation_hook.take() {
                hook()
            }
            if self.change_during_preparation {
                self.revision += 1
            }
            Ok(format!("synthetic-{kind}"))
        }
    }
    pub struct Tab {
        pub session_id: String,
        pub path: String,
    }
    pub struct VaultSessions {
        pub active: Mutex<String>,
        pub parked: Mutex<HashMap<String, VaultSession>>,
        pub closing: AtomicBool,
        pub signals: Mutex<Vec<Arc<SessionEndSignal>>>,
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                active: Mutex::new("synthetic-A".into()),
                parked: Mutex::new(HashMap::new()),
                closing: AtomicBool::new(false),
                signals: Mutex::new(vec![]),
            }
        }
    }
    impl VaultSessions {
        pub fn is_closing(&self) -> bool {
            self.closing.load(Ordering::SeqCst)
        }
        pub fn active_id(&self) -> Option<String> {
            Some(self.active.lock().unwrap().clone())
        }
        pub fn watch_active_end(
            &self,
            callback: impl FnOnce() + Send + 'static,
        ) -> Arc<SessionEndSignal> {
            let signal = Arc::new(SessionEndSignal {
                pending: AtomicBool::new(true),
                callback: Mutex::new(Some(Box::new(callback))),
            });
            self.signals.lock().unwrap().push(signal.clone());
            signal
        }
        pub fn switch(&self, id: &str) {
            for signal in self.signals.lock().unwrap().drain(..) {
                signal.end()
            }
            *self.active.lock().unwrap() = id.into();
        }
        pub fn with_session_mut<T>(
            &self,
            active: &mut VaultSession,
            id: Option<&str>,
            f: impl FnOnce(&mut VaultSession) -> Result<T, String>,
        ) -> Result<T, String> {
            if id.is_none() || id == self.active_id().as_deref() {
                f(active)
            } else {
                let mut parked = self.parked.lock().unwrap();
                f(parked.get_mut(id.unwrap()).ok_or(open_file::CANCELLED)?)
            }
        }
        pub fn autotype_origin_current(
            &self,
            active: &VaultSession,
            source: (uuid::Uuid, u64),
        ) -> bool {
            active.is_open() && active.autotype_origin() == source
                || self
                    .parked
                    .lock()
                    .unwrap()
                    .values()
                    .any(|v| v.is_open() && v.autotype_origin() == source)
        }
        pub fn workspace_lock_origins(
            &self,
            active: &VaultSession,
        ) -> Result<Vec<(String, uuid::Uuid)>, String> {
            let mut out = vec![];
            if active.open {
                out.push((self.active_id().unwrap(), active.history_lifetime))
            }
            for (id, v) in self.parked.lock().unwrap().iter() {
                if v.open {
                    out.push((id.clone(), v.history_lifetime))
                }
            }
            out.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(out)
        }
        pub fn try_workspace_lock_origins(
            &self,
            active: &VaultSession,
        ) -> Option<Vec<(String, uuid::Uuid)>> {
            self.workspace_lock_origins(active).ok()
        }
        pub fn with_empty_workspace(&self, active: &VaultSession, f: impl FnOnce()) {
            if !active.open && !self.parked.lock().unwrap().values().any(|v| v.open) {
                f()
            }
        }
        pub fn list(&self, active: &VaultSession) -> Vec<Tab> {
            self.workspace_lock_origins(active)
                .unwrap()
                .into_iter()
                .map(|(id, _)| Tab {
                    session_id: id,
                    path: "C:/synthetic/closed.kdbx".into(),
                })
                .collect()
        }
    }
    pub mod export_destination {
        pub fn resolve_destination(path: &std::path::Path) -> Result<std::path::PathBuf, String> {
            if crate::EXPORT_DESTINATION_FAIL.load(crate::Ordering::Acquire) {
                Err("EXPORT_DESTINATION_INVALID".into())
            } else {
                Ok(path.to_owned())
            }
        }
        pub fn refuse_open_sources(
            path: &std::path::Path,
            reserved: &[std::path::PathBuf],
        ) -> Result<(), String> {
            if reserved.iter().any(|item| item == path) {
                Err("EXPORT_DESTINATION_IS_OPEN_DATABASE".into())
            } else {
                Ok(())
            }
        }
    }
    pub fn read_keyfile(
        path: Option<&std::path::Path>,
    ) -> Result<Option<crate::ObservedExportBytes>, String> {
        if path.is_none() {
            return Ok(None);
        }
        crate::EXPORT_KEYFILE_READS.fetch_add(1, crate::Ordering::Release);
        if crate::EXPORT_KEYFILE_FAIL.load(crate::Ordering::Acquire) {
            return Err("synthetic-keyfile-read-refusal".into());
        }
        if let Some(hook) = crate::EXPORT_READ_HOOK.lock().unwrap().take() {
            hook();
        }
        Ok(Some(crate::ObservedExportBytes(vec![83; 32])))
    }
    pub mod file_io {
        pub fn write_named(
            path: &std::path::Path,
            bytes: &[u8],
            _label: &str,
        ) -> Result<(), String> {
            let app = super::CURRENT_APP.lock().unwrap().as_ref().unwrap().clone();
            assert!(app
                .state::<crate::Mutex<super::VaultSession>>()
                .try_lock()
                .is_err());
            if let Some(hook) = app.0.write_hook.lock().unwrap().take() {
                hook();
            }
            if app.0.fail_write.load(crate::Ordering::Acquire) {
                return Err("synthetic-write-refusal".into());
            }
            let root = std::env::var("SECPIVOT_FIXTURE_DIR").unwrap();
            assert!(path.starts_with(root));
            std::fs::write(path, bytes).map_err(|_| "synthetic-write-refusal".to_owned())?;
            app.0.writes.fetch_add(1, crate::Ordering::Release);
            Ok(())
        }

        pub fn read(_path: &std::path::Path, _label: &str) -> Result<Vec<u8>, String> {
            Err("synthetic-local-read-disabled".into())
        }
    }
    pub mod helpers {
        pub struct Probe {
            pub kind: &'static str,
            pub note: String,
        }
        pub fn probe_vault_bytes(_bytes: &[u8]) -> Probe {
            Probe {
                kind: "kdbx",
                note: String::new(),
            }
        }
    }
    pub mod open_file { /* OPEN_FILE_SOURCE */
    }
    pub mod close {
        use super::*;
        pub const CANCELLED: &str = "VAULT_CLOSE_CANCELLED";
        pub const BUSY: &str = "VAULT_CLOSE_BUSY";
        #[derive(Debug, PartialEq)]
        pub enum CloseDecision {
            Save,
            Discard,
            Cancel,
        }
        pub struct ClosePrompt {
            pub file_name: String,
        }
        pub enum CloseTarget {
            All { keep_rpc: bool },
        }
        pub async fn close_with_save_admitted<P, PF, A>(
            vaults: &VaultSessions,
            active: &Mutex<VaultSession>,
            target: CloseTarget,
            auto_save: bool,
            mut prompt: P,
            mut admit: A,
        ) -> Result<(), String>
        where
            P: FnMut(ClosePrompt) -> PF,
            PF: std::future::Future<Output = Result<CloseDecision, String>>,
            A: FnMut(&VaultSession) -> Result<(), String>,
        {
            admit(&active.lock().unwrap())?;
            let app = CURRENT_APP.lock().unwrap().as_ref().unwrap().clone();
            let CloseTarget::All { keep_rpc } = target;
            app.0
                .actions
                .lock()
                .unwrap()
                .push(format!("close-rpc:{keep_rpc}"));
            if !auto_save {
                match prompt(ClosePrompt {
                    file_name: "synthetic.kdbx".into(),
                })
                .await?
                {
                    CloseDecision::Cancel => return Err(CANCELLED.into()),
                    CloseDecision::Save => app.0.actions.lock().unwrap().push("save".into()),
                    CloseDecision::Discard => {}
                }
            }
            admit(&active.lock().unwrap())?;
            active.lock().unwrap().open = false;
            vaults.parked.lock().unwrap().clear();
            Ok(())
        }
    }
    pub fn write_csv_file(path: &str, content: &str) -> Result<(), String> {
        let app = CURRENT_APP.lock().unwrap().as_ref().unwrap().clone();
        assert!(
            app.state::<Mutex<VaultSession>>().try_lock().is_err(),
            "write must retain source lock"
        );
        if let Some(hook) = app.0.write_hook.lock().unwrap().take() {
            hook()
        }
        if app.0.fail_write.load(Ordering::SeqCst) {
            return Err("synthetic-write-refusal".into());
        }
        let root = std::env::var("SECPIVOT_FIXTURE_DIR").unwrap();
        assert!(std::path::Path::new(path).starts_with(&root));
        std::fs::write(path, content).map_err(|_| "synthetic-write-refusal".to_owned())?;
        app.0.writes.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    pub static CURRENT_APP: Mutex<Option<crate::tauri::AppHandle>> = Mutex::new(None);
}

mod platform {
    pub mod autotype {
        #[derive(Clone, Debug, Default)]
        pub struct AutotypeContext {
            pub username: String,
            pub password: String,
            pub title: String,
            pub url: String,
            pub notes: String,
            pub password_reference_used: bool,
        }
        #[derive(Debug)]
        pub enum AutotypeError {
            Policy(String),
            Input(String),
        }
        pub fn cancel_replay() {}
        pub fn window_state_auto_blocked() -> bool {
            false
        }
        pub mod layout { /* LAYOUT_SOURCE */
        }
        pub mod window {
            /* WINDOW_SOURCE */
            #[cfg(all(test, feature = "windows"))]
            mod unified_window_tests {
                use super::*;
                #[test]
                fn actual_focus_leases_enforce_limit_deadline_live_probe_and_source_revision() {
                    cancel_all();
                    let app = crate::fixture_app();
                    let main = app.get_webview_window("main").unwrap();
                    let focus = EntryMenuFocus::default();
                    let source = app
                        .state::<Mutex<VaultSession>>()
                        .lock()
                        .unwrap()
                        .autotype_origin();
                    let context = Context::capture(&app).unwrap();
                    let live = Arc::new(std::sync::atomic::AtomicBool::new(true));
                    let mut windows = vec![];
                    for _ in 0..LEASE_LIMIT {
                        let probe = live.clone();
                        windows.push(
                            ReplayWindow::prepare(
                                &main,
                                &app,
                                Some(source),
                                Some(context.clone()),
                                focus.clone(),
                                Arc::new(move || probe.load(Ordering::Acquire)),
                                None,
                            )
                            .unwrap(),
                        );
                    }
                    assert!(ReplayWindow::prepare(
                        &main,
                        &app,
                        Some(source),
                        Some(context.clone()),
                        focus.clone(),
                        Arc::new(|| true),
                        None
                    )
                    .is_err());
                    assert!(focus_lease(&app, "synthetic-A").is_some());
                    assert!(focus_lease(&app, "synthetic-B").is_none());
                    for record in records().lock().unwrap().values_mut() {
                        record.until = Instant::now() - Duration::from_millis(1);
                    }
                    assert!(focus_lease(&app, "synthetic-A").is_none());
                    let extra = ReplayWindow::prepare(
                        &main,
                        &app,
                        Some(source),
                        Some(context.clone()),
                        focus.clone(),
                        Arc::new(|| true),
                        None,
                    )
                    .unwrap();
                    app.state::<Mutex<VaultSession>>().lock().unwrap().revision += 1;
                    assert!(!extra.context_current());
                    assert!(focus_lease(&app, "synthetic-A").is_none());
                    drop(extra);
                    drop(windows);
                    cancel_all();
                    assert!(records().lock().unwrap().is_empty());
                }
                #[test]
                fn actual_context_adopts_hotp_revision_only_in_same_lifetime_and_tab_return_stays_invalid(
                ) {
                    let app = crate::fixture_app();
                    let mut context = Context::capture(&app).unwrap();
                    let source = {
                        let active = app.state::<Mutex<VaultSession>>();
                        let mut active = active.lock().unwrap();
                        active.revision += 1;
                        active.autotype_origin()
                    };
                    assert!(!context.current(&app, source));
                    context.bind_source(source);
                    assert!(context.current(&app, source));
                    context.bind_source((uuid::Uuid::new_v4(), source.1));
                    assert!(context.current(&app, source));
                    app.state::<VaultSessions>().switch("synthetic-B");
                    app.state::<VaultSessions>().switch("synthetic-A");
                    assert!(!context.current(&app, source));
                }
                #[test]
                fn actual_window_finish_requires_complete_current_destination_and_latest_minimize_policy(
                ) {
                    cancel_all();
                    let app = crate::fixture_app();
                    let main = app.get_webview_window("main").unwrap();
                    let focus = EntryMenuFocus::default();
                    let source = app
                        .state::<Mutex<VaultSession>>()
                        .lock()
                        .unwrap()
                        .autotype_origin();
                    let context = Context::capture(&app).unwrap();
                    let window = ReplayWindow::prepare(
                        &main,
                        &app,
                        Some(source),
                        Some(context),
                        focus.clone(),
                        Arc::new(|| true),
                        None,
                    )
                    .unwrap();
                    window.finish();
                    assert!(!app.0.actions.lock().unwrap().contains(&"minimize".into()));
                    app.state::<crate::config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .general
                        .minimize_after_auto_type = true;
                    focus.current.store(false, Ordering::Release);
                    window.finish();
                    assert!(!app.0.actions.lock().unwrap().contains(&"minimize".into()));
                    focus.current.store(true, Ordering::Release);
                    window.finish();
                    assert_eq!(
                        app.0
                            .actions
                            .lock()
                            .unwrap()
                            .iter()
                            .filter(|a| *a == "minimize")
                            .count(),
                        1
                    );
                    app.state::<VaultSessions>()
                        .closing
                        .store(true, Ordering::Release);
                    window.finish();
                    assert_eq!(
                        app.0
                            .actions
                            .lock()
                            .unwrap()
                            .iter()
                            .filter(|a| *a == "minimize")
                            .count(),
                        1
                    );
                    drop(window);
                    cancel_all();
                }
                #[test]
                fn actual_topmost_restores_latest_saved_intent_unless_new_explicit_write_supersedes_guard(
                ) {
                    for explicit in [false, true] {
                        let app = crate::fixture_app();
                        let main = app.get_webview_window("main").unwrap();
                        app.state::<crate::config::ConfigStore>()
                            .value
                            .lock()
                            .unwrap()
                            .general
                            .always_on_top = true;
                        crate::windows_sys::win().lock().unwrap().topmost = true;
                        let guard = TopmostGuard::prepare(&main).unwrap();
                        assert!(!crate::windows_sys::win().lock().unwrap().topmost);
                        if explicit {
                            set_topmost(&app, false).unwrap();
                        }
                        drop(guard);
                        assert_eq!(crate::windows_sys::win().lock().unwrap().topmost, !explicit);
                    }
                    let app = crate::fixture_app();
                    let main = app.get_webview_window("main").unwrap();
                    app.state::<crate::config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .general
                        .always_on_top = true;
                    let guard = TopmostGuard::prepare(&main).unwrap();
                    app.state::<crate::config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .general
                        .always_on_top = false;
                    drop(guard);
                    assert!(!crate::windows_sys::win().lock().unwrap().topmost);
                }
            }
        }
    }
    pub mod dpapi {
        pub fn protect_bytes_with_entropy(bytes: &[u8], entropy: &[u8]) -> Result<Vec<u8>, String> {
            assert_eq!(entropy, &[0xA5, 0x74, 0x2E, 0xEC]);
            Ok(bytes.to_vec())
        }
    }
    pub mod url_override { /* URL_OVERRIDE_SOURCE */
    }
    pub mod credential {
        pub fn forget(_path: &str) -> Result<(), String> {
            let app = crate::vault::CURRENT_APP
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .clone();
            app.0.actions.lock().unwrap().push("forget".into());
            Ok(())
        }
    }
    pub mod focus {
        use std::sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc,
        };
        #[derive(Clone)]
        pub struct EntryMenuFocus {
            pub valid: Arc<AtomicBool>,
            pub current: Arc<AtomicBool>,
            pub layout: Arc<AtomicUsize>,
        }
        impl Default for EntryMenuFocus {
            fn default() -> Self {
                Self {
                    valid: Arc::new(AtomicBool::new(true)),
                    current: Arc::new(AtomicBool::new(true)),
                    layout: Arc::new(AtomicUsize::new(20)),
                }
            }
        }
        impl EntryMenuFocus {
            pub fn is_current(&self) -> bool {
                self.current.load(Ordering::SeqCst) && self.valid()
            }
            pub fn valid(&self) -> bool {
                self.valid.load(Ordering::SeqCst)
            }
            pub fn keyboard_layout(&self) -> Option<usize> {
                self.valid()
                    .then(|| self.layout.load(Ordering::SeqCst))
                    .filter(|id| *id != 0)
            }
        }
        pub fn entry_menu_popup_foreground_allowed(
            _main: &crate::tauri::WebviewWindow,
            focus: Option<&EntryMenuFocus>,
        ) -> bool {
            focus.is_some_and(EntryMenuFocus::valid)
        }
    }
}
mod exit {
    pub fn request_after_lock(app: &crate::tauri::AppHandle, timed: bool) -> bool {
        app.0
            .actions
            .lock()
            .unwrap()
            .push(format!("exit-check:{timed}"));
        false
    }
}
mod commands {
    use super::*;
    use crate::vault::{VaultSession, VaultSessions};
    pub fn with_vault_session<T>(
        vaults: &VaultSessions,
        session: &Mutex<VaultSession>,
        id: Option<&str>,
        f: impl FnOnce(&mut VaultSession) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut active = session.lock().unwrap();
        vaults.with_session_mut(&mut active, id, f)
    }
    pub fn with_resolved_vault_session<T>(
        vaults: &VaultSessions,
        session: &Mutex<VaultSession>,
        id: Option<&str>,
        f: impl FnOnce(&mut VaultSession) -> Result<T, String>,
    ) -> Result<(String, T), String> {
        let id = id
            .map(str::to_owned)
            .or_else(|| vaults.active_id())
            .ok_or(crate::vault::open_file::CANCELLED)?;
        let result = with_vault_session(vaults, session, Some(&id), f)?;
        Ok((id, result))
    }
    pub mod clipboard {
        pub fn clear_our_copy_on_lock(app: &crate::tauri::AppHandle) -> Result<(), String> {
            app.0
                .actions
                .lock()
                .unwrap()
                .push("clear-owned-copy".into());
            Ok(())
        }
    }
    pub mod credentials { /* EXPORT_CREDENTIALS_SOURCE */
    }
    pub mod entries {
        pub use super::exports::ExportResult;
    }
    pub mod encrypted_export {
        /* ENCRYPTED_EXPORT_COMMAND_SOURCE */
        pub fn observed_key(keyfile: Option<String>) -> ExportKey {
            ExportKey {
                password: super::credentials::VaultPassword::new(crate::ObservedPassword(
                    "synthetic-output-only".into(),
                )),
                keyfile,
            }
        }
    }
    pub mod vault_open { /* VAULT_OPEN_SOURCE */
    }
    pub mod url_open { /* URL_OPEN_SOURCE */
    }
    pub mod exports {
        use super::{
            vault_open::{OpenGuard, OperationGuard},
            with_resolved_vault_session, with_vault_session,
        };
        use crate::tauri_plugin_opener::OpenerExt;
        use crate::{
            config::ConfigStore,
            tauri,
            vault::{self, VaultSession, VaultSessions},
        };
        use std::{path::Path, sync::Mutex}; /* EXPORT_SOURCE */
    }
    pub mod vault {
        pub fn cleanup_closed_workspace(app: &crate::tauri::AppHandle) {
            app.0
                .actions
                .lock()
                .unwrap()
                .push("workspace-cleanup".into());
        }
    }
    pub mod vault_close {
        use crate::dialog::{
            DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
        };
        use crate::{
            config::ConfigStore,
            tauri,
            vault::{
                close::{CloseDecision, ClosePrompt, CloseTarget},
                VaultSession, VaultSessions,
            },
        };
        use std::sync::Mutex; /* DIALOG_ACTIVITY_SOURCE */ /* CLOSE_PROMPT_SOURCE */
        /* CLOSE_SYSTEM_SOURCE */ /* BACKGROUND_FINISH_SOURCE */ /* BACKGROUND_FAILURE_SOURCE */
    }
}
mod system_lock {
    /* SYSTEM_CORE_SOURCE */
    #[cfg(feature = "windows")]
    mod windows {
        /* SYSTEM_WINDOWS_SOURCE */
        #[cfg(test)]
        mod window_tests {
            use super::*;
            #[test]
            fn actual_wndproc_keeps_minimize_edge_before_native_attempt_and_preserves_original_result(
            ) {
                crate::runtime().block_on(async {
                    let app = crate::fixture_app();
                    app.state::<crate::config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .security
                        .lock_on_window_minimize = true;
                    install(&app);
                    let data = crate::synthetic_windows::DATA.load(Ordering::Acquire);
                    assert_ne!(data, 0);
                    let hwnd = 100usize as HWND;
                    {
                        let config = app.state::<crate::config::ConfigStore>();
                        let _guard = config.value.lock().unwrap();
                        assert_eq!(
                            unsafe { process_message(hwnd, WM_SIZE, SIZE_MINIMIZED, 0, data) },
                            42
                        );
                    }
                    assert!(unsafe { &*(data as *const Hook) }.minimized.get());
                    assert!(!app
                        .state::<SystemLockState>()
                        .queued
                        .load(Ordering::Acquire));
                    // A repeated minimized message has no edge after refusal.
                    unsafe { process_message(hwnd, WM_SIZE, SIZE_MINIMIZED, 0, data) };
                    assert!(!app
                        .state::<SystemLockState>()
                        .queued
                        .load(Ordering::Acquire));
                    unsafe { process_message(hwnd, WM_SIZE, 0, 0, data) };
                    unsafe { process_message(hwnd, WM_SIZE, SIZE_MINIMIZED, 0, data) };
                    crate::pending_dialog(&app).await;
                    assert_eq!(app.0.dialogs.lock().unwrap().len(), 1);
                    unsafe { process_message(hwnd, WM_SIZE, SIZE_MINIMIZED, 0, data) };
                    assert_eq!(app.0.dialogs.lock().unwrap().len(), 1);
                    crate::answer(&app, crate::dialog::MessageDialogResult::Cancel);
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    while app
                        .state::<SystemLockState>()
                        .queued
                        .load(Ordering::Acquire)
                    {
                        assert!(std::time::Instant::now() < deadline);
                        tokio::task::yield_now().await;
                    }
                    unsafe { process_message(hwnd, WM_SIZE, SIZE_MINIMIZED, 0, data) };
                    assert!(app.0.dialogs.lock().unwrap().is_empty());
                    assert_eq!(
                        unsafe { process_message(hwnd, WM_NCDESTROY, 0, 0, data) },
                        42
                    );
                    assert_eq!(
                        app.state::<SystemLockState>()
                            .supported
                            .load(Ordering::Acquire),
                        0
                    );
                    assert_eq!(crate::synthetic_windows::DATA.load(Ordering::Acquire), 0);
                });
            }
        }
    }
    #[cfg(feature = "windows")]
    mod worker { /* SYSTEM_WORKER_SOURCE */
    }
    /* AUTO_MINIMIZE_SOURCE */
    #[cfg(not(feature = "windows"))]
    pub fn window_state_auto_blocked() -> bool {
        WINDOW_ACTIVITY.load(Ordering::Acquire) != 0
    }
    #[cfg(test)]
    mod unified_tests {
        use super::*;
        #[test]
        fn tickets_use_complete_non_uuid_workspace_lifetimes_and_expire_only_before_admission() {
            let app = crate::fixture_app();
            let vaults = app.state::<VaultSessions>();
            let active = app.state::<Mutex<VaultSession>>();
            let mut ticket = Ticket {
                id: "synthetic-request".into(),
                reasons: SESSION,
                origins: vaults
                    .workspace_lock_origins(&active.lock().unwrap())
                    .unwrap(),
                created_at: Instant::now(),
            };
            let state = app.state::<SystemLockState>();
            state
                .supported
                .store(SESSION | WINDOW_MINIMIZE, Ordering::Release);
            assert!(ticket.ready());
            assert!(ticket.current(&app, &vaults, &active.lock().unwrap()));
            ticket.created_at = Instant::now() - Duration::from_secs(3);
            assert!(!ticket.ready());
            assert!(ticket.current(&app, &vaults, &active.lock().unwrap()));
            active.lock().unwrap().revision += 1;
            assert!(ticket.current(&app, &vaults, &active.lock().unwrap()));
            vaults
                .parked
                .lock()
                .unwrap()
                .insert("provider-slot:non-uuid".into(), VaultSession::default());
            assert!(!ticket.current(&app, &vaults, &active.lock().unwrap()));
            ticket.origins = vaults
                .workspace_lock_origins(&active.lock().unwrap())
                .unwrap();
            assert!(ticket.current(&app, &vaults, &active.lock().unwrap()));
            vaults
                .parked
                .lock()
                .unwrap()
                .get_mut("provider-slot:non-uuid")
                .unwrap()
                .history_lifetime = uuid::Uuid::new_v4();
            assert!(!ticket.current(&app, &vaults, &active.lock().unwrap()));
        }
        #[cfg(feature = "windows")]
        #[test]
        fn worker_keeps_single_attempt_until_native_prompt_callback_and_reports_complete_topology()
        {
            crate::runtime().block_on(async {
                for answer in [
                    crate::dialog::MessageDialogResult::Yes,
                    crate::dialog::MessageDialogResult::No,
                    crate::dialog::MessageDialogResult::Cancel,
                ] {
                    let app = crate::fixture_app();
                    let state = app.state::<SystemLockState>();
                    state
                        .supported
                        .store(SESSION | WINDOW_MINIMIZE, Ordering::Release);
                    let lifetime = app
                        .state::<Mutex<VaultSession>>()
                        .lock()
                        .unwrap()
                        .history_lifetime;
                    app.state::<VaultSessions>()
                        .parked
                        .lock()
                        .unwrap()
                        .insert("remote-slot:non-uuid".into(), VaultSession::default());
                    worker::dispatch(&app, SESSION);
                    crate::pending_dialog(&app).await;
                    assert!(state.queued.load(Ordering::Acquire));
                    worker::dispatch(&app, SESSION);
                    assert_eq!(app.0.dialogs.lock().unwrap().len(), 1);
                    let cancelled = matches!(answer, crate::dialog::MessageDialogResult::Cancel);
                    crate::answer(&app, answer);
                    let deadline = Instant::now() + Duration::from_secs(2);
                    while state.queued.load(Ordering::Acquire) {
                        assert!(Instant::now() < deadline);
                        tokio::task::yield_now().await;
                    }
                    let phases = app
                        .0
                        .events
                        .lock()
                        .unwrap()
                        .iter()
                        .filter(|(name, _)| name == "background-system-lock")
                        .map(|(_, v)| v.clone())
                        .collect::<Vec<_>>();
                    assert_eq!(phases[0]["phase"], "closing");
                    assert_eq!(
                        phases.last().unwrap()["phase"],
                        if cancelled { "retained" } else { "closed" }
                    );
                    if !cancelled {
                        let ids = phases.last().unwrap()["closedSessionIds"]
                            .as_array()
                            .unwrap();
                        assert!(ids.iter().any(|id| id == "synthetic-A"));
                        assert!(ids.iter().any(|id| id == "remote-slot:non-uuid"));
                    } else {
                        assert_eq!(
                            app.state::<Mutex<VaultSession>>()
                                .lock()
                                .unwrap()
                                .history_lifetime,
                            lifetime
                        );
                    }
                    assert!(state.ticket.lock().unwrap().is_none());
                }
            });
        }
        #[cfg(feature = "windows")]
        #[test]
        fn main_thread_dispatch_refuses_contended_config_source_dialog_and_automatic_minimize_without_waiting(
        ) {
            let app = crate::fixture_app();
            let state = app.state::<SystemLockState>();
            state
                .supported
                .store(SESSION | WINDOW_MINIMIZE, Ordering::Release);
            {
                let config = app.state::<ConfigStore>();
                let _guard = config.value.lock().unwrap();
                worker::dispatch(&app, SESSION);
                assert!(!state.queued.load(Ordering::Acquire));
            }
            {
                let active = app.state::<Mutex<VaultSession>>();
                let _guard = active.lock().unwrap();
                worker::dispatch(&app, SESSION);
                assert!(!state.queued.load(Ordering::Acquire));
            }
            {
                let _guard = crate::commands::vault_close::DialogActivity::new(app.clone());
                worker::dispatch(&app, SESSION);
                assert!(!state.queued.load(Ordering::Acquire));
            }
            {
                let _guard = WindowStateActivity::new();
                worker::dispatch(&app, WINDOW_MINIMIZE);
                assert!(!state.queued.load(Ordering::Acquire));
            }
        }
    }
}

mod synthetic_windows {
    use super::*;
    pub type HWND = *mut std::ffi::c_void;
    pub type WPARAM = usize;
    pub type LPARAM = isize;
    pub type LRESULT = isize;
    pub static DATA: AtomicUsize = AtomicUsize::new(0);
    type Proc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM, usize, usize) -> LRESULT;
    pub unsafe fn SetWindowSubclass(
        _hwnd: HWND,
        _callback: Option<Proc>,
        _id: usize,
        data: usize,
    ) -> i32 {
        DATA.store(data, Ordering::Release);
        1
    }
    pub unsafe fn RemoveWindowSubclass(_hwnd: HWND, _callback: Option<Proc>, _id: usize) -> i32 {
        DATA.store(0, Ordering::Release);
        1
    }
    pub unsafe fn DefSubclassProc(
        _hwnd: HWND,
        _message: u32,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> LRESULT {
        42
    }
    pub unsafe fn WTSRegisterSessionNotification(_hwnd: HWND, _flags: u32) -> i32 {
        1
    }
    pub unsafe fn WTSUnRegisterSessionNotification(_hwnd: HWND) -> i32 {
        1
    }
}
mod reload_cache {
    use crate::vault::open_file;
    use std::{
        collections::VecDeque,
        path::PathBuf,
        sync::{Arc, Mutex, OnceLock},
        time::{Duration, Instant},
    };
    trait RemoteStorage: Send + Sync {}
    /* RELOAD_CACHE_SOURCE */
    #[cfg(test)]
    mod tests {
        use super::*;
        fn ticket(lifetime: uuid::Uuid) -> FileCheck {
            FileCheck {
                source: Source::Local(PathBuf::from("synthetic-only")),
                hash: [0; 32],
                revision: 0,
                lifetime,
            }
        }
        #[test]
        fn actual_decline_cache_is_lifetime_and_ciphertext_specific_bounded_and_expires_without_sleep(
        ) {
            VERSION_DECLINES
                .get_or_init(|| Mutex::new(VecDeque::new()))
                .lock()
                .unwrap()
                .clear();
            let first = ticket(uuid::Uuid::new_v4());
            assert!(!first.version_declined([1; 32]));
            first.remember_version_decline([1; 32]);
            assert!(first.version_declined([1; 32]));
            assert!(!first.version_declined([2; 32]));
            assert!(!first.version_declined([1; 32]));
            first.remember_version_decline([1; 32]);
            if let Some(stale) = Instant::now().checked_sub(Duration::from_secs(30 * 60 + 1)) {
                for row in VERSION_DECLINES.get().unwrap().lock().unwrap().iter_mut() {
                    row.at = stale;
                }
                assert!(!first.version_declined([1; 32]));
            }
            // A freshly booted Windows runner cannot represent an Instant
            // older than the TTL; the remaining cases do not need that row.
            VERSION_DECLINES.get().unwrap().lock().unwrap().clear();
            let mut tickets = vec![];
            for _ in 0..130 {
                let item = ticket(uuid::Uuid::new_v4());
                item.remember_version_decline([3; 32]);
                tickets.push(item);
            }
            assert_eq!(VERSION_DECLINES.get().unwrap().lock().unwrap().len(), 128);
            assert!(!tickets[0].version_declined([3; 32]));
            assert!(tickets[129].version_declined([3; 32]));
            tickets[129].forget_version_decline();
            assert!(!tickets[129].version_declined([3; 32]));
            VERSION_DECLINES.get().unwrap().lock().unwrap().clear();
        }
        #[test]
        fn actual_changed_file_admission_retains_exact_captured_bytes_and_hash() {
            let bytes = crate::header(2);
            let changed = ChangedFile {
                bytes: bytes.clone(),
                hash: [4; 32],
            };
            let (captured, hash) = changed.into_captured().unwrap();
            let authorized = AuthorizedChangedFile::new(captured.authorize(true).unwrap(), hash);
            assert_eq!(authorized.file.bytes(), bytes);
            assert_eq!(authorized.hash, [4; 32]);
        }
    }
}

mod windows_sys {
    use super::*;
    pub struct WinState {
        pub topmost: bool,
        pub dialog_flags: u32,
        pub dialog_result: i32,
        pub dialog_text: String,
    }
    pub fn win() -> &'static Mutex<WinState> {
        static WIN: std::sync::OnceLock<Mutex<WinState>> = std::sync::OnceLock::new();
        WIN.get_or_init(|| {
            Mutex::new(WinState {
                topmost: false,
                dialog_flags: 0,
                dialog_result: 7,
                dialog_text: String::new(),
            })
        })
    }
    pub mod Win32 {
        pub mod UI {
            pub mod Input {
                pub mod KeyboardAndMouse {
                    use std::cell::RefCell;
                    thread_local! {pub static HKL:RefCell<(usize,Vec<(usize,u32)>,bool)>=const{RefCell::new((10,Vec::new(),false))};}
                    pub unsafe fn GetKeyboardLayout(_thread: u32) -> *mut std::ffi::c_void {
                        HKL.with(|h| h.borrow().0 as _)
                    }
                    pub unsafe fn ActivateKeyboardLayout(
                        layout: *mut std::ffi::c_void,
                        flags: u32,
                    ) -> *mut std::ffi::c_void {
                        HKL.with(|h| {
                            let mut h = h.borrow_mut();
                            h.1.push((layout as usize, flags));
                            let old = h.0;
                            if !h.2 {
                                h.0 = layout as usize
                            }
                            old as _
                        })
                    }
                }
            }
            pub mod WindowsAndMessaging {
                pub const GWL_EXSTYLE: i32 = -20;
                pub const WS_EX_TOPMOST: u32 = 8;
                pub const IDYES: i32 = 6;
                pub const IDNO: i32 = 7;
                pub const MB_DEFBUTTON2: u32 = 0x100;
                pub const MB_ICONWARNING: u32 = 0x30;
                pub const MB_YESNO: u32 = 4;
                pub unsafe fn GetWindowLongW(_hwnd: *mut std::ffi::c_void, _index: i32) -> i32 {
                    if crate::windows_sys::win().lock().unwrap().topmost {
                        WS_EX_TOPMOST as i32
                    } else {
                        0
                    }
                }
                pub unsafe fn MessageBoxW(
                    _parent: *mut std::ffi::c_void,
                    text: *const u16,
                    _title: *const u16,
                    flags: u32,
                ) -> i32 {
                    let mut length = 0;
                    while length < 4096 && unsafe { *text.add(length) } != 0 {
                        length += 1
                    }
                    let text = String::from_utf16_lossy(unsafe {
                        std::slice::from_raw_parts(text, length)
                    });
                    let mut state = crate::windows_sys::win().lock().unwrap();
                    state.dialog_flags = flags;
                    state.dialog_text = text;
                    state.dialog_result
                }
            }
        }
    }
}

fn fixture_app() -> tauri::AppHandle {
    use std::any::TypeId;
    let mut states: HashMap<TypeId, Box<dyn std::any::Any + Send + Sync>> = HashMap::new();
    states.insert(
        TypeId::of::<config::ConfigStore>(),
        Box::new(config::ConfigStore::default()),
    );
    states.insert(
        TypeId::of::<vault::VaultSessions>(),
        Box::new(vault::VaultSessions::default()),
    );
    states.insert(
        TypeId::of::<system_lock::SystemLockState>(),
        Box::new(system_lock::SystemLockState::default()),
    );
    states.insert(
        TypeId::of::<Mutex<vault::VaultSession>>(),
        Box::new(Mutex::new(vault::VaultSession::default())),
    );
    let app = tauri::AppHandle(Arc::new(tauri::Shared {
        states,
        events: Mutex::new(vec![]),
        dialogs: Mutex::new(vec![]),
        actions: Mutex::new(vec![]),
        main_tasks: Mutex::new(vec![]),
        inline: AtomicBool::new(true),
        missing: AtomicBool::new(false),
        write_hook: Mutex::new(None),
        opener_hook: Mutex::new(None),
        writes: AtomicUsize::new(0),
        fail_write: AtomicBool::new(false),
        fail_open: AtomicBool::new(false),
        min_fail: AtomicBool::new(false),
    }));
    *vault::CURRENT_APP.lock().unwrap() = Some(app.clone());
    synthetic::COMMANDS.lock().unwrap().clear();
    app.state::<config::ConfigStore>()
        .value
        .lock()
        .unwrap()
        .security
        .lock_on_session_switch = true;
    app.state::<config::ConfigStore>()
        .value
        .lock()
        .unwrap()
        .security
        .lock_on_window_minimize = true;
    app
}
fn header(minor: u16) -> Vec<u8> {
    let mut bytes = vec![3, 217, 162, 154, 103, 251, 75, 181];
    bytes.extend(minor.to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes.extend([9, 8, 7, 6]);
    bytes
}
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(1)
        .enable_all()
        .build()
        .unwrap()
}
async fn pending_dialog(app: &tauri::AppHandle) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while app.0.dialogs.lock().unwrap().is_empty() {
        assert!(std::time::Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
}
fn answer(app: &tauri::AppHandle, result: dialog::MessageDialogResult) {
    let pending = app.0.dialogs.lock().unwrap().remove(0);
    (pending.callback)(result);
}

#[test]
fn exact_header_admission_preserves_ciphertext_and_cannot_authorize_bad_major_or_signature() {
    for minor in [0, 1, 2, 65535] {
        let bytes = header(minor);
        let file = vault::open_file::CapturedOpenFile::new(bytes.clone()).unwrap();
        assert_eq!(file.newer_version().is_some(), minor > 1);
        let approved = file.authorize(true).unwrap();
        assert_eq!(approved.bytes(), bytes);
    }
    let mut major = header(0);
    major[10..12].copy_from_slice(&5u16.to_le_bytes());
    assert!(vault::open_file::CapturedOpenFile::new(major).is_err());
    for mut bytes in [vec![], vec![0; 12], header(2)] {
        if bytes.len() > 12 {
            bytes[0] = 0
        }
        assert!(vault::open_file::CapturedOpenFile::new(bytes).is_err());
    }
    assert!(vault::open_file::CapturedOpenFile::new(header(2))
        .unwrap()
        .authorize(false)
        .is_err());
}
#[test]
fn actual_operation_origin_refuses_revision_hash_lifetime_close_and_caller_drop_but_keeps_live_parked_source(
) {
    let app = fixture_app();
    let vaults = app.state::<vault::VaultSessions>();
    let active = app.state::<Mutex<vault::VaultSession>>();
    let guard = commands::vault_open::OperationGuard::new();
    let source = active.lock().unwrap().source_read_origin().unwrap();
    let origin = guard.bind("synthetic-A".into(), source);
    assert!(origin.ensure_current(&app).is_ok());
    for changed in [0, 1, 2, 3] {
        let mut target = active.lock().unwrap();
        target.history_lifetime = source.0;
        target.revision = source.1;
        target.hash = source.2;
        target.open = true;
        match changed {
            0 => target.revision += 1,
            1 => target.hash[0] ^= 1,
            2 => target.history_lifetime = uuid::Uuid::new_v4(),
            _ => target.open = false,
        };
        assert!(origin.ensure_target(&target).is_err());
    }
    let mut target = active.lock().unwrap();
    *target = vault::VaultSession::default();
    target.history_lifetime = source.0;
    target.revision = source.1;
    target.hash = source.2;
    let parked = std::mem::take(&mut *target);
    drop(target);
    vaults
        .parked
        .lock()
        .unwrap()
        .insert("synthetic-A".into(), parked);
    *vaults.active.lock().unwrap() = "synthetic-B".into();
    assert!(origin.ensure_current(&app).is_ok());
    drop(guard);
    assert!(origin.ensure_current(&app).is_err());
}
#[test]
fn actual_open_guard_is_sticky_across_tab_return_close_and_abandoned_caller() {
    let app = fixture_app();
    let vaults = app.state::<vault::VaultSessions>();
    let active = app.state::<Mutex<vault::VaultSession>>();
    let guard = commands::vault_open::OpenGuard::capture(&vaults, &active).unwrap();
    let origin = guard.origin();
    vaults.switch("synthetic-B");
    vaults.switch("synthetic-A");
    assert!(origin.ensure_current(&vaults).is_err());
    drop(guard);
    let guard = commands::vault_open::OpenGuard::capture(&vaults, &active).unwrap();
    let origin = guard.origin();
    drop(guard);
    assert!(origin.ensure_current(&vaults).is_err());
    vaults.closing.store(true, Ordering::SeqCst);
    assert!(commands::vault_open::OpenGuard::capture(&vaults, &active).is_err());
}
#[test]
fn committed_upload_completion_accepts_still_live_dirty_source_but_never_new_lifetime_or_abandoned_owner(
) {
    let app = fixture_app();
    let active = app.state::<Mutex<vault::VaultSession>>();
    let guard = commands::vault_open::OperationGuard::new();
    let origin = guard.bind(
        "synthetic-A".into(),
        active.lock().unwrap().source_read_origin().unwrap(),
    );
    let mut source = active.lock().unwrap();
    source.revision += 1;
    source.hash[0] ^= 1;
    assert!(origin.ensure_target(&source).is_err());
    assert!(origin.ensure_lifetime(&source).is_ok());
    drop(guard);
    assert!(origin.ensure_lifetime(&source).is_err());
}
#[test]
fn actual_native_lock_scalars_apply_timed_exit_and_rpc_policy_without_reclassifying_system_events()
{
    let app = fixture_app();
    let config = app.state::<config::ConfigStore>();
    {
        let mut settings = config.value.lock().unwrap();
        settings.rpc.keep_session_after_lock = true;
        settings.security.exit_instead_of_locking_after_time = true;
        settings.security.always_exit_instead_of_locking = false;
    }
    assert!(config.native_lock_preferences(false).unwrap().1);
    assert!(!config.native_lock_preferences(true).unwrap().1);
    config
        .value
        .lock()
        .unwrap()
        .security
        .always_exit_instead_of_locking = true;
    assert!(!config.native_lock_preferences(false).unwrap().1);
}

#[cfg(not(feature = "windows"))]
#[test]
fn actual_native_newer_version_dialog_distinguishes_decline_cancel_approval_and_caller_abort() {
    runtime().block_on(async {
        for result in [
            dialog::MessageDialogResult::Yes,
            dialog::MessageDialogResult::Cancel,
            dialog::MessageDialogResult::No,
        ] {
            let app = fixture_app();
            let clone = app.clone();
            let task = tokio::spawn(async move {
                let vaults = clone.state::<vault::VaultSessions>();
                let active = clone.state::<Mutex<vault::VaultSession>>();
                let guard = commands::vault_open::OpenGuard::capture(&vaults, &active)?;
                commands::vault_open::authorize(
                    &clone,
                    &clone.state::<config::ConfigStore>(),
                    &vaults,
                    &guard.origin(),
                    vault::open_file::CapturedOpenFile::new(header(2))?,
                )
                .await
                .map(|file| file.bytes().to_vec())
            });
            pending_dialog(&app).await;
            let text = app.0.dialogs.lock().unwrap()[0].text.clone();
            assert!(!text.contains("synthetic-private-value"));
            answer(&app, result.clone());
            let outcome = task.await.unwrap();
            match result {
                dialog::MessageDialogResult::No => assert_eq!(outcome.unwrap(), header(2)),
                dialog::MessageDialogResult::Yes => {
                    assert_eq!(outcome.unwrap_err(), vault::open_file::DECLINED)
                }
                _ => assert_eq!(outcome.unwrap_err(), vault::open_file::CANCELLED),
            }
        }
        let app = fixture_app();
        let clone = app.clone();
        let task = tokio::spawn(async move {
            let guard = commands::vault_open::OpenGuard::capture(
                &clone.state::<vault::VaultSessions>(),
                &clone.state::<Mutex<vault::VaultSession>>(),
            )
            .unwrap();
            commands::vault_open::authorize(
                &clone,
                &clone.state::<config::ConfigStore>(),
                &clone.state::<vault::VaultSessions>(),
                &guard.origin(),
                vault::open_file::CapturedOpenFile::new(header(2)).unwrap(),
            )
            .await
        });
        pending_dialog(&app).await;
        task.abort();
        let _ = task.await;
        assert_eq!(app.0.events.lock().unwrap().last().unwrap().1, true);
        answer(&app, dialog::MessageDialogResult::No);
        assert_eq!(app.0.events.lock().unwrap().last().unwrap().1, false);
    });
}
#[cfg(feature = "windows")]
#[test]
fn actual_windows_version_prompt_is_default_no_and_refuses_cancel_and_stale_owner() {
    runtime().block_on(async {
        for decision in [6, 7, 0] {
            let app = fixture_app();
            windows_sys::win().lock().unwrap().dialog_result = decision;
            let guard = commands::vault_open::OpenGuard::capture(
                &app.state::<vault::VaultSessions>(),
                &app.state::<Mutex<vault::VaultSession>>(),
            )
            .unwrap();
            let result = commands::vault_open::authorize(
                &app,
                &app.state::<config::ConfigStore>(),
                &app.state::<vault::VaultSessions>(),
                &guard.origin(),
                vault::open_file::CapturedOpenFile::new(header(2)).unwrap(),
            )
            .await;
            assert_eq!(result.is_ok(), decision == 6);
            assert_eq!(
                windows_sys::win().lock().unwrap().dialog_flags & 0x100,
                0x100
            );
            if decision == 7 {
                assert_eq!(result.as_ref().err().unwrap(), vault::open_file::DECLINED)
            }
            if decision == 0 {
                assert_eq!(result.as_ref().err().unwrap(), vault::open_file::CANCELLED)
            }
        }
    });
}

#[test]
fn actual_background_cleanup_is_empty_workspace_guarded_and_delayed_minimize_rechecks_new_open() {
    let app = fixture_app();
    app.state::<config::ConfigStore>()
        .value
        .lock()
        .unwrap()
        .security
        .minimize_after_locking = true;
    app.state::<config::ConfigStore>()
        .value
        .lock()
        .unwrap()
        .security
        .remember_password = false;
    commands::vault_close::finish_background_lock(&app, &["C:/synthetic/old.kdbx".into()], false);
    assert!(!app
        .0
        .actions
        .lock()
        .unwrap()
        .iter()
        .any(|a| a == "clear-owned-copy" || a == "forget" || a == "minimize"));
    app.state::<Mutex<vault::VaultSession>>()
        .lock()
        .unwrap()
        .open = false;
    app.0.inline.store(false, Ordering::SeqCst);
    commands::vault_close::finish_background_lock(&app, &["C:/synthetic/old.kdbx".into()], true);
    assert!(app
        .0
        .actions
        .lock()
        .unwrap()
        .contains(&"clear-owned-copy".into()));
    assert!(app.0.actions.lock().unwrap().contains(&"forget".into()));
    app.state::<Mutex<vault::VaultSession>>()
        .lock()
        .unwrap()
        .open = true;
    app.drain_main();
    assert!(!app.0.actions.lock().unwrap().contains(&"minimize".into()));
}
#[test]
fn actual_automatic_minimize_lease_spans_inline_and_delayed_setter_order_and_failure() {
    for inline in [true, false] {
        let app = fixture_app();
        app.0.inline.store(inline, Ordering::SeqCst);
        let main = app.get_webview_window("main").unwrap();
        crate::system_lock::minimize_automatically(&main).unwrap();
        assert_eq!(crate::system_lock::window_state_auto_blocked(), !inline);
        app.drain_main();
        assert!(!crate::system_lock::window_state_auto_blocked());
        assert_eq!(
            app.0
                .actions
                .lock()
                .unwrap()
                .iter()
                .filter(|a| *a == "minimize")
                .count(),
            1
        );
    }
    let app = fixture_app();
    app.0.min_fail.store(true, Ordering::SeqCst);
    assert!(
        crate::system_lock::minimize_automatically(&app.get_webview_window("main").unwrap())
            .is_err()
    );
    assert!(!crate::system_lock::window_state_auto_blocked());
}
#[test]
fn actual_failure_dialog_retains_activity_until_callback_even_when_awaiting_task_aborts() {
    runtime().block_on(async {
        let app = fixture_app();
        let cloned = app.clone();
        let task = tokio::spawn(async move {
            commands::vault_close::show_background_lock_failure(&cloned).await
        });
        pending_dialog(&app).await;
        task.abort();
        let _ = task.await;
        assert_eq!(app.0.events.lock().unwrap().last().unwrap().1, true);
        answer(&app, dialog::MessageDialogResult::Cancel);
        assert_eq!(app.0.events.lock().unwrap().last().unwrap().1, false);
    });
}

#[cfg(feature = "windows")]
#[test]
fn actual_layout_guard_changes_only_sender_thread_and_restores_only_its_owned_hkl() {
    use platform::autotype::layout::LayoutGuard;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::HKL;
    HKL.with(|h| *h.borrow_mut() = (10, vec![], false));
    let focus = platform::focus::EntryMenuFocus::default();
    {
        let mut guard = LayoutGuard::new().unwrap();
        assert!(!guard.prepare(false, Some(&focus)).unwrap());
        assert!(guard.prepare(true, Some(&focus)).unwrap());
        assert!(guard.current(Some(&focus)));
        assert!(!guard.prepare(true, Some(&focus)).unwrap());
        focus.layout.store(30, Ordering::SeqCst);
        assert!(!guard.current(Some(&focus)));
    }
    HKL.with(|h| {
        let h = h.borrow();
        assert_eq!(h.0, 10);
        assert_eq!(h.1, vec![(20, 0), (10, 0)]);
    });
    HKL.with(|h| *h.borrow_mut() = (10, vec![], false));
    {
        let mut guard = LayoutGuard::new().unwrap();
        focus.layout.store(20, Ordering::SeqCst);
        guard.prepare(true, Some(&focus)).unwrap();
        HKL.with(|h| h.borrow_mut().0 = 99);
    }
    HKL.with(|h| assert_eq!(h.borrow().0, 99));
}
#[cfg(feature = "windows")]
#[test]
fn actual_layout_guard_fails_closed_for_null_target_invalid_focus_activation_refusal_and_unwind() {
    use platform::autotype::layout::LayoutGuard;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::HKL;
    for mode in [0, 1, 2] {
        HKL.with(|h| *h.borrow_mut() = (10, vec![], mode == 2));
        let focus = platform::focus::EntryMenuFocus::default();
        if mode == 0 {
            focus.layout.store(0, Ordering::SeqCst)
        }
        if mode == 1 {
            focus.valid.store(false, Ordering::SeqCst)
        }
        assert!(LayoutGuard::new()
            .unwrap()
            .prepare(true, Some(&focus))
            .is_err());
    }
    HKL.with(|h| *h.borrow_mut() = (10, vec![], false));
    let _ = std::panic::catch_unwind(|| {
        let focus = platform::focus::EntryMenuFocus::default();
        let mut guard = LayoutGuard::new().unwrap();
        guard.prepare(true, Some(&focus)).unwrap();
        panic!("synthetic-unwind")
    });
    HKL.with(|h| assert_eq!(h.borrow().0, 10));
}

async fn open_url(app: &tauri::AppHandle) -> Result<commands::url_open::UrlOpenResult, String> {
    commands::url_open::open_entry_url(
        app.clone(),
        app.state::<config::ConfigStore>(),
        app.state::<vault::VaultSessions>(),
        app.state::<Mutex<vault::VaultSession>>(),
        Some("synthetic-A".into()),
        "synthetic-entry".into(),
    )
    .await
}
#[test]
fn actual_url_command_retains_plain_fallback_and_requires_explicit_override_for_process_launch() {
    runtime().block_on(async {
        for raw in [
            "https://synthetic.example/?q=1&x=2",
            "cmd://synthetic-client secret",
        ] {
            let app = fixture_app();
            app.state::<Mutex<vault::VaultSession>>()
                .lock()
                .unwrap()
                .url = raw.into();
            assert!(!open_url(&app).await.unwrap().handled);
            assert!(synthetic::COMMANDS.lock().unwrap().is_empty());
            assert!(app
                .0
                .actions
                .lock()
                .unwrap()
                .iter()
                .all(|a| a != "open-url"));
        }
        let app = fixture_app();
        app.state::<config::ConfigStore>()
            .value
            .lock()
            .unwrap()
            .general
            .show_cmd_uri_confirm_dialog = false;
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .override_url = Some("cmd://synthetic-client \"{URL}\" \"{PASSWORD}\"".into());
        assert!(open_url(&app).await.unwrap().handled);
        let commands = synthetic::COMMANDS.lock().unwrap();
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].0, "synthetic-client");
        assert_eq!(
            commands[0].1,
            vec!["https://synthetic.example", "synthetic-private-value"]
        );
        drop(commands);
        let app = fixture_app();
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .override_url = Some("https://synthetic.example/{TITLE}".into());
        assert!(open_url(&app).await.unwrap().handled);
        assert!(app.0.actions.lock().unwrap().contains(&"open-url".into()));
        assert!(synthetic::COMMANDS.lock().unwrap().is_empty());
    });
}
#[cfg(not(feature = "windows"))]
#[test]
fn actual_url_confirmation_discloses_only_safe_program_label_and_refuses_late_source_or_policy_changes(
) {
    runtime().block_on(async {
        for mutation in [
            "none",
            "revision",
            "hash",
            "lifetime",
            "tab-return",
            "closing",
            "policy",
            "prompt",
            "decline",
            "abort",
        ] {
            let app = fixture_app();
            app.state::<Mutex<vault::VaultSession>>()
                .lock()
                .unwrap()
                .override_url = Some("cmd://synthetic-client \"{PASSWORD}\" \"{URL}\"".into());
            let cloned = app.clone();
            let task = tokio::spawn(async move { open_url(&cloned).await });
            pending_dialog(&app).await;
            let message = app.0.dialogs.lock().unwrap()[0].text.clone();
            assert!(message.contains("synthetic-client"));
            assert!(!message.contains("synthetic-private-value"));
            assert!(!message.contains("https://synthetic.example"));
            match mutation {
                "revision" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .revision += 1
                }
                "hash" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .hash[0] ^= 1
                }
                "lifetime" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .history_lifetime = uuid::Uuid::new_v4()
                }
                "tab-return" => {
                    app.state::<vault::VaultSessions>().switch("synthetic-B");
                    app.state::<vault::VaultSessions>().switch("synthetic-A");
                }
                "closing" => app
                    .state::<vault::VaultSessions>()
                    .closing
                    .store(true, Ordering::Release),
                "policy" => {
                    app.state::<config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .integration
                        .url_override_enabled = false
                }
                "prompt" => {
                    app.state::<config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .general
                        .show_cmd_uri_confirm_dialog = false
                }
                "abort" => task.abort(),
                _ => {}
            }
            answer(
                &app,
                if mutation == "decline" {
                    dialog::MessageDialogResult::Yes
                } else {
                    dialog::MessageDialogResult::No
                },
            );
            let result = task.await;
            if mutation == "none" {
                assert!(result.unwrap().unwrap().handled);
                assert_eq!(synthetic::COMMANDS.lock().unwrap().len(), 1);
            } else {
                assert!(result.is_err() || result.unwrap().is_err(), "{mutation}");
                assert!(synthetic::COMMANDS.lock().unwrap().is_empty(), "{mutation}");
            }
        }
    });
}
fn export_path(label: &str) -> String {
    std::path::Path::new(&std::env::var("SECPIVOT_FIXTURE_DIR").unwrap())
        .join(label)
        .to_string_lossy()
        .into_owned()
}
async fn export_file(
    app: &tauri::AppHandle,
    kind: u8,
    path: String,
) -> Result<commands::exports::ExportResult, String> {
    match kind {
        0 => {
            commands::exports::export_csv(
                app.clone(),
                app.state::<config::ConfigStore>(),
                app.state::<vault::VaultSessions>(),
                app.state::<Mutex<vault::VaultSession>>(),
                Some("synthetic-A".into()),
                path,
            )
            .await
        }
        1 => {
            commands::exports::export_xml(
                app.clone(),
                app.state::<config::ConfigStore>(),
                app.state::<vault::VaultSessions>(),
                app.state::<Mutex<vault::VaultSession>>(),
                Some("synthetic-A".into()),
                path,
                None,
            )
            .await
        }
        _ => {
            commands::exports::export_emergency_sheet(
                app.clone(),
                app.state::<config::ConfigStore>(),
                app.state::<vault::VaultSessions>(),
                app.state::<Mutex<vault::VaultSession>>(),
                Some("synthetic-A".into()),
                path,
                true,
            )
            .await
        }
    }
}
#[test]
fn actual_exports_write_inside_worker_source_lock_and_optional_failures_preserve_completed_file() {
    runtime().block_on(async {
        for kind in 0..3 {
            for (open, show) in [(false, false), (true, false), (false, true), (true, true)] {
                let app = fixture_app();
                {
                    let config = app.state::<config::ConfigStore>();
                    let mut value = config.value.lock().unwrap();
                    value.database.export_post_open = open;
                    value.database.export_post_show = show;
                }
                let path = export_path(&format!("kind-{kind}-{open}-{show}.txt"));
                let result = export_file(&app, kind, path.clone()).await.unwrap();
                assert!(!result.post_action_failed);
                assert_eq!(app.0.writes.load(Ordering::Acquire), 1);
                assert_eq!(
                    std::fs::read_to_string(&path).unwrap(),
                    match kind {
                        0 => "synthetic-csv",
                        1 => "synthetic-xml",
                        _ => "synthetic-html-private",
                    }
                );
                assert_eq!(
                    app.0.actions.lock().unwrap().contains(&"open-path".into()),
                    open
                );
                assert_eq!(
                    app.0
                        .actions
                        .lock()
                        .unwrap()
                        .contains(&"reveal-path".into()),
                    show
                );
            }
        }
        let app = fixture_app();
        app.state::<config::ConfigStore>()
            .value
            .lock()
            .unwrap()
            .database
            .export_post_open = true;
        app.0.fail_open.store(true, Ordering::Release);
        let path = export_path("post-failure.txt");
        assert!(
            export_file(&app, 0, path.clone())
                .await
                .unwrap()
                .post_action_failed
        );
        assert!(std::path::Path::new(&path).is_file());
        let app = fixture_app();
        app.0.fail_write.store(true, Ordering::Release);
        assert!(export_file(&app, 0, export_path("failed-write.txt"))
            .await
            .is_err());
        assert!(app.0.actions.lock().unwrap().is_empty());
    });
}
#[test]
fn actual_export_cancellation_during_preparation_refuses_write_and_late_preferences_use_captured_and_latest(
) {
    runtime().block_on(async {
        let app = fixture_app();
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .change_during_preparation = true;
        assert!(export_file(&app, 0, export_path("changed-source.txt"))
            .await
            .is_err());
        assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
        for initially in [false, true] {
            let app = fixture_app();
            {
                let config = app.state::<config::ConfigStore>();
                let mut value = config.value.lock().unwrap();
                value.database.export_post_open = initially;
                value.database.export_post_show = true;
            }
            let cloned = app.clone();
            *app.0.write_hook.lock().unwrap() = Some(Box::new(move || {
                cloned
                    .state::<config::ConfigStore>()
                    .value
                    .lock()
                    .unwrap()
                    .database
                    .export_post_open = !initially;
            }));
            export_file(&app, 0, export_path(&format!("latest-{initially}.txt")))
                .await
                .unwrap();
            assert!(!app.0.actions.lock().unwrap().contains(&"open-path".into()));
            assert!(app
                .0
                .actions
                .lock()
                .unwrap()
                .contains(&"reveal-path".into()));
        }
        let app = fixture_app();
        {
            let config = app.state::<config::ConfigStore>();
            let mut value = config.value.lock().unwrap();
            value.database.export_post_open = true;
            value.database.export_post_show = true;
        }
        let cloned = app.clone();
        *app.0.opener_hook.lock().unwrap() = Some(Box::new(move || {
            cloned
                .state::<config::ConfigStore>()
                .value
                .lock()
                .unwrap()
                .database
                .export_post_show = false;
        }));
        export_file(&app, 0, export_path("between-open-and-reveal.txt"))
            .await
            .unwrap();
        assert!(app.0.actions.lock().unwrap().contains(&"open-path".into()));
        assert!(!app
            .0
            .actions
            .lock()
            .unwrap()
            .contains(&"reveal-path".into()));
    });
}
#[test]
fn actual_export_queued_or_running_caller_abort_never_writes_prepared_plaintext() {
    runtime().block_on(async {
        for running in [false, true] {
            let app = fixture_app();
            let (send, receive) = std::sync::mpsc::channel();
            let entered = Arc::new(AtomicBool::new(false));
            let worker = if running {
                let entered = entered.clone();
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .preparation_hook = Some(Box::new(move || {
                    entered.store(true, Ordering::Release);
                    receive.recv().unwrap();
                }));
                None
            } else {
                let entered = entered.clone();
                Some(tokio::task::spawn_blocking(move || {
                    entered.store(true, Ordering::Release);
                    receive.recv().unwrap();
                }))
            };
            if !running {
                while !entered.load(Ordering::Acquire) {
                    tokio::task::yield_now().await;
                }
            }
            let cloned = app.clone();
            let task = tokio::spawn(async move {
                export_file(
                    &cloned,
                    0,
                    export_path(if running {
                        "abort-running.txt"
                    } else {
                        "abort-queued.txt"
                    }),
                )
                .await
            });
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while if running {
                !entered.load(Ordering::Acquire)
            } else {
                app.state::<vault::VaultSessions>()
                    .signals
                    .lock()
                    .unwrap()
                    .is_empty()
            } {
                assert!(std::time::Instant::now() < deadline);
                tokio::task::yield_now().await;
            }
            task.abort();
            let _ = task.await;
            send.send(()).unwrap();
            if let Some(worker) = worker {
                worker.await.unwrap();
            }
            tokio::task::spawn_blocking(|| {}).await.unwrap();
            assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
        }
    });
}

async fn scoped_export_file(
    app: &tauri::AppHandle,
    path: String,
    scope: vault::XmlExportScope,
) -> Result<commands::exports::ExportResult, String> {
    commands::exports::export_xml(
        app.clone(),
        app.state::<config::ConfigStore>(),
        app.state::<vault::VaultSessions>(),
        app.state::<Mutex<vault::VaultSession>>(),
        Some("synthetic-A".into()),
        path,
        Some(scope),
    )
    .await
}

#[test]
fn actual_scoped_exports_forward_selection_and_saved_parent_flag_without_changing_legacy_export() {
    runtime().block_on(async {
        for parents in [false, true] {
            for kind in 0..3 {
                let app = fixture_app();
                app.state::<config::ConfigStore>()
                    .value
                    .lock()
                    .unwrap()
                    .database
                    .export_parent_groups = parents;
                let (scope, expected) = match kind {
                    0 => (vault::XmlExportScope::All {}, "all"),
                    1 => (
                        vault::XmlExportScope::Group {
                            uuid: "synthetic-group".into(),
                        },
                        "group:synthetic-group",
                    ),
                    _ => (
                        vault::XmlExportScope::Entries {
                            uuids: vec!["synthetic-entry-B".into(), "synthetic-entry-A".into()],
                        },
                        "entries:synthetic-entry-B,synthetic-entry-A",
                    ),
                };
                let path = export_path(&format!("scoped-{kind}-{parents}.xml"));
                assert!(
                    !scoped_export_file(&app, path.clone(), scope)
                        .await
                        .unwrap()
                        .post_action_failed
                );
                assert_eq!(
                    std::fs::read_to_string(path).unwrap(),
                    "synthetic-xml-scoped"
                );
                assert_eq!(app.0.writes.load(Ordering::Acquire), 1);
                assert_eq!(
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .scoped_preparations,
                    [(expected.to_owned(), parents)]
                );
                export_file(
                    &app,
                    1,
                    export_path(&format!("legacy-{kind}-{parents}.xml")),
                )
                .await
                .unwrap();
                assert_eq!(
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .scoped_preparations
                        .len(),
                    1
                );
            }
        }
    });
}

#[test]
fn actual_scoped_export_parent_flag_changes_before_worker_or_during_preparation_refuse_write() {
    runtime().block_on(async {
        for initially in [false, true] {
            for queued in [false, true] {
                let app = fixture_app();
                app.state::<config::ConfigStore>()
                    .value
                    .lock()
                    .unwrap()
                    .database
                    .export_parent_groups = initially;
                let (send, receive) = std::sync::mpsc::channel();
                let entered = Arc::new(AtomicBool::new(false));
                let worker = if queued {
                    let entered = entered.clone();
                    Some(tokio::task::spawn_blocking(move || {
                        entered.store(true, Ordering::Release);
                        receive.recv().unwrap();
                    }))
                } else {
                    let cloned = app.clone();
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .preparation_hook = Some(Box::new(move || {
                        cloned
                            .state::<config::ConfigStore>()
                            .value
                            .lock()
                            .unwrap()
                            .database
                            .export_parent_groups = !initially;
                    }));
                    None
                };
                if queued {
                    while !entered.load(Ordering::Acquire) {
                        tokio::task::yield_now().await;
                    }
                }
                let path = export_path(&format!("scoped-policy-{initially}-{queued}.xml"));
                let task_path = path.clone();
                let cloned = app.clone();
                let task = tokio::spawn(async move {
                    scoped_export_file(
                        &cloned,
                        task_path,
                        vault::XmlExportScope::Group {
                            uuid: "synthetic-group".into(),
                        },
                    )
                    .await
                });
                if queued {
                    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
                    // The active-watch signal is installed before policy capture.
                    // Source capture occurs after it, so observe that actual seam.
                    while app
                        .state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .source_reads
                        .load(Ordering::Acquire)
                        == 0
                    {
                        assert!(std::time::Instant::now() < deadline);
                        tokio::task::yield_now().await;
                    }
                    app.state::<config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .database
                        .export_parent_groups = !initially;
                    send.send(()).unwrap();
                    worker.unwrap().await.unwrap();
                }
                let error = task.await.unwrap().unwrap_err();
                assert_eq!(error, "EXPORT_CANCELLED");
                assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
                assert!(!std::path::Path::new(&path).exists());
                assert!(app.0.actions.lock().unwrap().is_empty());
                assert_eq!(
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .scoped_preparations
                        .len(),
                    usize::from(!queued)
                );
            }
        }
    });
}

#[test]
fn actual_scoped_export_source_change_during_preparation_and_write_failure_do_not_launch_actions() {
    runtime().block_on(async {
        for source_changed in [false, true] {
            let app = fixture_app();
            app.state::<Mutex<vault::VaultSession>>()
                .lock()
                .unwrap()
                .change_during_preparation = source_changed;
            app.0.fail_write.store(!source_changed, Ordering::Release);
            {
                let config = app.state::<config::ConfigStore>();
                let mut value = config.value.lock().unwrap();
                value.database.export_post_open = true;
                value.database.export_post_show = true;
            }
            assert!(scoped_export_file(
                &app,
                export_path(&format!("scoped-source-{source_changed}.xml")),
                vault::XmlExportScope::Entries {
                    uuids: vec!["synthetic-entry".into()]
                }
            )
            .await
            .is_err());
            assert_eq!(
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .scoped_preparations
                    .len(),
                1
            );
            assert!(app.0.actions.lock().unwrap().is_empty());
            if source_changed {
                assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
            }
        }
    });
}

#[test]
fn actual_scoped_export_wire_rejects_invalid_discriminators_and_unknown_fields() {
    for value in [
        serde_json::json!({}),
        serde_json::json!({"kind":"unknown"}),
        serde_json::json!({"kind":"all","extra":true}),
        serde_json::json!({"kind":"group","uuid":"synthetic-group","uuids":[]}),
        serde_json::json!({"kind":"entries","uuids":"synthetic-entry"}),
    ] {
        assert!(serde_json::from_value::<vault::XmlExportScope>(value).is_err());
    }
}

// The complete encrypted command executes with observed owned payload types.
static EXPORT_PASSWORD_DROPS: AtomicUsize = AtomicUsize::new(0);
static EXPORT_KEYFILE_READS: AtomicUsize = AtomicUsize::new(0);
static EXPORT_KEYFILE_DROPS: AtomicUsize = AtomicUsize::new(0);
static EXPORT_KEYFILE_FAIL: AtomicBool = AtomicBool::new(false);
static EXPORT_DESTINATION_FAIL: AtomicBool = AtomicBool::new(false);
static EXPORT_RESERVED: Mutex<Vec<std::path::PathBuf>> = Mutex::new(Vec::new());
static EXPORT_READ_HOOK: Mutex<Option<Box<dyn FnOnce() + Send>>> = Mutex::new(None);
struct ObservedPassword(String);
impl ObservedPassword {
    fn as_str(&self) -> &str {
        &self.0
    }
}
impl zeroize::Zeroize for ObservedPassword {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}
impl Drop for ObservedPassword {
    fn drop(&mut self) {
        assert!(
            self.0.is_empty(),
            "owned command password must be wiped before its payload drops"
        );
        EXPORT_PASSWORD_DROPS.fetch_add(1, Ordering::Release);
    }
}
impl<'de> serde::Deserialize<'de> for commands::credentials::VaultPassword<ObservedPassword> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        <String as serde::Deserialize>::deserialize(d)
            .map(|value| Self::new(ObservedPassword(value)))
    }
}
struct ObservedExportBytes(Vec<u8>);
impl std::ops::Deref for ObservedExportBytes {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl zeroize::Zeroize for ObservedExportBytes {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}
impl Drop for ObservedExportBytes {
    fn drop(&mut self) {
        assert!(
            self.0.is_empty(),
            "acquired output keyfile must be wiped before owned payload drop"
        );
        EXPORT_KEYFILE_DROPS.fetch_add(1, Ordering::Release);
    }
}
impl vault::VaultSession {
    pub fn export_scoped_kdbx_content(
        &mut self,
        scope: &vault::XmlExportScope,
        parents: bool,
        output: Option<(&str, Option<&[u8]>)>,
    ) -> Result<Vec<u8>, String> {
        let kind = match scope {
            vault::XmlExportScope::All {} => "all".into(),
            vault::XmlExportScope::Group { uuid } => format!("group:{uuid}"),
            vault::XmlExportScope::Entries { uuids } => format!("entries:{}", uuids.join(",")),
        };
        self.scoped_preparations.push((kind, parents));
        if let Some((password, keyfile)) = output {
            assert!(
                !password.is_empty() || keyfile.is_some(),
                "synthetic separate key must have a component"
            );
            if let Some(bytes) = keyfile {
                assert!(bytes == [83; 32]);
            }
        }
        if let Some(hook) = self.preparation_hook.take() {
            hook();
        }
        if self.change_during_preparation {
            self.revision += 1;
        }
        Ok(b"synthetic-encrypted-output".to_vec())
    }
}
impl vault::VaultSessions {
    pub fn with_export_session<T>(
        &self,
        active: &mut vault::VaultSession,
        id: &str,
        operation: impl FnOnce(&mut vault::VaultSession, &[std::path::PathBuf]) -> Result<T, String>,
    ) -> Result<T, String> {
        let reserved = EXPORT_RESERVED.lock().unwrap().clone();
        let mut parked = self.parked.lock().unwrap();
        let target = if self.active_id().as_deref() == Some(id) {
            active
        } else {
            parked.get_mut(id).ok_or("EXPORT_CANCELLED")?
        };
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            operation(target, &reserved)
        }))
        .unwrap_or_else(|_| Err("EXPORT_KDBX_FAILED".into()))
    }
}
fn encrypted_fixture() -> tauri::AppHandle {
    let app = fixture_app();
    EXPORT_PASSWORD_DROPS.store(0, Ordering::Release);
    EXPORT_KEYFILE_READS.store(0, Ordering::Release);
    EXPORT_KEYFILE_DROPS.store(0, Ordering::Release);
    EXPORT_KEYFILE_FAIL.store(false, Ordering::Release);
    EXPORT_DESTINATION_FAIL.store(false, Ordering::Release);
    EXPORT_RESERVED.lock().unwrap().clear();
    *EXPORT_READ_HOOK.lock().unwrap() = None;
    app
}
fn encrypted_key(with_file: bool) -> commands::encrypted_export::ExportKey {
    commands::encrypted_export::observed_key(
        with_file.then(|| export_path("synthetic-output.keyx")),
    )
}
async fn encrypted_file(
    app: &tauri::AppHandle,
    path: String,
    scope: vault::XmlExportScope,
    key: Option<commands::encrypted_export::ExportKey>,
) -> Result<commands::exports::ExportResult, String> {
    commands::encrypted_export::export_kdbx(
        app.clone(),
        app.state(),
        app.state(),
        app.state(),
        Some("synthetic-A".into()),
        path,
        scope,
        key,
    )
    .await
}
fn key_policy(app: &tauri::AppHandle, own: bool) {
    app.state::<config::ConfigStore>()
        .value
        .lock()
        .unwrap()
        .database
        .export_master_key_spec = own;
}
async fn source_captured(app: &tauri::AppHandle) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while app
        .state::<Mutex<vault::VaultSession>>()
        .lock()
        .unwrap()
        .source_reads
        .load(Ordering::Acquire)
        == 0
    {
        assert!(std::time::Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
}
#[test]
fn actual_encrypted_export_all_group_entries_parent_flags_and_output_keys_run_complete_command() {
    runtime().block_on(async {
        for own in [false, true] {
            for parents in [false, true] {
                for scope in [
                    vault::XmlExportScope::All {},
                    vault::XmlExportScope::Group {
                        uuid: "synthetic-group".into(),
                    },
                    vault::XmlExportScope::Entries {
                        uuids: vec!["synthetic-B".into(), "synthetic-A".into()],
                    },
                ] {
                    let app = encrypted_fixture();
                    key_policy(&app, own);
                    app.state::<config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .database
                        .export_parent_groups = parents;
                    let path = export_path("encrypted-valid.kdbx");
                    let output =
                        encrypted_file(&app, path.clone(), scope, own.then(|| encrypted_key(true)))
                            .await
                            .unwrap();
                    assert!(!output.post_action_failed);
                    assert!(std::fs::read(&path).unwrap() == b"synthetic-encrypted-output");
                    assert_eq!(app.0.writes.load(Ordering::Acquire), 1);
                    assert_eq!(
                        app.state::<Mutex<vault::VaultSession>>()
                            .lock()
                            .unwrap()
                            .scoped_preparations
                            .len(),
                        1
                    );
                    assert_eq!(
                        EXPORT_PASSWORD_DROPS.load(Ordering::Acquire),
                        usize::from(own)
                    );
                    assert_eq!(
                        EXPORT_KEYFILE_READS.load(Ordering::Acquire),
                        usize::from(own)
                    );
                    assert_eq!(
                        EXPORT_KEYFILE_DROPS.load(Ordering::Acquire),
                        usize::from(own)
                    );
                }
            }
        }
    });
}
#[test]
fn actual_encrypted_export_policy_destination_and_selected_keyfile_refuse_before_keyfile_read() {
    runtime().block_on(async {
        for mode in ["policy", "destination", "open", "keyfile"] {
            let app = encrypted_fixture();
            key_policy(&app, mode != "policy");
            let path = export_path("reserved-encrypted.kdbx");
            if mode == "destination" {
                EXPORT_DESTINATION_FAIL.store(true, Ordering::Release);
            }
            if mode == "open" {
                EXPORT_RESERVED.lock().unwrap().push(path.clone().into());
            }
            let key = commands::encrypted_export::observed_key(Some(if mode == "keyfile" {
                path.clone()
            } else {
                export_path("synthetic-output.keyx")
            }));
            let result = encrypted_file(&app, path, vault::XmlExportScope::All {}, Some(key)).await;
            assert!(result.is_err());
            assert_eq!(EXPORT_KEYFILE_READS.load(Ordering::Acquire), 0);
            assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 0);
            assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
            assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
            assert!(app.0.actions.lock().unwrap().is_empty());
        }
    });
}
#[test]
fn actual_encrypted_export_unpolled_future_and_wire_unknown_field_drop_owned_password() {
    let app = encrypted_fixture();
    key_policy(&app, true);
    let future = commands::encrypted_export::export_kdbx(
        app.clone(),
        app.state(),
        app.state(),
        app.state(),
        Some("synthetic-A".into()),
        export_path("unpolled.kdbx"),
        vault::XmlExportScope::All {},
        Some(encrypted_key(true)),
    );
    drop(future);
    assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
    assert_eq!(EXPORT_KEYFILE_READS.load(Ordering::Acquire), 0);
    let result = serde_json::from_str::<commands::encrypted_export::ExportKey>(
        "{\"password\":\"synthetic-only\",\"keyfile\":null,\"unexpected\":true}",
    );
    assert!(result.is_err());
    assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 2);
}
#[test]
fn actual_encrypted_export_keyfile_refusal_preparation_panic_and_failed_write_clear_owned_credentials(
) {
    runtime().block_on(async {
        for mode in ["keyfile", "panic", "write"] {
            let app = encrypted_fixture();
            key_policy(&app, true);
            if mode == "keyfile" {
                EXPORT_KEYFILE_FAIL.store(true, Ordering::Release);
            }
            if mode == "panic" {
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .preparation_hook = Some(Box::new(|| panic!("synthetic-preparation-panic")));
            }
            if mode == "write" {
                app.0.fail_write.store(true, Ordering::Release);
            }
            let path = export_path("failed-encrypted-existing.kdbx");
            std::fs::write(&path, b"synthetic-before-write").unwrap();
            assert!(encrypted_file(
                &app,
                path.clone(),
                vault::XmlExportScope::All {},
                Some(encrypted_key(true))
            )
            .await
            .is_err());
            assert!(std::fs::read(&path).unwrap() == b"synthetic-before-write");
            assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
            assert_eq!(
                EXPORT_KEYFILE_DROPS.load(Ordering::Acquire),
                usize::from(mode != "keyfile")
            );
            assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
            assert!(app.0.actions.lock().unwrap().is_empty());
        }
    });
}
#[test]
fn actual_encrypted_export_policy_or_source_changes_at_keyfile_and_preparation_boundaries_refuse_write(
) {
    runtime().block_on(async {
        for mode in ["read-policy", "prepare-policy", "prepare-source"] {
            let app = encrypted_fixture();
            key_policy(&app, true);
            let cloned = app.clone();
            if mode == "read-policy" {
                *EXPORT_READ_HOOK.lock().unwrap() =
                    Some(Box::new(move || key_policy(&cloned, false)));
            } else if mode == "prepare-policy" {
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .preparation_hook = Some(Box::new(move || key_policy(&cloned, false)));
            } else {
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .change_during_preparation = true;
            }
            assert!(encrypted_file(
                &app,
                export_path("boundary-refusal.kdbx"),
                vault::XmlExportScope::All {},
                Some(encrypted_key(true))
            )
            .await
            .is_err());
            assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
            assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 1);
            assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
        }
    });
}
#[test]
fn actual_encrypted_export_queued_policy_source_aba_and_caller_abort_refuse_before_keyfile_acquisition(
) {
    runtime().block_on(async {
        for mode in [
            "policy", "parent", "lifetime", "revision", "hash", "aba", "abort",
        ] {
            let app = encrypted_fixture();
            key_policy(&app, true);
            let entered = Arc::new(AtomicBool::new(false));
            let (sync_send, sync_receive) = std::sync::mpsc::channel();
            let enter = entered.clone();
            let blocker = tokio::task::spawn_blocking(move || {
                enter.store(true, Ordering::Release);
                sync_receive.recv().unwrap();
            });
            while !entered.load(Ordering::Acquire) {
                tokio::task::yield_now().await;
            }
            let cloned = app.clone();
            let pending = tokio::spawn(async move {
                encrypted_file(
                    &cloned,
                    export_path("queued-encrypted.kdbx"),
                    vault::XmlExportScope::All {},
                    Some(encrypted_key(true)),
                )
                .await
            });
            source_captured(&app).await;
            match mode {
                "policy" => key_policy(&app, false),
                "parent" => {
                    app.state::<config::ConfigStore>()
                        .value
                        .lock()
                        .unwrap()
                        .database
                        .export_parent_groups = true
                }
                "lifetime" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .history_lifetime = uuid::Uuid::new_v4()
                }
                "revision" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .revision += 1
                }
                "hash" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .hash = [29; 32]
                }
                "aba" => {
                    app.state::<vault::VaultSessions>().switch("synthetic-B");
                    app.state::<vault::VaultSessions>().switch("synthetic-A");
                }
                "abort" => {
                    pending.abort();
                }
                _ => unreachable!(),
            }
            if mode == "abort" {
                assert!(pending.await.unwrap_err().is_cancelled());
                sync_send.send(()).unwrap();
                blocker.await.unwrap();
            } else {
                sync_send.send(()).unwrap();
                blocker.await.unwrap();
                assert!(pending.await.unwrap().is_err());
            }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while EXPORT_PASSWORD_DROPS.load(Ordering::Acquire) == 0 {
                assert!(std::time::Instant::now() < deadline);
                tokio::task::yield_now().await;
            }
            assert_eq!(EXPORT_KEYFILE_READS.load(Ordering::Acquire), 0);
            assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 0);
            assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
        }
    });
}
#[test]
fn actual_encrypted_export_abort_after_worker_starts_clears_acquired_keyfile_and_refuses_publication(
) {
    runtime().block_on(async {
        let app = encrypted_fixture();
        key_policy(&app, true);
        let entered = Arc::new(AtomicBool::new(false));
        let (send, receive) = std::sync::mpsc::channel();
        let enter = entered.clone();
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .preparation_hook = Some(Box::new(move || {
            enter.store(true, Ordering::Release);
            receive.recv().unwrap();
        }));
        let cloned = app.clone();
        let pending = tokio::spawn(async move {
            encrypted_file(
                &cloned,
                export_path("aborted-started.kdbx"),
                vault::XmlExportScope::All {},
                Some(encrypted_key(true)),
            )
            .await
        });
        while !entered.load(Ordering::Acquire) {
            tokio::task::yield_now().await;
        }
        pending.abort();
        assert!(pending.await.unwrap_err().is_cancelled());
        send.send(()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while EXPORT_PASSWORD_DROPS.load(Ordering::Acquire) == 0 {
            assert!(std::time::Instant::now() < deadline);
            tokio::task::yield_now().await;
        }
        assert_eq!(EXPORT_KEYFILE_READS.load(Ordering::Acquire), 1);
        assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 1);
        assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
    });
}
#[test]
fn actual_encrypted_export_credentials_drop_before_post_actions_and_action_failures_preserve_success(
) {
    runtime().block_on(async {
        for fail in [false, true] {
            let app = encrypted_fixture();
            key_policy(&app, true);
            {
                let config = app.state::<config::ConfigStore>();
                let mut value = config.value.lock().unwrap();
                value.database.export_post_open = true;
                value.database.export_post_show = true;
            }
            app.0.fail_open.store(fail, Ordering::Release);
            *app.0.opener_hook.lock().unwrap() = Some(Box::new(|| {
                assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
                assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 1);
            }));
            let result = encrypted_file(
                &app,
                export_path("post-encrypted.kdbx"),
                vault::XmlExportScope::All {},
                Some(encrypted_key(true)),
            )
            .await
            .unwrap();
            assert_eq!(result.post_action_failed, fail);
            assert_eq!(app.0.writes.load(Ordering::Acquire), 1);
            assert_eq!(
                *app.0.actions.lock().unwrap(),
                vec!["open-path", "reveal-path"]
            );
        }
    });
}
#[test]
fn actual_encrypted_export_password_only_uses_no_keyfile_read_and_policy_requires_matching_key_presence(
) {
    runtime().block_on(async {
        let app = encrypted_fixture();
        key_policy(&app, true);
        let result = encrypted_file(
            &app,
            export_path("password-only-encrypted.kdbx"),
            vault::XmlExportScope::All {},
            Some(encrypted_key(false)),
        )
        .await
        .unwrap();
        assert!(!result.post_action_failed);
        assert_eq!(EXPORT_KEYFILE_READS.load(Ordering::Acquire), 0);
        assert_eq!(EXPORT_KEYFILE_DROPS.load(Ordering::Acquire), 0);
        assert_eq!(EXPORT_PASSWORD_DROPS.load(Ordering::Acquire), 1);
        let app = encrypted_fixture();
        key_policy(&app, true);
        assert!(encrypted_file(
            &app,
            export_path("missing-key.kdbx"),
            vault::XmlExportScope::All {},
            None
        )
        .await
        .is_err());
        assert_eq!(app.0.writes.load(Ordering::Acquire), 0);
    });
}
