# KeePass proxy settings alignment

SecPivot mirrors KeePass's `AceIntegration` proxy configuration
(`ProxyType`, `ProxyAddress`, `ProxyPort`, `ProxyAuthType`, `ProxyUserName`,
`ProxyPassword`) and applies it to every outbound HTTP client in the backend.

## Official KeePass evidence

Read from `dlech/KeePass2.x` (branch `VS2026`):

- `KeePass/App/Configuration/AceIntegration.cs`:
  - defaults: `ProxyType = ProxyServerType.System`, `ProxyAddress = ""`,
    `ProxyPort = ""`, `ProxyAuthType = ProxyAuthType.Auto`,
    `ProxyUserName = ""`, `ProxyPassword = ""`;
  - all six fields serialize in the application configuration.
- `KeePassLib/PwEnums.cs`:
  - `ProxyServerType { None = 0, System = 1, Manual = 2 }`;
  - `ProxyAuthType { None = 0, Default = 1, Manual = 2, Auto = 3 }`;
    `Auto` exists for upgrade compatibility and is not offered in the dialog.
- `KeePass/Forms/ProxyForm.cs` + `ProxyForm.Designer.cs`:
  - radio choices "No proxy", "Use system proxy settings", "Manual proxy
    configuration"; address/port text boxes are enabled only for Manual;
  - authentication group "No credentials", "Default credentials", "Use the
    following credentials"; disabled when No proxy is selected; user/password
    fields enabled only for Manual credentials;
  - on load, Auto resolves to Manual when a user name or password is nonempty,
    otherwise to Default; on save the dialog writes an explicit
    `None`/`Default`/`Manual` value (never Auto).
- `KeePassLib/Serialization/IOConnection.cs`:
  - `GetWebProxyServer`: `None` → no proxy; `Manual` with empty address falls
    back to the system/default proxy; otherwise `new WebProxy(address,
int.Parse(port))` (or `new WebProxy(address)` when the port is empty); an
    invalid port logs a warning and falls back to the default proxy; `System`
    uses the system proxy then the default proxy;
  - `AssignCredentials` applies to both explicit and system proxy objects:
    `Auto` → Manual when user or password is nonempty, else Default; `None` →
    null credentials; `Default` → `CredentialCache.DefaultCredentials`;
    `Manual` with either field nonempty → `new NetworkCredential(user, pass)`.
- `KeePass/App/Configuration/AppConfigEx.cs`: calls
  `IOConnection.SetProxy(...)` when `AceApplyFlags.Proxy` is applied.

## SecPivot mapping

| KeePass field   | SecPivot setting (camelCase JSON)                               | Default                |
| --------------- | --------------------------------------------------------------- | ---------------------- |
| `ProxyType`     | `integration.proxy.mode` (`none`/`system`/`manual`)             | `system`               |
| `ProxyAddress`  | `integration.proxy.address`                                     | `""`                   |
| `ProxyPort`     | `integration.proxy.port` (string)                               | `""`                   |
| `ProxyAuthType` | `integration.proxy.authType` (`none`/`default`/`manual`/`auto`) | `auto`                 |
| `ProxyUserName` | `integration.proxy.userName`                                    | `""`                   |
| `ProxyPassword` | `integration.proxy.password`                                    | `""` (masked over IPC) |

Normalization trims the mode/auth identifiers case-insensitively (unknown values
fall back to `system`/`auto`), trims address/port/user name, and preserves the
proxy password bytes exactly (only the exact empty string means "keep").

### Secure persistence and IPC

The proxy password follows the same protection as remote profile credentials
(`src-tauri/src/platform/remote_secret.rs`):

- Windows: DPAPI-encrypted inline (`dpapi1:...`) in `conf/config.json`;
- desktop non-Windows: OS keyring reference `keyring1:proxy-v1/<root-hash>/password`;
- mobile: existing platform passthrough (no OS key store wired).

`ConfigStore`:

- `read_config` decrypts the stored proxy password and records whether a stored
  reference could not be resolved (`proxy_password_unreadable`);
- `write_config` protects the password on a clone before atomic persistence;
- `get_masked` and the `set` echo clear the proxy password, so it never crosses
  IPC or localStorage (`withoutSecrets`);
- `set` treats an empty incoming password as "keep the stored one" (the
  renderer only ever sees masked snapshots); a nonempty value replaces it;
- `proxy_settings()` is backend-only and returns the decrypted value to client
  builders;
- `proxy_secret_present` returns `{ saved, unreadable }`; `clear_proxy_secret`
  explicitly deletes the stored password (the renderer flushes pending edits
  first so a queued snapshot cannot restore it).

### Client behavior

All outbound `reqwest` clients (favicon downloads, HIBP range checks, S3 and
WebDAV blocking transports) build from the same plan in `src-tauri/src/net.rs`:

- `none` → `ClientBuilder::no_proxy()`, disabling environment and OS proxies;
- `system` → on Windows the WinINET `ProxyEnable`/`ProxyServer` registry values
  are parsed (plain `host:port`, `http=...;https=...`, and
  `host:port;secure=...` forms) into an explicit proxy URL; otherwise
  `reqwest`'s platform/env system-proxy detection is used;
- `manual` → `address` (scheme-less defaults to `http://`) plus `port`
  (1–65535); empty or invalid address/port falls back to the system proxy like
  KeePass; explicit URL construction ignores the URL path/query/fragment;
- authentication: `auto` resolves to `manual` when user or password is
  nonempty, else `default`; `none` sends no credentials; `manual` with either
  field nonempty sends HTTP Basic (`Proxy::basic_auth`).

The blocking S3/WebDAV client cache is keyed by the resolved plan (`url` plus
a SHA-256 digest of the password, never the raw secret), so changing proxy
settings opens fresh clients while existing sessions keep their transport until
reload, and clients are leaked once to keep their internal runtime alive.

## Documented limitations

- OS default credentials (`CredentialCache.DefaultCredentials`) rely on
  NTLM/Negotiate/Kerberos, which `reqwest` does not implement. `default` auth
  therefore applies no explicit credential header; proxies requiring
  authentication need explicit manual Basic credentials.
- On non-Windows platforms the system proxy URL is detected inside `reqwest`;
  explicit credentials cannot be attached to an auto-detected system proxy
  there. Configure a manual address with the system proxy URL to send Basic
  credentials.
- Manual proxy authentication uses HTTP Basic; Digest/NTLM proxy auth is not
  supported by the HTTP stack.

## Tests

- Rust `src-tauri/src/config/proxy_settings_tests.rs`: defaults/legacy
  deserialization, normalization/whitespace preservation, protected
  persistence/reload, placeholder-keep, replacement, explicit clear, masked IPC,
  and unreadable reference handling.
- Rust `src-tauri/src/net.rs`: mode/auth/port resolution, system-proxy fallback,
  WinINET parser forms, cache-key secrecy, redacted Debug, builder acceptance.
- Frontend `tests/proxy-settings.test.mjs`: defaults/normalization, persistence
  through mocked `set_config`, presence tracking, explicit clear ordering,
  panel/dialog/i18n/backend wiring.
