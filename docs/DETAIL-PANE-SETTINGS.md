# Detail placement and resize ownership

`general.detailPanePosition` is `right` or `bottom`, with `right` as the
SecPivot compatibility default. The pinned KeePass 2.59 `AceMainWindowLayout`
defines Default/SideBySide; complete `SetMainWindowLayout` uses a horizontal
split for stacked windows and a vertical split for side-by-side windows.
SecPivot exposes that placement through Appearance → Layout and preserves its
existing right-side default. This is placement alignment, not WinForms geometry
or platform equivalence.

`general.detailPaneHeight` is an independent integer from 120 to 480 pixels,
default 220. Existing `panelWidths.detail` remains the right width, with its
unchanged 260–640 range and old object shape. TypeScript defaults, caller-fallback
normalization, Rust camelCase serde, native defaults/normalization and real
ConfigStore save/reload preparation carry both new fields. Malformed native
position/height values fall back without making an old configuration unloadable.
Changing placement preserves both remembered dimensions.

`usePanelLayout` subscribes to actual saved settings. It exposes position, fitted
height/width, current separator bounds, a bound main-content element and one
pointer/keyboard resize owner. ResizeObserver measures the available main region;
the displayed detail keeps at least 200 pixels of list width or 120 pixels of
list height where space permits, sharing very small regions proportionally.
Display fitting never overwrites remembered sizes. At 720 pixels or below
desktop resizing refuses and the existing mobile overlay remains authoritative.

A primary left-button gesture captures its pointer ID, axis, placement, workspace
epoch and initial dimensions. Foreign pointer events cannot move or release it.
Pointer cancellation/capture loss, hidden detail, changed placement/settings,
container change, detached element, workspace retirement and disposal restore
the unsaved draft and remove listeners/cursor/capture. A current owning release
persists changed dimensions once. Unrelated settings updates preserve live draft
sizes. Column/panel/height writes capture all fresh values first so synchronous
settings mirrors cannot replace them between writes.

The separator keys follow its orientation: Left/Up increases detail size,
Right/Down decreases it, Home/End selects current bounds and Shift increases the
step from 10 to 50 pixels. Cross-axis, composing or modified commands are ignored.
The handler uses current visibility and actual desktop space, cancels a live
pointer draft before applying keyboard intent, and never reads entry values.

Prepared coverage is three real ConfigStore/native groups, three actual frontend
settings groups, six complete compiled-controller groups with synthetic DOM APIs,
the existing complete auto-open/column tests, and the layout agent's six complete
markup groups. The sole verifier owns runtime execution, formatting, one assembled
build and actual-component theme/locale/720–721/short-height/multiple-tab evidence.
Root performed source/Git/syntax review only. No broad TODO item is checked.

The layout source commit is `8e750e73a7c32812bd7496183548c50b6621f532`;
Root integrates it as a complete cherry-pick with provenance. Shared references
describe the final configuration/controller/Page ownership. See
`DETAIL-PANEL-LAYOUT.md` for the grid and shared-control contract.

More → View → Entry details position exposes the same two persisted choices through
exact detail-position-right/detail-position-bottom leaves. The builder defaults
capability to false, checks the current position and disables the branch/leaves
when busy or unavailable. detailPaneMenuAction requires the unique enabled direct
View/position/leaf path; a duplicate, missing, unknown or cascade terminal refuses.
The complete Page dispatcher rechecks current vault, busy, reload, close and modal
state and skips a repeated choice. Four prepared actual-menu/full-dispatcher groups
cover the localized matrix and refusal boundaries. Existing menu chrome is reused.
