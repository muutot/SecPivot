# Password-reference confirmation (91–93)

Combined source/config/production-body/official/UI evidence is complete for
the bounded behavior described here. See
`PASSWORD-REFERENCE-CONFIRMATION-VERIFICATION.md` for frozen receipts, retained
failures and platform limits. Historical verification requirements below
describe the coverage plan; they do not imply live platform completion.

`general.showRefPPlhConfirmDialog` maps KeePass UI.ShowRefPPlhConfirmDialog,
with a true default, strict TS boolean normalization and native saved boolean.
The Appearance Display setting uses the shared toggle and the existing actual
Windows Auto-Type capability. Browser/mobile/unsupported adapters disable it.

## Actual reference use

The pinned KeePass2.59 SprEngine.FillRefPlaceholders confirms resolved P
references during Active compilation. Passive list/read compilation does not
prompt, avoiding mass confirmation. The existing mask/ForcePlainTextPasswords
branch is independent; ordinary Auto-Type uses plaintext output.

SecPivot's entry compiler records a nonsecret password_reference_used flag
only when a successful resolver uses a direct P reference or follows a complete
P@I credential reference. Username→password chains are included. The standard
password/username fast paths retain this flag; OTP code-only context leaves it
false. Escaped braces, omitted comments, unrelated reference text, terminal
field values and non-P references cannot independently trigger it. Transform
arguments and character-picker sources use the same actual resolver.

Passive get_entry_password/get_entry_username, list/Quick Find/picker metadata,
Bridge/RPC and export reads keep their existing no-dialog behavior. The raw URL
override context, TCATO's literal channels and unsupported platform adapters
are outside this Active Auto-Type confirmation surface. Full recursive SprEngine
and additional active URL placeholder execution are not claimed.

## Bounded native prompt

The admitted replay owns the compiler's flag, its existing cancellation permit
and source lifetime/revision. On Windows, the worker reads the saved scalar
before character selection/input. When enabled it asks for one explicit approval
per Auto-Type operation through the existing main-window character-prompt board.
The confirmation carries only random ID, kind=passwordReference, zero length/count,
hidden=true and a deadline up to120seconds. It has no source/password/reference
expression in the renderer or dialog text.

Native reply accepts only empty positions, hidden=true and accept=true for this
kind. Preview/reveal requests are refused. The frontend validates this shape,
provides the shared compact ModalShell/Button/Feedback confirmation, and suppresses
character grids, text fields and reveal controls. Cancel/Escape/disposal/expiry
refuses the operation. The optional legacy Characters discriminator is retained
in the controller for existing request shapes; unknown kinds are refused.

The same broker source/destination/deadline checks apply while the prompt owns
focus. The exact original external destination is restored before any input;
third-window focus changes revoke permission. Lock, source replacement and A→B→A
invalidate the request; approval does not revive an old source. The broker stores
an empty source buffer for confirmation. Its cancellation and Drop behavior remain
shared with character selection.

Input-boundary checks read the latest saved scalar. If a previously disabled
policy becomes enabled without an approval, the operation stops before further
input; an approval remains valid only for this admitted operation. Non-Windows
adapters retain their previous input behavior and do not claim confirmation.

SecPivot deliberately uses a single generic prompt and cancels all input on
refusal. Official KeePass can confirm/cache individual full REF expressions and
replace a denied password with an empty string, then continue its compilation.
SecPivot does not expose reference queries that may themselves contain secrets.
No inline “do not show again” control is added; the saved setting is authoritative.
Any HOTP already consumed during preparation retains the existing published
state and is not rolled back by a later confirmation cancellation. No compilation
retry is performed after approval, so it cannot consume HOTP a second time.

## Evidence still required

The sole verifier must cover old/default/true/false config persistence, exact
reference-use detection and literal boundaries, full current replay/broker
production bodies, policy changes, source/ABA/lock/expiry/third-focus refusal,
confirmation-to-character-selection ordering, no preview leakage, disposal and
HOTP consumed-state preservation. Include actual shared UI components in three
themes/two languages at1280/320px and pinned official source/oracle comparison.
Existing context/fixture literals must include the new nonsecret flag while
preserving all secret-cleanup and input assertions.

The bounded combined verification is recorded separately. Real Windows/WebView/focus/system input,
non-Windows prompting, complete client/SprEngine semantics and full process-memory
erasure remain open. No broad TODO is closed from the presence of this setting.
