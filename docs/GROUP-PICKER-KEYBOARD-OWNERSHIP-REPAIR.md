# Group picker keyboard ownership repair (prepared)

The actual complete Page create-editor flow exposed two keyboard failures in
the frozen icon/editor/RPC batch. In dark English at 1280 by 650, Escape closed
both the open GroupPicker and its containing editor. In light Chinese at the
same size, Enter on a child-group button closed the picker by committing the
currently browsed root before the button's native click could browse the child.
The original v3 and v6 receipts and failure images remain immutable under
`.workbuddy/todo-verification/entry-icons-rpc-gate-20261204-v1`.

GroupPicker now attaches its complete keyboard handler to its trigger and
listbox panel instead of window. Closed, previously consumed and foreign-target
events are inert. Owned Escape prevents the default action, stops propagation,
closes only the picker and restores trigger focus with preventScroll. Owned
button Enter stops propagation while preserving native activation of the
existing trigger, child, breadcrumb and confirm click callbacks. Nonbutton
Enter retains explicit confirmation of the browsed group. Tab remains
unconsumed so the complete outer ModalShell focus trap continues to work.

The picker remains a nonmodal control. It does not acquire a modal escape scope:
doing so would make the outer ModalShell's existing top-scope guard skip Tab
handling while the picker was open. Foreign nested-dialog events stay outside
the picker bindings and the existing actual modal stack owns their Escape.

Seven prepared frontend groups compile the complete actual GroupPicker and
ModalShell scripts, use the real escape-stack module, and extract complete
actual markup click expressions. Deterministic props, settings subscription,
DOM layout/focus and native default-click boundaries are fixture seams. They
cover committed-group Escape, button and nonbutton Enter, both outer Tab
boundaries, inert/foreign events, real nested modal scopes and structural
binding ownership. The native click/layout seam is not proof of actual browser
dispatch; the sole verifier continues the affected complete Page UI scenarios.

The theme-token gate reuses the existing Select pattern of trigger/listbox
keyboard bindings and preventScroll focus restoration. GroupPicker's complete
style block is unchanged, with no token, metric, image slot or layout change.
Mouse browsing, double-click confirmation, outside click and custom-image
selection retain their existing bodies. No vault command or save is added.

This agent performed source/Git review and diff checks only, without running
tests, parsers, compilers, formatting or browsers. Root integrates the whole
focused commit with cherry-pick -x; the sole verifier owns final formatting,
affected frontend groups and actual UI continuation. Root owns linking this
stable ownership repair from the shared maintenance/CSS references during
integration. No TODO or broader custom-icon completion claim is checked.
