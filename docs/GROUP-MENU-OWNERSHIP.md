# Group menu ownership198 (bounded composite acceptance)

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Eight complete-component function/store/tracker groups cover distinct owners, takeover/late close, source/readonly/forged dispatch and actual row anchors; Page scenes cover root keyboard and ordinary hold.

Development descriptions below are historical implementation notes; pending-verifier statements describe the original pre-acceptance state.

Every GroupNode now registers a distinct context-menu owner using its Svelte
component ID. Two ordinary group menus no longer share the literal group owner.
Both root and ordinary nodes initialize $props.id() in a direct top-level
declaration, as required by the installed Svelte compiler, before deriving the
owner prefix. This source inspection is not a successful compile or runtime gate.
Opening another group/root/page menu retires the previous menu; a late close or
destroy clears only its own owner. The raw menu state preserves the exact
captured VaultGroup object and read-only flag without deep proxy conversion.
Snapshot replacement and permission changes discard the captured source.
The parent still keys GroupTree by the published snapshot's session epoch.

Dispatch captures the source, closes its own menu and checks current ownership,
group identity, captured permission and currently enabled action before forwarding.
The211 native capability permits readonly General/Auto-Type inspection; recycled
groups receive the same property entries. Missing callbacks or browser capability
keep these actions disabled. Existing mutations still require writable state.
Read-only menus display disabled mutation rows and
forged actions are refused. Opening a dialog no longer leaves the invoking group
menu open. Existing native session/transaction gates remain the final mutation
boundary; this does not add persistence or claim full group-editor safety.

Context Menu / Shift+F10 opens the ordinary group's menu beside its row. A native
context-menu event with zero coordinates uses the row rectangle rather than the
viewport corner. This adds keyboard reachability and a coordinate fallback;
The199 development now adds source-bound touch long-press tracking; see
GROUP-MENU-LONG-PRESS.md. Native WebView evidence remains open.

Theme gate: reuse ContextMenu/MenuItem and existing disabled-row behavior.
No CSS, theme token, glyph, row dimension or visible menu item is added.
Root performed source/Git review only. Sole-verifier evidence is queued after
the frozen183–196 batch: sibling and nested group ownership, root/page takeover,
late close/destruction, same-UUID snapshot replacement, permission changes,
forged dispatch, keyboard/zero-coordinate placement, readonly and actual
themes/locales/320px. No broad TODO is checked.
