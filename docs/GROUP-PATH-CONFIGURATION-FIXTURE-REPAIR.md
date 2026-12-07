# Group-path import configuration transport fixture (prepared)

This repair starts from the complete G3 formatter
`03ea6b6ddb1468147913367d7be3b1452744ab23`. The sole verifier's actual affected
frontend run retained 64 groups: 61 passed and three failed in
`tests/group-path-import-service.test.mjs`. The failures at original lines
151, 173 and 194 reach `vault.closeAll` and `appSettings.flush(true)` before
their synthetic group-import operations. The original CSV lifecycle and real
settings-interference groups passed in that same run.

The immutable RED is
`.workbuddy/todo-verification/atomic-import-icons-verification-gate-20261205-v1/canonical-08-affected-frontend-v2.log`,
9,079 bytes, SHA-256
`dba9ab1c5bf86240b89aec79d8da0502707751c2ea14ad14d48397a8593f3da3`.
The adjacent `canonical-08-affected-frontend-v2-receipt.json` has SHA-256
`3c6dc141238603fa26879735a3b386d01fd9227e5adc976bc23efc3a0aa8b0c8`.
Those results and receipts remain historical evidence.

Direct source review confirms the fixture rejects unexpected commands; it
does not return a generic null acknowledgement. Its missing `set_config`
handler rejects the real settings queue's pending write, and the required
close flush then fails. The existing frontend contract is
`invoke<AppSettings>("set_config", { config: value })`; the native command
returns the complete saved configuration.

Only one exact transport branch and one in-memory capture array are added
before the original command capture. The branch requires the sole `config`
argument and an object snapshot, captures an independent clone, and resolves
with another independent clone of the complete submitted configuration.
Configuration writes remain separate from vault/import calls. Every other
command retains its original capture, dispatch, pending reply and unexpected
command rejection. Real settings persistence, mandatory close flushing and
production import ownership are unchanged.

No test is added or rewritten. All five original bodies and oracles remain
byte-for-byte, including exact padded paths, complete wire copying, cancellation,
malformed offers, native failure, late close and browser fallback. Builtin
string/UTF-8/byte/hash review removes the two exact insertions and reproduces
the entire original 9,069-byte Git file, SHA-256
`4f9fa9fd7b1dd6936b61616c17e6eed80217dec4f4c4c01901213b7635557103`.
The prepared file is 9,453 bytes, SHA-256
`84b6fd7f9a20939f01a68af8d731a625ce6d097b1011290cfeed6544817cc5a7`.
The complete unchanged five-test section is 4,752 bytes, SHA-256
`71b416cb0fc3a60dba208887fa227f0203e760a3d0e06a36a33deb714643baac`.
Vault, IO, Page, settings, persistence queue, native config and native grouped
import source remain byte-identical to the G3 base.

The staged documentation currency gate identifies a fixture mismatch with an
existing configuration acknowledgement contract. This focused record captures
the bounded repair; shared skill/reference ownership stays with Root, which
integrates the complete commit through `git cherry-pick -x`. No TODO changes.
This repair agent performs source/Git and builtin byte/hash review only, with
no parser, test, compiler, transpiler, formatter, npm/Cargo, build or product UI
execution. The sole verifier continues the three actual failures and required
format closure while retaining prior successful scopes. Preparation is not a
passing runtime result.
