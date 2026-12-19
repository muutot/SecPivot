# Icon picker layout (bounded composite acceptance)

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

Configured base20/secondary16 with512 icons and End keyboard executes in v6; computed numeric label size is16px. Older base-token-only boundary attempts remain historical.

2026-12-20: EntryIconDialog's built-in grid now renders `KEEPASS_ICON_CHOICES`
(one first-occurrence index per distinct glyph) instead of all 69 built-in
indices. Each cell keeps its real KeePass index for its glyph, number, title,
aria-label, data attribute and keyboard focus target, while all 69 indices
remain valid stored selection values. The all-69 grid descriptions below are
historical.

Development descriptions below are historical implementation notes; pending-verifier statements describe the original pre-acceptance state.

EntryIconDialog's keyboard grid previously focused its Arrow/Home/End target
with preventScroll: true and no follow-up scrolling. A long grid could therefore
select and focus an item outside the scrollable modal's visible area. Its fixed
44px minimum columns also omitted the width of larger configured text and
three-digit custom-icon positions, even though the accepted catalog permits
512 custom icons.

After the existing tick, the keyboard handler still checks busy state, request
identity, connected grid and original focus ownership. It additionally rejects
a missing or disabled target and verifies that focus actually moved. It then
locates only that target's nearest [data-modal-scroll-region] ancestor and adjusts
its scrollTop only when the target exceeds the visible vertical bounds. Bounds
include clientTop/clientHeight and the existing eight-pixel reveal padding,
leaving room for the shared normal/forced-color focus outline. This keeps the
underlying property editor and page scroll positions intact. There is no global
scrollIntoView call, smooth animation, extra timer or asynchronous ownership.
The213 shared ModalShell continuation places that marker on its normal scrolling
body, retaining the header/actions and an outer short-window overflow fallback.
The same logical change updates this selector so keyboard reveal uses the actual
owning body; see MODAL-SHELL-LAYOUT.md. Existing guards/padding remain.

Grid columns now retain the existing 44px floor while also reserving the
existing 16px icon, 4px internal gap, 8px horizontal padding and 2px border
(30px total), plus two character widths for builtin indices0–68 or three for
custom positions1–512. The grid's secondary-font token and tabular-number
variant match the inherited number rendering, so ch tracks that typography.
The minimum is capped by the available width and all tracks remain flexible.
Increasing the configured font can therefore reduce the column count instead
of squeezing icons or overflowing their number labels.

Builtin SVGs sit in a component-owned fixed16px wrapper, and custom images
also use a nonshrinking16px flex basis. Number labels do not shrink or wrap.
The existing 30px control height, 4px grid/internal gaps, padding, borders,
semantic theme colors, selection tint and global focus styles remain. No
theme token, palette, font stack, control size or modal surface is added.

All69 builtin choices and bounded existing custom choices remain present with
the same indices, titles, ARIA labels, checked state and Tab stops. Vertical
keyboard movement still derives the column count from actual computed grid
tracks. Selection/default-reset, busy/loading validation, managed return,
Apply/Cancel/Escape and source-bound parent callbacks are unchanged. This is
also the picker used by standalone group selection and the nested group
property draft; the layout performs no database mutation or resource I/O.

Only source review and git diff --check were performed here. No product test,
check, build, formatter or rendered verification was run. The sole batch
verifier owns acceptance on the final assembled source, including:

- Builtin0/68 and custom1/99/100/512 at 320px and desktop widths, with default
  and maximum configured secondary text, both languages and all five themes;
  number containment,16px images and computed-column keyboard movement.
- Short viewports and long custom grids; Arrow/Home/End reveal above/below the
  current visible range and retain both the outer editor's and page's scroll.
- Already-visible targets, borders, focus outline and clamped scroll limits;
  no unnecessary scroll and retained modal Tab/Shift+Tab ownership.
- Busy/disabled, superseded key requests, closed/replaced grids or changed
  focus before tick; none may focus or scroll an obsolete target.
- Entry and group modes, default-reset drafts, manage return, nested picker
  Apply/Cancel/Escape, lazy previews and outer cancellation without writes.

No broad TODO is checked from this development change. Native WebView and
platform rendering remain separate evidence.
