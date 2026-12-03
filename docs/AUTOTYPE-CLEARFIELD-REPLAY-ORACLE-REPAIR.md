# Clear-field replay cancellation oracle repair

The original affected replay log retained 41 passing cases and one failing case.
Its SHA-256 is
`c4acd4a4f164e0fb5a0817d0c1b833c6cb2f96c969b06ec1f972106bbea430d7`;
it remains in the primary repository under
`.workbuddy/todo-verification/group-autotype-231-239-gate-20261203-v1/remaining-v1/test-autotype-replay.log`.
The replay fixture preparation is preserved byte for byte in a separate parent.

The production executor checks cancellation before each token and native input
operation. `OwnedInput::key` synchronizes desired modifiers and clicks the key in
one call. Its Shift press and End click have no intervening cancellation check.
The input owner already owns cleanup before sending the press. Cancellation
from the synthetic Shift-press hook therefore finishes that End click, then
refuses the next token and drops the input owner, releasing Shift. No production
code, check boundary, input ownership or safety limit changes.

The fixture retains all three cases: normal Home/Shift-End/Backspace completion,
cancellation after Home, and cancellation during the Shift-End operation. Its
third case now expects exactly Home and End clicks plus Shift press/release.
Cancelled cases independently reject Backspace; the third case requires Shift
release as its final action. Exact complete action-order assertions and absence
of text/posts remain. Fresh replay admission proves replay-permit release, and
fresh text-input admission separately proves the owned input permit was released
in the existing Windows fixture. The latter call is feature-gated so the existing
non-Windows fixture still compiles unchanged.

No product tests, builds, Cargo commands or formatters run in the repair checkout.
The sole verifier owns affected continuation and preserves the original failure.
This is an oracle repair, not a passing replay or full-gate claim. Shared-reference
currency and TODO decisions remain with the primary integrator.
