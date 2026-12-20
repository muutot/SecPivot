//! Remote storage transports shared by the S3 and WebDAV backends: a transport
//! trait plus the real S3 and WebDAV implementations and an in-memory fake used
//! by offline tests. The payloads are ordinary KDBX files; only the transport
//! differs. The frontend sends only a canonical profile path; S3 keys / WebDAV
//! credentials are resolved from backend config when building a transport.
//! Open sessions retain that transport for subsequent saves until close/reopen.
//! Credentials live in `conf/config.json` per the approved security
//! model — they are secondary credentials, distinct from vault master passwords.

pub(crate) mod backup;
pub(crate) mod local;
pub(crate) mod memory;
pub(crate) mod s3;
#[cfg(test)]
mod tests;
pub(crate) mod webdav;

pub use self::local::local_storage_dir;
pub use self::memory::MemoryStorage;

use self::s3::S3Storage;
use self::webdav::WebDavStorage;
use crate::config::{ProxySettings, RemoteSettings};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Prefix used for the display path of remote vaults (`s3://<key>`).
pub const REMOTE_URI_PREFIX: &str = "s3://";

/// Error prefix for a lost save race: the remote object changed between our
/// read and the preconditioned write (HTTP 412 / hash mismatch), so the
/// upload was rejected instead of silently clobbering the other writer.
/// The frontend matches this marker to offer 覆盖远程/下载远程/保留本地.
pub const REMOTE_CONFLICT_MARKER: &str = "REMOTE_CHANGED\n";

/// Error prefix for "the upload target already holds a file": raised before
/// any transport write so the renderer can ask for explicit confirmation
/// instead of replacing another device's vault by accident.
pub const REMOTE_EXISTS_MARKER: &str = "REMOTE_EXISTS\n";

/// TCP connect timeout for remote storage requests (shared).
const REMOTE_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// Overall bound for the object listing call (small payloads).
const REMOTE_LIST_TIMEOUT: Duration = Duration::from_secs(30);
/// Overall bound for download/upload calls (vault files; generous for slow links).
const REMOTE_IO_TIMEOUT: Duration = Duration::from_secs(120);
/// Largest remote object that is read into memory. A vault file is a few
/// megabytes; anything beyond this is a broken or hostile endpoint, and the
/// request timeout alone does not bound the memory a response can claim.
pub(crate) const MAX_REMOTE_OBJECT_BYTES: u64 = 1024 * 1024 * 1024;

/// Read a blocking response into memory, refusing to buffer more than
/// `limit` bytes. The declared `Content-Length` is checked first, and the
/// copy itself is capped, so a chunked response cannot allocate without
/// bound either.
pub(crate) fn read_response_capped(
    mut response: reqwest::blocking::Response,
    limit: u64,
    what: &str,
) -> Result<Vec<u8>, String> {
    use std::io::Read;

    if let Some(length) = response.content_length() {
        if length > limit {
            return Err(format!(
                "{what} 超过 {} MiB 上限（声明 {} 字节）",
                limit / 1024 / 1024,
                length
            ));
        }
    }
    let mut buffer = Vec::new();
    // `take` bounds the copy itself, so a chunked response cannot allocate
    // without bound either.
    let mut limited = response.by_ref().take(limit.saturating_add(1));
    limited
        .read_to_end(&mut buffer)
        .map_err(|e| format!("{what}读取失败: {e}"))?;
    if buffer.len() as u64 > limit {
        return Err(format!("{what} 超过 {} MiB 上限", limit / 1024 / 1024));
    }
    Ok(buffer)
}

/// Shared reqwest blocking clients used by the S3 and WebDAV transports, one
/// per resolved proxy plan (settings can change while a session is open).
/// Each client owns a tokio runtime that must never be dropped from an async
/// context (dropping it on a runtime worker panics — e.g. when a vault
/// session closes); clients are leaked once so per-storage clones never tear
/// the runtime down and cached entries stay valid for the process lifetime.
///
/// `reqwest::blocking::Client::build` also *blocks* (`wait::enter`), so it
/// must run off any async worker or it panics on first use — hence a dedicated
/// init thread per construction. A failed construction (thread spawn/join
/// failure, resource exhaustion) is cached under its plan and reported as an
/// error instead of aborting the process: remote sync stays unavailable for
/// that plan but the vault session survives. The failure is sticky by design —
/// retrying a half-initialized runtime is not safe.
pub(crate) fn shared_blocking_client(
    proxy: &ProxySettings,
) -> Result<&'static reqwest::blocking::Client, String> {
    type Cached = Result<&'static reqwest::blocking::Client, String>;
    static CLIENTS: OnceLock<Mutex<HashMap<String, Cached>>> = OnceLock::new();
    let plan = crate::net::proxy_plan(proxy);
    let key = plan.cache_key();
    let clients = CLIENTS.get_or_init(Default::default);
    let mut guard = clients.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(existing) = guard.get(&key) {
        return existing.clone();
    }
    let result = build_blocking_client(&plan).map(|client| &*Box::leak(Box::new(client)));
    guard.insert(key, result.clone());
    result
}

fn build_blocking_client(
    plan: &crate::net::ProxyPlan,
) -> Result<reqwest::blocking::Client, String> {
    let plan = plan.clone();
    let handle = std::thread::Builder::new()
        .name("remote-client-init".into())
        .spawn(move || {
            let builder = crate::net::blocking_client_builder(reqwest::blocking::Client::builder());
            // Offline HTTP fixtures must talk directly to their local peer. A
            // system/manual proxy can relay even 127.0.0.1 requests and inject
            // 502s unrelated to the transport under test. Production builds
            // apply the configured proxy plan.
            #[cfg(test)]
            let builder = {
                let _ = &plan;
                builder.no_proxy()
            };
            #[cfg(not(test))]
            let builder = crate::net::apply_proxy_to_blocking_builder(builder, &plan)?;
            builder
                .connect_timeout(REMOTE_CONNECT_TIMEOUT)
                .build()
                .map_err(|e| e.to_string())
        })
        .map_err(|e| format!("无法初始化远程存储客户端: 创建初始化线程失败: {e}"))?;
    match handle.join() {
        Ok(Ok(client)) => Ok(client),
        Ok(Err(e)) => Err(format!("无法初始化远程存储客户端: {e}")),
        Err(_) => Err("无法初始化远程存储客户端: 初始化线程异常退出".to_owned()),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteObject {
    pub key: String,
    pub size: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
}

/// Transport abstraction so the vault session can be tested without network.
pub trait RemoteStorage: Send + Sync {
    fn list(&self, prefix: &str) -> Result<Vec<RemoteObject>, String>;
    fn get(&self, key: &str) -> Result<Vec<u8>, String>;
    fn put(&self, key: &str, data: &[u8]) -> Result<(), String>;

    /// Whether `key` already holds an object. Used before an upload that would
    /// otherwise replace another device's vault, so this must distinguish
    /// "absent" from "cannot tell": an unanswered request is an error.
    /// Default: probe through `get`, which transports override with a cheaper
    /// metadata request where the protocol offers one.
    fn exists(&self, key: &str) -> Result<bool, String> {
        match self.get(key) {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Download plus the transport's content identity (HTTP `ETag` when the
    /// server exposes one). The identity feeds [`RemoteStorage::put_if_match`]
    /// so a concurrent writer's change is rejected instead of clobbered.
    /// Default: plain get with no identity.
    fn get_with_etag(&self, key: &str) -> Result<(Vec<u8>, Option<String>), String> {
        Ok((self.get(key)?, None))
    }

    /// Upload preconditioned on the identity observed by a matching
    /// `get_with_etag`. `None` (or an unsupported transport) degrades to a
    /// plain put. A lost race returns an error starting with
    /// [`REMOTE_CONFLICT_MARKER`].
    fn put_if_match(&self, key: &str, data: &[u8], etag: Option<&str>) -> Result<(), String> {
        let _ = etag;
        self.put(key, data)
    }
}
pub fn make_storage(
    cfg: &RemoteSettings,
    proxy: &ProxySettings,
) -> Result<Arc<dyn RemoteStorage>, String> {
    match cfg.kind.as_str() {
        "webdav" => Ok(Arc::new(WebDavStorage::new_with_proxy(cfg, proxy)?)),
        "s3" => Ok(Arc::new(S3Storage::new_with_proxy(cfg, proxy)?)),
        other => Err(format!("未知的远程存储类型: {other}（仅支持 s3 / webdav）")),
    }
}

/// Command body for `s3_list_objects` (name kept for frontend compatibility):
/// lists all objects under the configured prefix, `.kdbx` files first, then
/// key descending. The transport's sync methods block on their own runtime,
/// which panics when called from an async runtime worker thread (the command
/// future then aborts and the invoke never resolves). Hop to the blocking pool
/// first, exactly like the open/create commands do.
pub async fn list_objects_async(
    cfg: RemoteSettings,
    proxy: ProxySettings,
) -> Result<Vec<RemoteObject>, String> {
    let storage = make_storage(&cfg, &proxy)?;
    let prefix = cfg.prefix.clone();
    let mut objects = tokio::task::spawn_blocking(move || storage.list(&prefix))
        .await
        .map_err(|e| format!("远程列表任务异常: {e}"))??;
    objects.sort_by(|a, b| {
        let a_db = a.key.ends_with(".kdbx");
        let b_db = b.key.ends_with(".kdbx");
        b_db.cmp(&a_db).then_with(|| b.key.cmp(&a.key))
    });
    Ok(objects)
}
