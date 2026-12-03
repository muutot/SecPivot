# Auto-Type snapshot store fixture repair

The 210–230 frozen source is `f505674cb2958e55eb6c163f33e069eca9567d45`.
The original full verification remains RED: the extracted EntryEditorDialog
script reaches `store_invalid_subscription_module` at source line 741 because
its new store subscriptions cannot compile through the fixture's compileModule
adapter. The original evidence under
`.workbuddy/todo-verification/group-autotype-210-230-gate-20261203-v1/`
is preserved.

The fixture now adapts `$fileReloadApplying` and `$vaultClosePending` to getters
backed by Svelte client state. Each mounted fixture subscribes to the actual
production stores and releases both subscriptions during cleanup. The service
import seam returns the real loaded modules, preserving `isVaultClosePending`
and `isTauriRuntime`; the module map also loads the actual tree and Auto-Type
sequence utilities introduced by the editor. No guard is replaced with a fixed
false value, and no source behavior or wire projection changes.

The four existing snapshot test groups and their assertions remain unchanged.
This repair is fixture compatibility work and does not itself prove the nested
editor's new reload/close behavior. The sole verifier owns the affected file's
continuation; this checkout runs no product tests, build or full verification.
No TODO or shared skill reference is changed.
