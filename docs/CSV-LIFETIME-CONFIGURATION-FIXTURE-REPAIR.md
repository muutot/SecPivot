# CSV lifecycle configuration transport fixture (prepared)

The latest-v5 sole verifier retained 175 passing groups and one failure in the
176-group affected frontend composition. The failing original group was
`actual CSV handler refuses a late source choice after view ABA, operation
supersession or native lifetime replacement`: its unchanged `calls.length === 0`
assertion observed one command. The immutable RED is
`.workbuddy/todo-verification/lastpass-icons-verification-gate-20261205-v5/canonical-08-affected-import-frontend-v2.log`,
SHA-256 `8feb5d63db52fc589d0584ad1751daac469ee982104751b70a80c1d1f1c38aa4`.

The sole verifier's command-name/index/stack-only diagnostic passed the original
group alone. The complete file retained 21 passes and the same failure; the
sole final command was `set_config`, issued by `writeSettings` through
`LatestPersistQueue` and the settings debounce timer. No late `import_entries`
or `add_group` was recorded. The diagnostic never logged invoke arguments or
CSV data and retained the original source and results. Its archived receipt is
`io-lifetime-diagnostic-v3/full-file-receipt.json` within that gate, SHA-256
`0aac2265889b1bd46058908242f84d1b7708aa0de9cb3a954c61a30a48e4a8e8`;
the complete log has SHA-256
`86542a656103b8f208f882e0e57d2570cd8d573aca8ff842209cec78892339c0`.

The repair adds one exact `set_config` branch before the existing synthetic
invoke capture. It requires exactly the `config` argument and an object
snapshot, captures that configuration write separately in memory, and returns
an independent clone of the complete submitted settings. This matches the
existing frontend `invoke<AppSettings>("set_config", { config: value })` and
native `Result<AppConfig, String>` return contract. A vault-state-shaped or
empty acknowledgement would misrepresent that contract. All other commands
retain the original capture, picker/read handling and group/bulk behavior.

One appended group runs the complete production Page CSV handler and real IO
choice while the actual settings service toggles `focusSearchOnType` and
flushes its persistence queue. It checks the complete captured configuration
and saved store, zero import calls before choice completion, and four source
cases: a current choice still submits the exact shared native wire; view ABA,
operation supersession and native lifetime replacement still submit nothing
and publish no feedback. Cleanup retires pending fixture operations, releases
any choice, restores the native epoch and preference, and flushes restoration.
All existing 22 test bodies, assertions and oracles remain unchanged; the file
now has 23 prepared groups. No generic command filter or zero-assertion change
is introduced.

Builtin string/UTF-8/byte/hash review removes the exact appended group, two
imports, capture array and transport branch and reproduces the complete
26,795-byte original from both Git and the immutable formatted source, SHA-256
`69f5717f89a3d0b483a55cc46959fbe7a6439d1163f074a5d9e08a61aad060eb`.
The prepared file is 30,539 bytes, SHA-256
`c0c5192bef926af8bb7c3e3d45653a901a34c5f74641cd0eb674b99bf50f25f4`.
Production IO, Page, settings, persistence queue, native config command and
the shared LastPass fixture remain byte-identical to base
`e5a374e088f93b45120c185b72ab1ac4336d2345`.

The staged documentation currency review identifies a fixture-only mismatch
with the already documented settings acknowledgement contract. This focused
record captures the diagnosis and bounded repair; Root owns shared maintenance
currency and integrates the complete commit with `git cherry-pick -x`.
No CSS, markup, schema, production guard, shared reference or TODO changes.
This repair agent executes only source/Git and builtin byte/hash review, with
no parser, test, compiler, transpiler, formatter, npm/Cargo, build or product UI.
Runtime and formatting acceptance remain with the sole verifier against the
final assembled queue, retaining the original RED. Preparation is not a pass.
