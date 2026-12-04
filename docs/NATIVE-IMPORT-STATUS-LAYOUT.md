# Native import status layout — development, acceptance pending

`ImportStatusDialog.svelte` retains its compact small `ModalShell`, existing file
icon, localized title/description and one `settings-note` phase paragraph. It
continues to accept the unchanged `ImportStatusPhase` prop; native-stage sourcing
and source/cancellation ownership belong to the import service and Root.

## Status announcement repair

The paragraph previously kept `aria-busy="true"` for its entire mounted lifetime,
without ever setting it to false. The W3C
[WAI-ARIA 1.2 aria-busy state](https://www.w3.org/TR/wai-aria-1.2/#aria-busy)
allows assistive technologies to ignore live-region changes while busy and process
queued changes when it becomes false. A permanently busy phase paragraph can
therefore suppress the very stage updates it is meant to announce.

The same persistent paragraph now retains `role="status"` and polite updates,
removes the permanently busy attribute, and explicitly sets `aria-atomic="true"`
so its complete localized phase phrase is the announcement unit. The status role
already implies atomic/polite behavior; the explicit attributes preserve that
contract in the source. There is no phase-driven unmount/remount or assertive
announcement. Actual screen-reader scheduling, first-mounted announcement and
coalescing of rapid phase changes are not claimed by this source repair.

## Compact theme gate

The existing small modal and single phase line are already appropriate for this
short-lived status surface. No CSS, theme token, font, spacing, duplicate control,
large step block, percentage, spinner or pretend cancellation action is added.
Shared `settings-note` continues to own muted text, note typography, 8px top
spacing and natural line wrapping; ModalShell retains existing small width,
header hierarchy, overlay, focus trapping and focus restoration.

Static review compared ModalShell and existing status paragraphs, including the
EntryTable polite atomic status pattern and shared note styles. Component
script/props, icon, title/description, element count, class and all layout bytes
are unchanged apart from the one status attribute replacement. Actual dark/light/
custom-theme, narrow/short-window, large-text, keyboard and screen-reader behavior
requires the sole verifier's later assembled acceptance.

The layout agent owns only this component and document. Root owns io/vault
services, native commands/events, locale text, shared references and TODO. Root
will add the matching shared-reference contract in the same cherry-pick integration
commit; stable skill/workflow routing requires no change.

Prepared from menu worktree baseline `7396e2211c338304c816864f638f4c9535a5ea84`
on 2026-12-04. Static staged-diff, inverse-byte and Git whitespace review were
performed. No product check, formatter, test, build or actual renderer ran on
this layout agent, and no TODO is closed.
