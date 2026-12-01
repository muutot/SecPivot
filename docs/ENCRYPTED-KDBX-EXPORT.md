Encrypted88-90 composite verification is complete; see
`docs/ENCRYPTED-KDBX-EXPORT-VERIFICATION.md` for exact source hashes and limits.
The gate covers992 frontend and1382 ordinary native tests, ACL2, complete-command
selectors38/30, official KeePassLib32 and actual-component previews26. Initial
failures and affected continuation remain recorded; no second full verify was
run. Synthetic symlink/8.3 availability, native WebView/OS/provider, foreign
metadata and process-memory limits remain open. The two command slice changes
borrow the selected keyfile path without changing admission or credential scope.

# Encrypted KDBX export (88–90 combined coverage)

The desktop export menu adds an encrypted KeePass KDBX file. The dialog uses
the same captured whole-database, current browse-group subtree and selected-entry
scopes as XML export. `database.exportParentGroups` applies to either native
scoped format. CSV/HTML and browser/mobile exports retain their current scopes.

## Output credentials and saved policy

KeePass 2.59 `ExportUtil.Export` requests a separate key through `KeyCreationForm`
only when `Defaults.ExportMasterKeySpec` is enabled and the exporter requires a
key. `KeePassKdbx2.RequiresKey` is true. SecPivot maps the false-default option
to `database.exportMasterKeySpec`, using the existing strict settings save path,
TS/Rust defaults and shared database settings card.

With the option disabled, native serialization borrows the current session's
password and already acquired keyfile bytes. Neither value is returned to the
renderer. With it enabled, the dialog accepts a password and/or an existing
keyfile. Password repetition follows `security.repeatPasswordOnlyWhenHidden`.
No output password is saved or remembered, and no keyfile is generated. Closing,
destroying or disabling the separate-key control clears its bound fields.

`export_kdbx` accepts `{path, scope, key, sessionId}`; `key` is null for the
session key or `{password, keyfile}` for a separate key. The native password is
the existing guarded `VaultPassword`; the object rejects unknown fields and
has no Debug, Clone or Serialize implementation. Its presence must match the
saved separate-key policy. Renderer-local references are cleared on completion
or refusal, with the existing JavaScript string-erasure limitation.

## Native data and destination ownership

`VaultSession::export_scoped_kdbx_content` constructs an independent database
copy. Whole-database and root-alias exports preserve the complete modeled tree,
orphan binaries and deletion metadata. Scoped exports use the validated XML
subset implementation, preserving selected current/history fields, attachments,
icons and source order while omitting out-of-scope bookkeeping and tombstones.
References stay literal; unselected reference targets are not brought into the
export. Other modeled database metadata is retained.

The locked writer emits KDBX4.1, preserving loaded cipher, KDF, compression and
modeled data. A separate output key changes only the copy's master-key-changed
timestamp. Output never adopts credentials, changes the live dirty/revision/hash
state or replaces the session's source version. Unsupported foreign metadata
and newer-version semantics require independent evidence.

Vendor `clone_export_database` rejects live history leases before cloning.
`export_owned_kdbx` uses the standard encrypted writer and the same owned-copy
cleanup as scoped XML, clearing unprotected current/history fields and binary
buffers after serialization or unwind. Protected values retain their existing
drop policy. This is not proof that all metadata or process memory is erased.

`export_destination` accepts only an absolute local regular-file destination
with an existing canonical parent; it refuses document URIs, directories,
symbolic targets and Windows alternate-stream names. The active and registry
locks reserve every open local database and SaveLocal remote mirror until the
atomic named write completes. Missing source directories resolve through their
nearest surviving ancestor. The selected output keyfile is also reserved.
Reservation reads paths and file metadata, not reserved file contents. External
filesystem replacement remains outside the process locks.

## Admission, cancellation and follow-up

The page captures only nonsecret source/view/epoch/selection/file-name metadata.
It rejects stale or duplicate confirmation; only the invocation that admitted
busy state may clear its draft. Late pickers and replies cannot clear a new
dialog. The service copies scope arrays and key shape before any await, strictly
flushes settings and checks the same source before and after IPC.

Native caller-owned operation/active guards invalidate abandoned or replaced
sources. The worker rechecks source and saved parent/separate-key flags before
keyfile acquisition, before KDF and before publication. Keyfile bytes are bounded
and Zeroizing. Destination identity and all reserved paths are checked again
before writing. Already started I/O may complete after cancellation.

Output credentials are dropped before optional post-export open/show actions.
Those actions require a successful write, the same live source and both captured
and current saved preferences. An action failure reports an exported file with
failed follow-up, rather than a failed export. Native failures use content-free
categories in this dialog.

## Verification and remaining evidence

The sole verification agent completed the combined check: config
load/save/normalization, native KDBX reopen with session/password/keyfile keys,
complete source invariance, scope/resources and invalid-input atomic refusal,
destination reservations, complete command credential/caller-worker controls,
production frontend cancellation and menu behavior, official KeePassLib reopen,
and actual shared-component theme/320px rendering. The exact source hashes,
retained failures and conditional symlink/8.3 limits are recorded in
`ENCRYPTED-KDBX-EXPORT-VERIFICATION.md`. Existing XML evidence remains frozen;
retained checks apply only to identical supporting source bytes.
Real Windows/WebView/selector/opener behavior, Android/provider output, full
cross-client metadata semantics and process-memory erasure remain unverified.
No broad TODO is closed by this bounded verification.
