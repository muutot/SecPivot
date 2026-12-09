# Secret handling audit (source-level)

Scope: what SecPivot persists, logs, or transmits outside the in-memory
session. Audited by reading source, not by running the app; anything that
needs a real session is listed at the end.

## Renderer

| Sink             | Finding                                             |
| ---------------- | --------------------------------------------------- |
| `console.*`      | **None.** No call sites anywhere under `src/`.      |
| `localStorage`   | Exactly two writers, both in the browser-demo path. |
| `sessionStorage` | Not used.                                           |

Both writers pass through a `withoutSecrets` filter before serialising:

- `services/settings.ts:1761` clears `accessKey` and `secretKey` on every
  remote profile, then `writeSettings` at `:1779` is the only `setItem`.
- `services/vault.ts:843` deep-clones, deletes `password` and `totp` on every
  entry, blanks `customFields[].value` where `protected` is set, and recurses
  through child groups; `browserPersist` at `:864` is the only `setItem`.

`CustomDataEntry.binary` (a base64 item that other KeePass clients can write)
is not stripped, but no demo data or browser-persist path carries
`customData`, so the sink is unreachable today. If a future demo ever ships
custom data, that field must be added to the strip list.

## Native

- Every `eprintln!` under `src-tauri/src` is a fixed prefix plus an error's
  `Display` (`"[bridge] request handler panicked"`, `"local backup settings
could not be applied: {error}"`, and so on). No credential bytes, no entry
  values, no key material.
- Remote WebDAV/S3 secrets never reach `config.json` in plaintext: Windows
  DPAPI-encrypts them inline, other desktops store a `keyring1:` reference and
  keep the secret in the OS key store, and `remote_secret::load` returns
  `None` — never the literal reference — when a reference cannot be resolved
  (see `references/data-contracts.md`, "Unreadable remote credentials").
- Diagnostics/logging is off by default (`logging.enabled`, mirroring KeePass
  `AceLogging.Enabled`) and is configured from `store.data_dir()`.

## Key-file buffers

`prepare_local_open` / `prepare_remote_open` and the keyfile-replacement path
move key material through `Zeroizing` wrappers; `wipe_secret_string` and
`wipe_secret_bytes` overwrite the replaced master password and keyfile. The
synthetic credential fixture (`test:vault-credentials`, 25 assertions)
executes those paths and asserts that secrets never persist in plaintext.

## Not covered here

- Process residue: verifying that freed pages never held key material needs a
  live process inspection (procdump/crash dump review), not source reading.
- Android Keystore, key-file URI grants and the four-ABI APK need a device.
- Framework-level logging inside the WebView or Tauri plugins is not visible
  from this repository's source.
