# Password-reference confirmation91–93 composite verification

The final combined source is covered by one full verification attempt followed
by uncovered and affected continuation. The initial failures remain recorded;
this report does not describe a single green full verification run.

## Frozen evidence

All paths below are relative to the main repository's local
`.workbuddy/todo-verification/` evidence directory. Frozen evidence is preserved
outside Git; this document records the exact receipts.

- `password-reference-91-93-final-gate-20261202-v1`: initial966-file source
  freeze SHA256 `e041d7ef1b06ad0e1809f58c15d4a3bc42f61ca5af03bd0c80adeb430a005d81`.
- `password-reference-91-93-affected-20261202-v1/composite-coverage.json`:
  SHA256 `512e32a3903f60ed741cae5c6c326247a3b05c71922dfb3bc25ce34acf2cc74e`.
- Final source freeze:
  `415cdb202bc593b05ea3057473771006f510be44e921e026ea8b0d8200a11ae5`.
- Affected receipt:
  `54bdda9502df72ed50daa9cbc1fb5e06fae1fb61d3adfcc27a5a5f0ff61645ee`.
- Official comparison v4 receipt:
  `2f512fea2a598fec61cf566977ac62578bce6fd7b806b5286f8a9267656b6a09`.
- Actual-component UI receipt:
  `cb1c9962bc067274bb157e673ebeefe6941787538762deb4c5911141c2363a80`.

The final966-file inventory retains962 unchanged supporting-source files.
Four repair files differ: replay fixture, config test, prompt implementation
and credential tests. Documentation added after freezing has a separate
document-only closing check.

## Combined results

All27 canonical verification stages have combined coverage. The first full
attempt passed frontend1000, type/contracts/build and earlier recorded stages,
then stopped at replay-fixture compilation with E0624. Uncovered continuation
reported native1385 pass/3 fail/3 ignored and a Clippy failure. Eight
affected checks cover formatting, replay29, the exact config test, default
credential opt-out, ACL2, bin targets, doc targets and Clippy. Bin/doc targets
execute successfully with zero tests; they are not extra test coverage.

The native result comprises1386 fully exercised non-provider ordinary tests:
1384 retained successes, the repaired config test and the original Bitwarden
oracle executed in isolation with its original executable/assertions/100ms
boundary. Another two ordinary credential test entries are invoked under the
default opt-out policy. Their live provider branches are skipped; only the
three empty-path rejection assertions in the guard test actually execute.
Those two invocations are not credential-store interoperability evidence.
Three ignored entries are excluded from ordinary executed coverage; the new
synthetic password-reference artifact emitter is separately executed once
using the preserved original native executable.

The new coverage includes six native reference/config groups, eight frontend
controller/settings groups and eight complete-production prompt/replay groups.
The full replay selector passes29 groups; existing options selectors pass38
Windows and30 other-platform groups. Tests exercise actual-reference detection,
terminal values, transforms/picker sources, HOTP consumption, strict saved
policy, cancellation/lock/revision/ABA/expiry/focus, no preview, prompt ordering
and input-boundary policy changes with synthetic native/API seams.

Official comparison42/42 passes against the complete pinned KeePass2.59 helper
and cache bodies, with byte equality checked. Earlier v1–v3 oracle failures
remain preserved. UUID return formatting is an existing difference: KeePass
uses32 hex characters and SecPivot36 dashed characters; the final comparison
explicitly compares UUID identity. This does not establish exact output-format
equivalence or complete SprEngine behavior.

Actual mounted components pass30 scenarios across three themes, two languages
and1280/320px. Representative light desktop prompt/settings, dark Chinese
narrow prompt and custom Chinese narrow settings were visually inspected.
No overflow, renderer secret leakage or component errors were observed in
those isolated previews; this is not native WebView execution.

## Repairs and limits

The replay fixture removes a private-method call without weakening input or
cleanup assertions. The config test now verifies the actual bad-file fallback
to normalized defaults while retaining strict serde-type rejection. The
production prompt changes `map_or` to equivalent `is_none_or` for Clippy.
Credential tests require exact `SECPIVOT_CREDENTIAL_LIVE=1` before any nonempty
path/provider operation, use independent synthetic UUID paths and retain
strict readback/deletion/idempotency assertions when opted in. Provider errors
then fail instead of being silently converted to an availability skip.

No live credential store was accessed during the affected run. The original
provider deletion/readback failure remains recorded and unresolved as platform
evidence. Real Windows/WebView/focus/input, non-Windows prompting, complete
client/recursive SprEngine semantics and full process-memory erasure remain
open. No broad TODO checkbox is closed from these bounded results.
