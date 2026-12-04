# Import status compact layout

The status dialog keeps the existing small ModalShell and one localized
`settings-note` phase paragraph. It now opts into the shell's existing
scrollable mode so short windows bound the surface height and retain access
to the complete header and current phase.

## Direct source evidence

At the development base
`51670c363f85cc5bcd01a6ea2f58d999a47a0d91`, the small shell already limits
width to `min(340px, calc(100% - 40px))`: 280px at a 320px viewport.
The shell, heading and body use `min-width: 0`; the localized phase uses
the shared note font and ordinary word wrapping. There is no evidence for
another width rule, smaller font or replacement surface.

The former status caller omitted `scrollable`, whose shared default is
false. That path has no height cap or overflow fallback. With the existing
prop enabled, the shell uses the viewport-minus-48px cap, the bounded body
and outer fallback scrolling. The shared body retains its 46px reading/focus
minimum, so the normal status surface is slightly taller while staying in
the small shell. No child-control or shared-layout CSS is overridden.

For a one-line phase at the default 10px note font, the existing 1.5 line
height plus 8px top margin contributes 23px. The shared 46px body minimum
therefore adds 23px to that body. This is a CSS-derived default delta, not
a measured scene; wrapping and configured fonts change the actual height.

Read-only Clipboard references were its compact ConfirmDialog and
BackgroundOperationStatus. They support concise semantic status and restrained
spacing; their native dialog, action buttons and numeric operation counters
are not copied into SecPivot's generic phase-only status.

## Preserved contracts and acceptance

The component script, language selection, title/description/icon and phase text
remain unchanged. The live region keeps `role=status`, `aria-live=polite`
and `aria-atomic=true`. There is no new filename/path/original payload,
percentage, spinner, close or cancel action. Operation/source ownership remains
in the existing service; this component adds only a shared layout prop.

Only static source/diff review is complete. The sole verifier owns light/dark,
both locales, 320px and short-window rendering in the following assembled batch,
including large configured note fonts, phase transitions, keyboard reachability
and return focus. This later unit is outside the currently frozen verification
source; no TODO is closed.

Documentation synchronization for Root: the CSS reference's ImportStatusDialog
paragraph should retain its theme/live-region facts while recording the existing
scrollable body and outer short-window fallback. The component introduces no
CSS or theme token.
