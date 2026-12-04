# Native import progress argument — development, acceptance pending

The three native file import commands retain the frontend optional JSON key
`progress`, but receive it as the repository-owned `ImportProgress` argument.
The prior `Option<Channel<NativeImportPhase>>` signature is incompatible with
locked Tauri 2.11.5: `Channel` implements direct `CommandArg` and serialization,
but not deserialization; the generic optional-command path requires
`Option<T>: Deserialize`.

## Public API conversion

`ImportProgress` now implements `CommandArg<'de, R>` for every Tauri `Runtime`.
It clones `command.message.webview()` before consuming the command argument
and uses the locked `Option<JavaScriptChannelId>::deserialize(command)` path:

- Missing `progress` or explicit JSON `null` produces no observer channel.
- A valid Tauri channel string is converted with public `channel_on(webview)`
  and bound to the invoking WebView. The locked framework owns ID parsing,
  message ordering, serialization and end-of-channel transport.
- Invalid string, type or raw-byte argument payload rejects with the fixed
  `IMPORT_PROGRESS_INVALID` category. Framework deserialization errors may
  include the submitted value; they are discarded rather than returned or logged.

`ImportProgress` itself does not implement `Deserialize`, avoiding overlap with
Tauri's deserialization-based blanket `CommandArg` implementation. Its existing
`Clone`, `Default`, phase enum and `report` body remain unchanged. The obsolete
`new` constructor is removed; commands forward the already constructed argument
to the same complete worker/preparation/application helpers.

## Argument lifetime and execution boundary

Each public command places `progress: ImportProgress` first. The pinned
tauri-macros 2.6.3 wrapper iterates parameters in declaration order and generates
an async call whose argument expressions use `?`. A successfully constructed
channel therefore exists before later path, session or settings argument decoding;
if a later argument rejects, that temporary drops through the normal channel
lifetime. The final native channel clone attempts its existing end notification.
This does not guarantee delivery to a detached renderer or repair failures before
argument parsing starts, such as rejection at the framework dispatch/ACL boundary.

Rust parameter order does not change JSON property naming. No frontend argument,
mandatory dummy channel, extra IPC, global broadcast/listener/state, channel
private API or JavaScript internal cleanup hook is added. Only fixed reading,
parsing and applying phase strings may be sent. Status remains observation,
independent of admission, source/lifetime checks, worker permits, candidate
application, rollback and final masked publication. Those complete bodies and
existing test-only `ImportProgress::default()` adapters retain their bytes.

Root separately moves local Bitwarden URI-settings validation before frontend
channel creation. That frontend change is outside this argument repair commit.

## Static reference identity

The repository Cargo lock pins Tauri 2.11.5 and tauri-macros 2.6.3. The following
installed primary-source API sections were inspected without execution. Complete
raw-file SHA-256 identities distinguish this API review from another installed
package version:

- `tauri-2.11.5/src/ipc/channel.rs`
  `8533436b36afb959401052ab0bd7990c63817e9d984fe0daa49a80bc6ed35e5f`
- `tauri-2.11.5/src/ipc/command.rs`
  `d611effb696608cf698d25c203fae99b05f862ef2321fef1d71ee75aa54e470b`
- `tauri-2.11.5/src/ipc/mod.rs`
  `8c18c612897de97dc4e1b3c1aa62869b66d610e85093e2015b1b6abc3418364d`
- `tauri-macros-2.6.3/src/command/wrapper.rs`
  `1ff1fbc6f18e0eeed00b8d33eda8e5111b0b203f5ff77e1a0cfd5929975b21e3`

No dependency, upstream registry source or lock is changed or distributed.
Only repository-owned argument glue calls the public APIs.

## Integration and delegated acceptance

Prepared from fixed Root source `8fc552d6d54ccc648d094ab9c8a480560d265179` on
2026-12-04 in a separate `codex/` worktree. This commit owns only
`commands/import_progress.rs`, the three command parameter/forwarding changes
and this document. Root owns frontend IO/service changes, shared references,
main integration and TODO. Matching shared references are added in Root's
same cherry-pick integration commit.

Static staged-diff, inverse-byte and Git whitespace review were performed.
No product compiler, test, build, formatter, native IPC or renderer ran on this
repair agent. The sole verifier must exercise actual generated command argument
conversion for omitted/null/valid/invalid progress, fixed-error nonreflection,
first-argument cleanup after later decoding refusal, and existing detached-send/
worker/transaction regressions at the next 308+ assembled milestone. Frozen
287–307 excludes these import sources and is not evidence for this repair.
Actual WebView/provider callbacks, complete client interoperability and process
memory erasure remain separate evidence limits. No TODO is closed.
