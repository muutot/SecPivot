//! Request-local, content-free import observations. Status is never admission.
use serde::{Deserialize, Serialize};
use tauri::{
    ipc::{Channel, CommandArg, CommandItem, InvokeError, JavaScriptChannelId},
    Runtime,
};

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum NativeImportPhase {
    Reading,
    Parsing,
    Applying,
}

#[derive(Clone, Default)]
pub(crate) struct ImportProgress(Option<Channel<NativeImportPhase>>);

impl<'de, R: Runtime> CommandArg<'de, R> for ImportProgress {
    fn from_command(command: CommandItem<'de, R>) -> Result<Self, InvokeError> {
        let webview = command.message.webview();
        let channel_id = Option::<JavaScriptChannelId>::deserialize(command)
            .map_err(|_| InvokeError::from("IMPORT_PROGRESS_INVALID"))?;
        Ok(Self(channel_id.map(|id| id.channel_on(webview))))
    }
}

impl ImportProgress {
    pub(crate) fn report(&self, phase: NativeImportPhase) {
        if let Some(channel) = &self.0 {
            // A detached/closed renderer must not change the import transaction.
            let _ = channel.send(phase);
        }
    }
}
