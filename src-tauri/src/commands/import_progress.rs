//! Request-local, content-free import observations. Status is never admission.
use serde::Serialize;
use tauri::ipc::Channel;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum NativeImportPhase {
    Reading,
    Parsing,
    Applying,
}

#[derive(Clone, Default)]
pub(crate) struct ImportProgress(Option<Channel<NativeImportPhase>>);

impl ImportProgress {
    pub(crate) fn new(channel: Option<Channel<NativeImportPhase>>) -> Self {
        Self(channel)
    }

    pub(crate) fn report(&self, phase: NativeImportPhase) {
        if let Some(channel) = &self.0 {
            // A detached/closed renderer must not change the import transaction.
            let _ = channel.send(phase);
        }
    }
}
