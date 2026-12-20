Final import/custom-icon acceptance is sealed in
docs/ATOMIC-IMPORT-ICONS-VERIFICATION-20261207.md. All29 canonical stages
have composed passing evidence:1830 distinct frontend groups, actual full
Rust1680PASS/four ignored plus ACL2,110 canonical browser PNGs and one
final86-output frontend build. Original REDs and affected continuations remain.
Root independently audited all628 ledger artifacts,65 dependency manifests,
227 unchanged closure inputs and the complete source/archive/output hashes
before complete report24cfa015 integration through cherry-pick -x.
Later literal/FTP/file URL units are outside that freeze and require the sole
verifier next composed acceptance. No broad TODO is checked.

CustomIconPreview reuses existing 13/16/20px glyph/image sizes and caller-provided 0/2/3px image radii. Five ordinary display parents keep their complete original style bytes; keyed current-URL/current-element errors fall back to the original builtin expression without palette or spacing changes. See docs/CUSTOM-ICON-DISPLAY-FALLBACK.md; later combined actual UI acceptance is pending.

CustomIconsDialog manager layout (2026-12-18, supersedes the earlier icon-field-row override): uses large 500px ModalShell with showClose={!busy}, full-width control-size search TextField with placeholder/aria-label, compact selection/file toolbar, responsive 72px-min thumbnail grid (36px preview/32px image, 2-line name, compact total reference summary, selected check badge), and a two-group footer (Export/Rename/Delete left, Close right). Roomy desktop bounds the grid to min(440px,52vh) with its own scrollbar; <=520px widths or <=760px heights drop the inner max/scrollbar so the ModalShell body is the single scroller, with display:contents toolbar wrapping and <=340px footer gap tightening. Rename stacks its label over a full-width field; Delete bounds its confirm list to 180px. Only existing semantic tokens/primitives are used; tiles keep role=checkbox/aria-label/title metadata and computed-column arrow/Home/End movement. See docs/CUSTOM-ICONS-MANAGER-LAYOUT.md; docs/CUSTOM-ICONS-COMPACT-LAYOUT.md is historical.

LastPassCsvSettingsDialog integrates source4ce92ae4 using the existing small scrollable ModalShell, Select/AppIcon/Button, semantic secondary font/text and wrapping metadata. Only10/6px stack spacing, min-width0 and Select className full width are added; no colors/tokens/chrome/extra modal body or global Page style changes. Parent keyed mounts own bool-only source choice and cancellation. See docs/LASTPASS-CSV-DECODE-DIALOG.md and docs/LASTPASS-XML-ENTITIES.md; actual EN/ZH/themes/narrow/short/large-font/keyboard acceptance remains delegated.

The final size/all-style renderer passes bounded semantic decoration, password/attachment isolation, default/hover/focus link and six actual compact UI configurations; see docs/FONT-SIZE-ALL-STYLES-BATCH-VERIFICATION.md. Its unique build contains the final named-family/Select repairs. Installed-font chooser/sample rendering remains a later batch.

Installed-font selection reuses shared control-size TextField/Button/Feedback and scrollable large ModalShell. Its48-row list wraps names, uses text-primary/hover-bg/selection-color/card-bg and existing settings size/radius tokens; parent actions and pagination wrap. Fixed selected-font samples use the quoted existing localFontFamilyCss only, with the caption retaining the UI font. No new theme token, resource URL or global font write is introduced. See docs/SYSTEM-FONT-FAMILY-LAYOUT.md; actual locale/theme/narrow/short-window acceptance is pending in the later catalog batch.

Bounded named-family actual UI acceptance covers6 theme/locale/width/input configurations and42 canonical PNGs, with long-input/Apply/short-window/footer manual review. Original REDs remain and only failed/affected or unexecuted continuations close them. Root rechecked264 ledger artifacts. New size/standard-password-attachment styles are outside this source freeze and await their next unique composed build/actual UI. See docs/LOCAL-FONT-FAMILIES-BATCH-VERIFICATION.md.

Display font decorations use canonical --font-standard-decoration, --font-password-decoration and --font-standard-link-decoration tokens; no existing synonyms exist. Standard rules target semantic text surfaces and exclude independent password/attachment owners, descendants and containing semantic ancestors to prevent propagated lines. Disabled password override follows standard; enabled uses its own explicit none/line value. Hover/focus links retain underline with strikeout; default/reset disables the standard decoration selector. No spacing/color/display type changes. See docs/DISPLAY-FONT-STYLES.md; actual combined acceptance is pending.

Select anchored popovers close only for real trigger-ancestor and viewport scroll, retaining portal/trigger/unrelated-control internal scrolling and exact capture cleanup. Compact metrics, portal placement and all other closures stay unchanged. See docs/SELECT-SCROLL-OWNER-REPAIR.md; affected actual touch/keyboard acceptance remains with the sole verifier.

Attachment underline/strikeout add only validated text-decoration-line on the existing plain-text pre; all four combinations match inspected AceFont.ToCss keywords. Existing row/Toggle markup and semantic preview chrome remain, with no CSS/token/color or fixed width. The shared font source-value guards add no visual markup. See docs/DATA-EDITOR-FONT-STYLES.md; three-theme/narrow/short-window and unchanged preview bytes await the next sole-verifier batch.

Font size units reuse existing typography tokens/settings primitives with no new CSS or semantic token. Standard pt sizes convert to CSS pixels before existing document/bootstrap base tokens; password/attachment explicit sizes emit validated numeric px/pt. Shared unit/size rows, TextField and Apply preserve compact layout; unit conversion uses1pt=4/3px with bounded integer pixel rounding. See docs/FONT-SIZE-UNITS.md and docs/FONT-SIZE-UNIT-LAYOUT.md; actual rendering remains queued.

Bounded history-icon acceptance is sealed in docs/ENTRY-HISTORY-ICONS-BATCH-VERIFICATION.md:1695 distinct frontend groups,1598 native library harness passes plus ACL2,29 scopes,six distinct actual UI scenes/four affected visibility continuations and40 canonical PNGs. The unique86-output build retains all final production bytes; original REDs remain and only affected/unexecuted continuation closes them. Root reviewed all219 ledger artifacts without size/hash drift and integrates complete repair f13eebac46449b5d24303de2879e26829004edbd, formatter3f4ff5f731836f32f4b49aedba8aa45ec516ce60 and report353e9e911f57cb1ec50236c9627bb9ccb49ad224 with cherry-pick -x. Local-font names/size units remain later separate batches. No broad TODO is checked.

FontFamilySettings uses the existing full-width TextField beneath the family row, existing settings-note help/warning, and one action Button row. It adds no fixed-width column, scoped CSS, inline style or semantic token. This extends shared compact typography controls; actual theme/320px/short-height and font-fallback acceptance is pending in the later combined batch. See docs/LOCAL-FONT-FAMILY-LAYOUT.md.

Template/multi/settings compact layout has twelve source-bound actual UI scenes and54 canonical PNGs, with six representative manual reviews of narrow/short and custom-theme geometry. Existing vertical scroll and long-name ellipsis retain content access; final production bytes match the sole checked build. See docs/ENTRY-TEMPLATE-BATCH-ICON-VERIFICATION.md. This is not evidence for later history or local-name font controls.

HistoryIconPreview retains its default nonshrinking 12px square for history version fields and admits an explicit 16px event row slot. Both image and builtin glyph share that size; failed current images fall back without row shift. HistoryEventsDialog keeps its complete 16px grid, typography, gaps and wrappers; only the replaced raw image rule is removed. No color or semantic token changes. See docs/HISTORY-EVENT-ICON-PREVIEW.md; actual layout acceptance remains delegated.

Named local families extend the existing font tokens without new CSS or tokens. utils/local-font-family escapes backslashes/quotes and quotes the entire name before system-ui/sans-serif fallback, so punctuation never supplies declarations or font URLs. Attachment preview passes both preset and customFamily to the same resolver. The shared FontFamilySettings control reuses existing settings rows, Select, TextField, Feedback and action Button; compact rendered/theme/narrow acceptance belongs to the later sole-verifier batch. See docs/LOCAL-FONT-FAMILY-SETTINGS.md.

History custom-icon preview reuses a 12px nonshrinking image/AppIcon slot with object-fit:contain, preserving the complete existing HistoryVersionDialog/EntryDetail style blocks. Bilingual custom/fallback labels keep existing 6px gaps, 30px row minimum, ellipsis and swap actions; UUID remains inspectable in title without a wider row. No theme token, colour alias or density change. See docs/HISTORY-CUSTOM-ICON-VIEW.md and docs/HISTORY-ICON-PREVIEW-LAYOUT.md; actual narrow/theme acceptance is pending.

GroupPicker keyboard ownership follows the existing Select trigger/listbox pattern: owned Escape closes only the picker and restores trigger focus; button Enter retains native click and outer ModalShell Tab remains active. The complete GroupPicker CSS, tokens and compact metrics are unchanged. See docs/GROUP-PICKER-KEYBOARD-OWNERSHIP-REPAIR.md; seven prepared groups and affected actual UI acceptance remain with the sole verifier.

Compact settings controls integrate sourcebf8a20a681f44f615632f0c6a81f1f0efbf181cc with cherry-pick -x. Database profile rows/footer wrap complete actions, names keep ellipsis with120px preferred width; Keyboard explicit cards/headings/binding groups/chips wrap and bound long chords while retaining26/30px chrome. The complete scripts/markup and all semantic tokens stay identical; no extra scroller/sharedstyle. Six actual SettingsDialog/theme/locale/320px/721px/short/font/control scenarios are prepared for the next composed batch. See docs/SETTINGS-COMPACT-CONTROL-LAYOUT.md.

The ordinary multi-editor now shares its existing action Button/keyed EntryIconDialog with single editing; actual selected target count is passed and a touched builtin reuses the existing selected class. Original33 representative inline choices, glyph sizes, complete CSS and modal chrome are unchanged; shared picker contains the deduplicated numbered built-in choices (one per distinct glyph). No new token, CSS spelling, spacing or management entrance. Theme/locale/320px/short/keyboard execution remains in the next composed batch. See docs/ENTRY-BATCH-EDITOR-CUSTOM-ICONS.md.

Ordinary entry-editor database icon selection reuses the existing action Button and keyed EntryIconDialog grid/default/modal chrome. The original33 representative built-in editor choices, 16px glyphs, original-custom shortcut and entire editor style block remain byte-identical. Selected custom UUID supplies the header preview; underlying panels/tabs/actions are inert or disabled during the nested picker. No new CSS/token/spacing hierarchy is introduced. Static theme/source gate only; desktop/320px, short-height, themes/locales and keyboard rendered acceptance are delegated in the next assembled batch. See docs/ENTRY-EDITOR-CUSTOM-ICONS.md.

Compact entry-editor icon action (later): the shared chooser Button now renders as the trailing `.icon-library-slot` child of the same `.icon-grid`, after `{#each KEEPASS_ICON_CHOICES}`. `--icon-library-span` spans the unfilled final-row columns (3 default; 2 when the existing custom-icon shortcut adds the 34th option; `icon-library-slot--compact` applies 4px inline padding instead of 6px), keeping the button flush with the grid right edge on the icon row. At viewport width≤520px the slot moves to its own final grid row right-aligned while the grid switches to `repeat(9, minmax(0, 1fr))` and `.icon-option` gets `min-width: 0` so the existing nine columns shrink inside the narrow modal without overflow. The shared action Button keeps its 30px row height, normal wrap and at most two lines; existing semantic tokens, radii, glyphs and picker guards/hierarchy are unchanged. No new theme token, color or parallel CSS spelling. Production-preview browser verification covered 34 scenes (Chinese dark/light, English dark, new entry and custom-icon edit, widths1264→320): zero overflow/clipping/collisions/off-grid edges, icon→chooser Tab order, and real-click picker open plus Escape close. See docs/ENTRY-EDITOR-CUSTOM-ICONS.md.

GroupPicker custom images follow GroupNode precedence and object-fit:contain/flex-shrink:0. Existing breadcrumb13px and child14px slots use width/height attributes; no new semantic token, color, density, panel dimension or group browsing layout is introduced. See docs/GROUP-PICKER-CUSTOM-ICONS.md; later actual theme/narrow acceptance remains delegated.

Columns short-height focus repair reuses the nearest modal body and its existing8px focus space, revealing the focused button when a complete row cannot fit. Component/shared Modal CSS, metrics and outer fallback scrolling remain unchanged. Initial footer observations were reachable by real wheel/keyboard; the distinct v11 focused-control RED has a source repair pending affected acceptance. The previous single build excludes this newer helper; next combined detail/toolbar build covers final production. See docs/ENTRY-COLUMNS-SHORT-HEIGHT-REPAIR.md.

The toolbar visibility theme gate retains the original AppToolbar CSS/metrics/tokens and frameless header. showToolbar=false folds business actions in full and both legacy modes, suppresses their dividers, retains More/search/nav/allowed window controls, and restores pin/order choices on show. More carries all previously pinned actions plus source-authorized New entry/Save; the View checkbox precedes Show detail pane and Detail pane position. Settings adds one existing SettingToggleCard/grid without custom CSS. See docs/TOOLBAR-VISIBILITY.md; actual rendered acceptance remains delegated.

View → Show detail pane is the sole direct detail-visibility menu leaf between Show toolbar and Detail pane position; its static label and check/eye state follow saved showDetailOnSelect, including temporary collapse. It remains reachable for every toolbar pin choice. The theme gate reuses unchanged ContextMenu rows, cascade/focus/scroll and icons with no CSS/token/metric change. Five menu plus six Page/client groups are prepared; actual locales/themes/narrow/keyboard acceptance remains delegated. See docs/DETAIL-VISIBILITY-VIEW-MENU.md.

View Sorting reuses existing ContextMenu cascade/check/grid/sliders chrome, localized table labels and the shared menu scroller. Only current visible sortable metadata supplies field leaves, followed by compact Ascending/Descending; no Page/component CSS, markup, token or control metric changes. Actual keyboard/touch/theme/narrow ordering joins the next Columns/Sorting batch. See docs/ENTRY-SORT-MENU.md.

Detail layout repair uses the viewport720px breakpoint for resizing admission while measured content still constrains geometry. EntryDetail outer scroll keeps complete chrome/fields/notes reachable at short heights, with natural field/body heights and wrapping tabs; existing semantic tokens/control sizing/notes behavior are preserved. Original721 keyboard and field-height RED evidence remains. See docs/DETAIL-VIEWPORT-BREAKPOINT-REPAIR.md and docs/ENTRY-DETAIL-CONTENT-SCROLL-REPAIR.md; affected actual acceptance is delegated.

EntryDetail compact containment also wraps the title/header actions and attachment/history action groups at fitted widths. Existing 26px header and 24px row controls remain nonshrinking; attachment/history rows keep 32px/36px minimums with natural heights and shrinkable 4em text columns. Long custom labels/hints and empty-state text can break within the pane; field values/titles/paths/filenames retain ellipsis. Inline edits keep their 24px minimum with natural height for configured password fonts. The complete pane remains the scroll owner and notes keep their 140px minimum/internal long-text scrolling. Only scoped CSS changes; script/markup and semantic-token sequence retain bytes. See docs/ENTRY-DETAIL-COMPACT-CONTAINMENT.md; fitted right/bottom/mobile, short-height, large-font, locale/theme and keyboard acceptance joins the later assembled batch on the sole verifier.

Configure Columns uses the existing View ContextMenu leaf and large scrollable ModalShell with shared Toggle/TextField/Button/AppIcon controls. At most100 rows mount; ID/name wrap and <=480px names occupy their own row. Full global order/validation and complete pagination persist behind search. Semantic text/border/font tokens and compact control metrics are reused; Page style bytes remain unchanged. Actual theme/locale/narrow/short-height/font/paging/focus acceptance is delegated after frozen detail/topmost. See docs/ENTRY-COLUMNS-DIALOG-LAYOUT.md.

Main-window topmost menu reuses the existing compact ContextMenu, check/eye icons and settings.alwaysOnTop labels. Page markup/CSS and shared styles retain their bytes; no token, toolbar button, spacing or settings control is added. Dark/light/EN/ZH/narrow/short-window interaction joins the next sole-verifier layout batch; see docs/WINDOW-VIEW-MENU.md.

Detail placement menu adds one compact existing View cascade with two checked leaves, sharing general.detailPanePosition/Right/Bottom labels and unchanged ContextMenu tokens/metrics. No toolbar button, panel, CSS or theme token is added by this overlay; actual keyboard/touch/narrow acceptance joins the next sole-verifier layout batch.

Detail placement development reuses existing group/detail widths, semantic panel borders/backgrounds and shared setting-card/RadioGroup chrome. The new --detail-height is a geometry variable. Desktop details occupy a real right grid track or a bottom row; group tree spans both bottom rows. The toolbar and tabs share one header grid item, keeping the main row bounded with multiple databases. Existing10px separator switches orientation/cursor and exposes keyboard/ARIA bounds; <=720px retains full detail overlay and group drawer. Display fitting reserves list space without persisting geometry clamps. No theme-color alias or new spacing system is introduced; actual theme/narrow/short-height evidence is pending. See docs/DETAIL-PANEL-LAYOUT.md.

HistoryEventsDialog reuses scrollable ModalShell, semantic theme tokens, Button and AppIcon. A compact day/time/current-entry/group row keeps full names-only changes wrapping at narrow widths; 100-event pagination bounds mounted rows without truncating the result. Unique entryId:ordinal keys preserve repeated timestamps. Actual dark/light/narrow/short-window evidence belongs to the next assembled gate; see docs/HISTORY-EVENTS-LAYOUT.md.

Bounded entry274–286 acceptance is sealed in docs/ENTRY-BATCH-274-286-VERIFICATION.md:1455 distinct frontend,1520 fully exercised non-live native plus8 explicit live opt-outs and3 ignored,ACL2,complete command18,actual UI20scenes/74PNG. Original fullverify RED and the one pre-ABA/pre-touch build remain retained; all original failures and affected continuation closures are preserved. Next fixed287–307 build covers the final composition with ABA/touch and readable narrow grid. No broad TODO is checked;308+ remains a separate development/acceptance batch. Headless Chrome and bounded officialmethod vectors do not prove full native/.NET/SprEngine/provider/OS/client/process parity.

> Bounded231–239 acceptance (2026-12-03): names-only custom catalogs/captured
> entry drafts, eight literal symbols, native/guide CLEARFIELD, compact sequence
> rows, shared Select navigation and two modern PICKCHARS guide examples are
> covered in `docs/GROUP-AUTOTYPE-231-239-VERIFICATION.md`. The original sole
> full verify remains RED;29 canonical stages have composed PASS with only
> failed/affected or unexecuted continuations. One product build,1265 accepted
> frontend cases,1494 native cases plus ACL2,42 replay plus other-platform1,
> and24 actual UI cases/96 PNGs are recorded. Three synthetic artifact emitters
> remain ignored; real WebView/IME/input/client parity and broad TODOs stay open.

Group-name-sorting249 development adds one existing ContextMenu cascade with two fixed direct/recursive leaves to ordinary group and root menus, using existing icons/chrome and once-per-root availability. Root properties/read-only exceptions and dangerous top-level authorization remain separate. Both group style blocks retain their previous bytes; no CSS/token/control/dialog/setting is added. Shared keyboard/viewport/focus/long-press patterns remain. See docs/GROUP-NAME-SORTING-LAYOUT.md; actual-component themes/locales/320px/short-window acceptance remains pending.

Group-duplication247 development reuses the existing small scrollable ModalShell, EntryDuplicationOptions rows/toggles, shared Button footer and context-menu copy icon. The new dialog adds no CSS or tokens and both group component style blocks retain their previous bytes. One ordinary top-level Duplicate group leaf follows Rename; no root/bin row or new nesting is added. Long names/counts use existing wrapping/scrolling and keyboard/focus primitives. Actual-component themes/locales/320px/short-window acceptance queues in the later batch; see docs/GROUP-DUPLICATION-LAYOUT.md.

Group-rearrange243 theme gate (development, unverified): GroupNode adds one existing ContextMenu cascade with four fixed leaves, shared menu chrome/keyboard/access keys/viewport bounds and existing icons. Both GroupNode/GroupTree style blocks remain unchanged; no token/control metric is introduced. See docs/GROUP-REARRANGE-MENU-LAYOUT.md.

Bounded group/Auto-Type 210–230 composite acceptance is complete; see
`docs/GROUP-AUTOTYPE-VERIFICATION.md` for exact frozen sources, retained failures
and supporting-byte reuse. The sole full verify stays RED and the only product
build passes. Coverage is 1,243 distinct frontend cases, 1,483 fully exercised
non-provider native cases plus ACL2, command18, replay40 plus other-platform1
and 24 actual-component scenes/96 PNGs. No broad TODO is checked. Later 231+
is separate; native WebView/OS/IME/input/providers/full-client limits remain open.

Auto-Type241 theme gate (development, unverified): field transformation source/mode selectors reuse the237 shrinking two-column grid, shared Select, complete settings-note and compact preview/Insert row. Existing480px DOM-order stacking remains; no CSS/theme token/control metric is added. See docs/AUTO-TYPE-TRANSFORM-GUIDE-LAYOUT.md.

Auto-Type239 theme gate (development, unverified): Character selection reuses category/token Select, compact readonly preview/Insert and settings-note. No CSS/theme token/metric added;237 wrapper grids and480px stacking remain. See docs/AUTO-TYPE-CHARACTER-SELECTION-GUIDE.md.

Select-navigation238 theme/layout gate (development, unverified): shared Select preserves its existing chrome/tokens/metrics and adds only option flex-shrink0, retaining28px targets in long capped lists. Keyboard reveal changes only portal scrollTop, keeping modal/settings scroll stable. See docs/SELECT-KEYBOARD-NAVIGATION.md; rendered acceptance is delegated.

Sequence-layout237 development (unverified) supersedes the225/230/233 dedicated full-width preview/action-row arrangement. Shared guide now uses shrinking modifier/count and preview/Insert rows, timed1:2:auto tracks, complete full-width notes and480px DOM-order stacking. Existing theme/control metrics remain. See docs/AUTO-TYPE-SEQUENCE-COMPACT-LAYOUT.md.

Auto-Type233 theme gate (development, unverified): conditional custom-field insertion reuses existing category/token Select, full-row readonly TextField and one settings-note. It adds no CSS, theme token or metric;480px stacking/ModalShell scroll/footer remain. See docs/AUTO-TYPE-SEQUENCE-CUSTOM-FIELDS-LAYOUT.md; visual acceptance is delegated.

Auto-Type232 theme gate (development, unverified): EntryEditorDialog passes only names metadata to its existing keyed shared sequence guide. No CSS, token, metric or outer-dialog markup hierarchy changes. Conditional selector layout is delegated to233; see docs/AUTO-TYPE-SEQUENCE-CUSTOM-FIELDS.md.

Auto-Type230 theme gate (development, unverified): Ctrl/Alt/Shift reuse the existing compact multiple RadioGroup and settings-label/note primitives. No CSS, theme tokens or control metrics are introduced; existing wrapping and480px stacking remain. Narrow/large-text/theme/keyboard acceptance is delegated; see docs/AUTO-TYPE-SEQUENCE-MODIFIER-LAYOUT.md.

Bounded197–209 plus reviewed216 acceptance is complete; see
`docs/GROUP-PROPERTIES-VERIFICATION.md` for frozen sources, retained failures and
supporting-byte reuse. Coverage is1211 distinct frontend cases,1461 fully exercised
non-provider native cases plus ACL2, complete command16 and28 actual-component
scenes/88 PNGs with four manual inspections. All29 canonical stages have composed
passing evidence; the sole full verify remains RED. No broad TODO is checked.
Native WebView/OS/IME/input/providers/full-client and whole-process limits remain
open. Earlier development notes below are historical;210–215 and217+ are separate.

No visual redesign or theme token is added by verification; implementation markup/CSS is only formatted. Current frozen actual Layout/dialog images prove bounded compact appearance and configured-font label containment.

Auto-Type226 theme gate (development, unverified): grouped value placeholders
reuse the existing category/token Select controls and full-width shared literal
preview. ParameterKind determines optional numeric controls; OTP adds one shared
note. No CSS/token/metric change; the480px stacking remains. See
docs/AUTO-TYPE-SEQUENCE-VALUE-CATALOG.md; visual acceptance is delegated.

Auto-Type225 theme gate (development, unverified): insertion parameters and a
readonly literal preview use shared compact TextFields in the existing two-column
minmax0 grid, with10px/6px gaps and single-column stacking below480px. Fields
without parameters use a full-width preview; notes/errors/actions wrap. No theme
token/primitive/control metric changes. See
docs/AUTO-TYPE-SEQUENCE-PARAMETER-LAYOUT.md; rendered acceptance is delegated.

Auto-Type222 theme gate (development, unverified): entry Auto-Type adds shared
action Buttons/edit glyphs for default and association sequences. Default actions
wrap with6px spacing; the existing two shrinking association fields retain their
row and named remove action. Underlying tabs/Auto-Type controls become inert
during nesting. No theme token/primitive change; see
docs/AUTO-TYPE-SEQUENCE-EDITOR.md. Combined visual acceptance is delegated.

Auto-Type220 theme gate (development, unverified): one shared textarea and one
active panel contain sequence editing. Existing RadioGroup/Select/TextField/
Button/large scrollable ModalShell own all control and modal chrome. Component
minmax0 grids use10px/6px spacing and stack selectors below480px; action rows
wrap whole controls. No theme token, typography or primitive change. See
docs/AUTO-TYPE-SEQUENCE-LAYOUT.md; five-theme/locale/narrow/focus acceptance is delegated.

Auto-Type221 theme gate (development, unverified): native group properties add
one existing action Button/edit glyph in the Auto-Type section. Existing wrapping
property-actions and full-width sequence fields retain their metrics. The main
body becomes inert during icon/sequence nesting; the shared nested modal handles
its own focus/Escape/scrolling. No token or primitive change. Combined appearance
acceptance is delegated; see docs/AUTO-TYPE-SEQUENCE-EDITOR.md.

Group-properties215 theme gate (development, unverified): inherited tags use the
existing compact section RadioGroup, General action Button, portaled Select,
readonly TextField and settings-label/note. Viewer-owned full-width minmax0 fields
reuse10px/6px spacing and wrapping actions; no token/metric/glyph addition.
Only the selected full tag is displayed, avoiding thousands of inline fields.
Themes/locales/320px/large-text/focus acceptance remains delegated;
see docs/GROUP-INHERITED-TAGS.md.

Modal-shell213 layout gate (development, unverified): scrollable body owns normal
overflow with natural nonshrinking header/actions and existing outer fallback.
Existing8px reveal padding/-8px margins preserve content coordinates/focus rings;
46px minimum derives from30px control plus16px padding. Thin scrollbars reuse
--scrollbar-color. data-modal-scroll-region marks only the actual body, and
EntryIconDialog reveals its nearest marked region. Non-scrollable layout and
focus/Escape scripts remain. Actual short-window/theme/nested/focus acceptance
is delegated; see docs/MODAL-SHELL-LAYOUT.md.

Group-properties212 theme gate (development, unverified): canonical UUID remains
in its existing row; uppercase Hex and Base64 share one full-width readonly mono
TextField with two lines. Existing property-field/label/spacing is reused; no
CSS/token/metric addition. Actual themes/locales/320px/large-text/selection
acceptance remains delegated; see docs/GROUP-PROPERTIES.md.

Group-properties211 theme gate (development, unverified): readonly mode reuses
shared TextField readonly selection, disabled RadioGroup/Button, section controls
and settings-note. Close replaces Cancel/Save; metadata selection/pages stay
available. Native recycled groups reuse existing property menu rows/glyphs.
No CSS/token/metric is added. Theme/locale/narrow/focus acceptance is delegated;
see docs/GROUP-PROPERTIES.md.

Settings-subnav210 layout gate (development, unverified): secondary navigation
stays one bounded horizontally scrolling row at every width; natural button
widths and nowrap labels retain existing2px gaps/4px10px padding. Thin scrollbar
uses --scrollbar-color; focus uses existing inset-2px offset. No new theme token
or control metric. Actual themes/locales/large-text/narrow/focus acceptance queues
after197–209; see docs/SETTINGS-SUBNAV-LAYOUT.md.

Icon-picker209 layout gate (development, unverified): existing44px columns also
budget the current30px icon/gap/padding/border overhead plus2ch builtin/3ch custom
labels using the secondary-font token and tabular numbers.16px images do not
shrink. Guarded keyboard focus reveals only in the nearest scrollable modal,
using existing8px focus padding. No new token/control metric. Actual themes/
locales/320px/large-text/short-view checks queue; see docs/ICON-PICKER-LAYOUT.md.

Group-properties208 theme gate (development, unverified): Custom Data reuses the
shared section RadioGroup and full-width207 fields.32-row keyed lists use its
own checkbox-row chrome modeled on the former manager rows,4/6/2px gaps,14px
check/plus, semantic border/input/hover/selection/text/radius tokens. Actions
wrap; readonly key/value/UTC fields use TextField. No new token/metric/glyph.
Actual themes/locales/320px/short-view/keyboard checks are delegated; see
docs/GROUP-PROPERTIES.md.

Group-properties207 layout gate (development, unverified): the property editor
uses full-width long fields and component-owned1:2 short label/control tracks,
stacked at the existing480px breakpoint. Existing10px/6px gaps, shared labels,
notes and large ModalShell retain control chrome and theme tokens. minmax0,
min-width0 and wrapping contain long metadata. Scroll/footer/focus/theme/locale/
320px checks queue to the sole verifier; see docs/GROUP-PROPERTIES-LAYOUT.md.

Group-properties205 theme gate (development, unverified): General icon action
uses existing action Button,16px group glyph/PNG and settings-label/note. Nested
EntryIconDialog retains its deduplicated built-in/custom keyboard grids and shared
ModalShell/Button/focus/Escape. No CSS/token/metric/glyph addition; actual theme/
locale/320px/nested focus evidence is delegated. See docs/GROUP-PROPERTIES.md.

Group-properties203 theme gate (development, unverified): shared compact
RadioGroup switches General/Auto-Type; parent-state labels, sequence source and
readonly/literal multiline TextField reuse settings-row/label/note and existing
ModalShell/Button. Root Auto-Type adds an existing keyboard glyph/MenuItem.
No CSS/token/glyph/metric addition; actual themes/locales/320px/keyboard evidence
is delegated. See docs/GROUP-PROPERTIES.md.

Group-properties201 theme gate (development, unverified): normal/root menu entry
uses ContextMenu/MenuItem. Loading and the keyed editor compose existing medium
ModalShell, TextField/RadioGroup/Button and settings-row/label/note/warn, with no
CSS/token/glyph/metric addition. Actual themes/locale/320px/keyboard evidence is
delegated; see docs/GROUP-PROPERTIES.md.

Group-menu199 theme gate (development, unverified): root/ordinary rows reuse the
shared long-press tracker and existing menus/rectangles. Taps/chevrons/scrolling
retain existing chrome; no CSS/token/glyph/metric change. See
docs/GROUP-MENU-LONG-PRESS.md; actual theme/locale/320px evidence is delegated.

Group-menu198 theme gate (development, unverified): GroupNode retains all rows
and uses shared ContextMenu/MenuItem disabled styling. Keyboard/zero-coordinate
placement uses the existing row rectangle. No CSS/token/glyph/metric change;
see docs/GROUP-MENU-OWNERSHIP.md. Rendered/runtime evidence is delegated.

Root-group197 theme gate (development, unverified): the existing All entries row
adds shared ContextMenu/MenuItem and group-picker dispatch. Explicit root icons
reuse group glyphs/custom images in its13px slot; absent override retains grid.
No CSS/token/layout/glyph addition; theme/locale/320px and keyboard evidence is
queued for the sole verifier. See docs/ROOT-GROUP-ICON-SELECTION.md.

Icon-management183–196 bounded composite acceptance is complete; see
`docs/ICON-MANAGEMENT-VERIFICATION.md` for frozen sources, retained original
failures and reviewed supporting-byte reuse. Coverage is1175 distinct frontend
cases,1451 fully exercised non-provider native cases plus ACL2,56 specialized
KeePass cases,11 complete icon-command groups and24 actual-component/Page
scenes/148 PNGs with four manual inspections. Full pinned official method/library
bodies execute69 enum/11 rename/4 depth65 deletion/2 import/partial import/9
filename vectors (4 filename agreements/5 explicit differences). All29 canonical
stages have composed passing evidence; the only full verify remains RED. No
broad TODO is checked. Real native WebView/OS/IME/input/provider/SAF/system picker,
full .NET/GDI+/client parity and whole-process/arbitrary-depth limits remain open.
Earlier development notes below are historical;197 onward is a separate batch.

Custom-previews193 theme gate (development, unverified): readonly preview loading
and partial counts reuse settings-note/warn/status, existing image grids and shared
ModalShell/Button. No CSS/token/metric/glyph; actual themes/locale/320px evidence
remains delegated. See docs/CUSTOM-ICON-PREVIEWS.md.

Group-icons191 theme gate (development, unverified): group picker composes the
existing EntryIconDialog radio grids, ModalShell/Button and settings chrome.
Optional group title/reset/busy behavior adds no CSS/token/metric/glyph. Shared
footer repair is separately owned; four-button/themes/locale/320px evidence remains
for the sole batch verifier. See docs/GROUP-ICON-SELECTION.md.

Custom-icons188 theme gate (development, unverified): file controls use existing
Button and wrapping icon-actions in the modal footer; processing, file behavior
and mobile selection hints reuse settings-note, with Feedback for partial output.
No CSS, token, dimension or glyph is introduced. Actual themes/locale/320px/keyboard
evidence remains delegated; see docs/CUSTOM-ICON-FILES.md.

Custom-icons185 theme gate (development, unverified): manager composes existing
ModalShell/Button/TextField/Feedback and settings row/label/note/warn. Compact
list uses4px gaps,16px images and canonical border/input/hover/selection/text/
font-mono/radius tokens. Names/UUIDs wrap; action groups wrap within the shared
scrollable medium modal. No parallel token or new primitive. Actual themes/
locale/320px/keyboard evidence is delegated; see docs/CUSTOM-ICON-MANAGEMENT.md.

Bounded 166–182 composite acceptance is complete; see
`docs/TAG-QUICK-EDIT-VERIFICATION.md` for frozen sources, original failures and
reviewed dependency closures. The gate covers 1,158 distinct frontend cases,
1,443 fully exercised non-provider native cases plus ACL2, eight complete-command
cases, 47 specialized KeePass cases, 13 direct official comparisons and 27 actual
official policy vectors. Actual-component coverage is 20 scenes/140 PNGs with four
manual inspections across five themes, two locales and 1280/320px. All 28
canonical stages have composed passing evidence; the only full verify stays red.
No broad TODO is checked. Earlier 153–165 acceptance remains historical; later
183–194 is excluded. Native WebView/OS/IME/input/providers/system picker, full
.NET/WinForms culture, whole-process memory/CPU/queue and nested-history icon-path
indexing remain open.

Entry-icon182 theme gate (development, unverified): EntryIconDialog uses shared
medium/scrollable ModalShell, Button and settings-label/note/warn. Numbered
deduplicated built-in choices use existing entry-editor30px cells,16px images,
border/input/selection tokens and settings radius;44px minimum grid columns
adapt to narrow widths.
Each radio grid has one Tab stop and guarded arrow focus. No parallel token or
new glyph is introduced. Actual themes/locale/320px evidence remains delegated;
see docs/ENTRY-QUICK-EDIT.md.

Entry-color180 theme gate (development, unverified): EntryColorDialog uses
small/scrollable ModalShell, TextField control/type=color and hex/invalid/mono,
Button and settings-row/label/note/warn. RGB values are entry data, not theme
tokens; no CSS/font/dimension is introduced. Actual themes/locale/320px/native
picker evidence remains delegated. See docs/ENTRY-QUICK-EDIT.md.

Entry-color179 theme gate (development, unverified): the background menu uses
existing palette icon/MenuItem/separators. Official RGB constants are entry
data, not UI theme tokens; no CSS/font/dimension or parallel token is added.
Actual themes/locale/narrow evidence remains delegated; see docs/ENTRY-QUICK-EDIT.md.

Entry-expiry177 theme gate (development, unverified): Quick Edit uses shared
nested MenuItem rows with existing clock/edit icons and viewport/access keys.
No CSS/token/font/dimension is introduced; actual locale/theme/narrow/keyboard
evidence is delegated. See docs/ENTRY-QUICK-EDIT.md.

Entry-tags175 theme gate (development, unverified): EntryTagDialog composes
existing small/scrollable ModalShell, TextField invalid ring, Button and
settings-row/label/note/warn markup. No CSS/token/font/dimension is introduced;
bilingual themes/320px/keyboard evidence remains delegated. See docs/ENTRY-TAG-MENU.md.

Entry-tags174 theme gate (development, unverified): nested MenuItem rows reuse
existing filter/plus icons, separators, viewport/wrapping and access-key behavior.
No CSS/token/font/dimension or new primitive; actual locale/theme/narrow/focus
evidence remains delegated. See docs/ENTRY-TAG-MENU.md.

Old-history171 theme gate (development, unverified): maintenance uses existing
ModalShell/Feedback/Button/TextField control and settings-row/label/note/warn
markup. Numeric field and long localized consent/results reuse established
theme tokens and metrics; no CSS/token/font/dimension is introduced. Actual
bilingual theme/narrow/keyboard evidence is delegated. See docs/OLD-HISTORY-MAINTENANCE.md.

Tag-view168 theme gate (development, unverified): recursive MenuItem rows and
separator, the existing toolbar search/clear controls and status-group-filter
text carry the exact-tag view. Existing filter icon and semantic tokens/metrics
are reused; no CSS, font, dimension or alternative primitive is introduced.
Actual bilingual themes/narrow/focus evidence is delegated; see docs/TAG-FIND-MENU.md.

Search/tag/menu153–165 theme gate is exercised in40 actual-component scenes
across5 themes,2 locales,1280/320 widths and synthetic native/browser selectors.
All160 PNGs are retained;4 were visually inspected. Menu mnemonic underlines
preserve literal full labels and accessibility names; exact-tag notes and repair
consent/result counts reuse existing shared controls without new tokens/metrics.
Horizontal containment and keyboard/refusal/cancel controls pass in headless
Chrome. Native WebView/OS/IME rendering remains open. See
docs/SEARCH-TAG-MENU-VERIFICATION.md; historical139–152 records stay separate.

Search/menu/regex139–152 bounded composite verification is complete; see
docs/SEARCH-MENU-REGEX-VERIFICATION.md for frozen sources and retained failures.
Coverage is1096 frontend tests,1423 fully exercised non-provider native tests,
ACL2, command11, replay30 and40 actual-component scenes/120 PNGs. All28 final
gate stages have passing current/source-matched evidence; the single original
full verify remains red. Replacement40 retains35 agreements/5 differences;
public search68 retains57/11. Native WebView/OS/IME/provider/input, full .NET/
SprEngine and nested-history depth65 remain open. No broad TODO is checked;
later153–165 is separate. Earlier130–138 records remain historical.

The139–152 visual gate preserves RadioGroup/Button/MenuItem chrome, semantic
surface/border/scrollbar tokens, compact separators and viewport clamps.
Recursive optics remain pointer-inert decoration while submenu-content scrolls,
preserving deeper fixed positioning. The focus repair adds no CSS. Forty mounted
scenes/five themes/two locales/1280-320px pass; narrow PNG inspection confirms
wrapping and focus without horizontal overflow or reported ResizeObserver loops.
Tall dialogs scroll; native WebView remains open.

Native advanced-search130–138 bounded composite verification is complete; see
docs/NATIVE-ADVANCED-SEARCH-VERIFICATION.md for frozen source, retained failures
and dependency-closure reuse. Coverage is1077 distinct frontend tests,1416 fully
exercised non-provider native tests, ACL2, seven complete command groups and24
actual-component scenes. One full verify remains red;28 final stages have passing
current/source-matched evidence. Original68 public official vectors retain57
agreements/11 differences; full native/.NET/SprEngine and platform parity remain
open. The History factory flattens nested bodies, so nested-history depth65 was
not exercised. No broad TODO is checked. Earlier130–138 notes below describe
this bounded implementation, not later139–150 development.

Search-profile138 verified bounded implementation: dialog/menu sort display copies
through one locale-aware numeric comparator; persisted order and exact-name
identity remain independent. Shared MenuItem labels wrap long unbroken names
inside the existing viewport constraints, adding no token or dimension. See
docs/SEARCH-PROFILE-PRESENTATION.md; actual narrow/theme regression passes in the130–138 composite.
Advanced-search133–135 verified bounded implementation: keyword/tag conditions enforce
4096 UTF-16 units and NUL refusal; terms retain128. Invalid JS regex refuses even
under Exclude. The dialog explains failures and disables/guards Apply without
writing options or replacing the current filter. Native has its separate bounded
engine gate; public JS regex has no new CPU deadline. Existing note/warn/Button
primitives add no CSS/token. See docs/ADVANCED-SEARCH-INPUT-VALIDATION.md; this batch
is sealed independently of the historical103–129 inverted-regex-failure oracle.

Native advanced-search130–132 theme gate (bounded composite verified): Password
scope and history/reference toggles reuse the existing compact RadioGroup,
wrapping toggles, settings-note and disabled footer Button. No CSS/token/font or
metric is added. Native-aware all selection has eleven concrete scopes; browser
public selection retains ten. See docs/NATIVE-ADVANCED-SEARCH.md.

Advanced-search103–129 bounded composite verification is complete; see
docs/ADVANCED-SEARCH-VERIFICATION.md for frozen source and retained failures.
1061 distinct frontend tests,1405 fully exercised non-provider native tests,
24 actual-component scenes and68 official search cases (57 agree/11 differences)
are covered. All13 worker guards pass in the ordinary parallel suite; production
CPU/queue behavior is unproved. One full verify remains red;27 final stages have
source-matched success evidence. Tag delimiter/trim round-trip, hidden-value/full
.NET/SprEngine and native WebView/platform limits remain open. No broad TODO is
checked. Earlier103–129 preparation notes describe the now-exercised scope.

Search127–129 theme gate: all/default/none draft actions reuse shared field Buttons
in the existing wrapping toggles container. Bilingual boundary notes reuse
settings-note; no CSS, metric, palette, font or token is added. Actual appearance
has bounded composite evidence. See docs/ADVANCED-SEARCH-VALUE-BOUNDARIES.md.

Advanced-search124–126 verification (bounded composite verified): fieldNames searches independent
present standard/visible custom names. Native stringFieldNames metadata is sorted
and authoritative even when empty; projection reads keys only and retains value
masking. TS/Rust finite scopes and shared compact UI carry the new code. Internal
reserved/empty custom names remain excluded. See docs/ADVANCED-SEARCH-FIELD-NAMES.md;
this source is included in the sealed103–129 composite.

Advanced-search121–123 verification (bounded composite verified): false-default matchAllTerms
adds bounded quoted/negative AND terms over public scopes; regex keeps the whole
pattern. TS/Rust last-used/named contracts and actual dialog draft actions carry
the flag, without automatic keyword/tag persistence. Parser uses four official
ASCII separators and quote grouping;4096 UTF-16 units/128 terms/NUL refusal are
explicit limits. No CSS/token is added. See docs/ADVANCED-SEARCH-TERMS.md;
this work is included in the sealed103–129 composite.

Advanced-search118–120 verification (bounded composite verified): optional finite fields arrays
combine public scopes with OR then one inversion. TS/Rust preserve legacy absent
selection and explicit empty arrays. Prepared needsGroupPath controls lazy path
construction; shared RadioGroup optional checkbox mode reuses all existing CSS.
Remembered options still omit keyword/tag text. Apply/Cancel/Load/Reset and
actual keyboard/config/legacy checks have bounded composite evidence. See
docs/ADVANCED-SEARCH-FIELD-SELECTION.md; full official search remains open.

Advanced-search115–117 theme gate (bounded composite verified): two bilingual
field choices reuse AdvancedSearchDialog's wrapping RadioGroup. No CSS, metric,
theme token, font or separate primitive is added. Actual themes/locale/narrow
component checks have bounded composite evidence; see docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search112 UUID scope verification (bounded composite verified): an explicit UUID radio
scope searches the public entry identity, including its original form and a
validated32-hex uppercase form (KeePass ToHexString), preserving regex anchors.
All-fields default and candidate group policy remain unchanged. TS/Rust named
query and last-used field whitelists accept uuid; no secret fetch or new IPC.
Actual scope/config/matching evidence is recorded; see docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search109 group admission verification (bounded composite verified): false-default
ignoreGroupSearching inversely maps KeePass RespectEntrySearchingDisabled.
Only an explicitly applied advanced query can include search-disabled groups
within the already selected subtree; ordinary browsing, Quick Find, Auto-Type,
recycle-bin scope and group settings remain unchanged. TS/Rust named queries,
finite last-used options and actual shared dialog controls carry the switch.
Combined inheritance/component evidence is recorded; see docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search107 expiration verification (bounded composite verified): excludeExpired is a
false-default current/named query and last-used option, independent of Quick
Find. Prepared filtering captures one current instant, uses a valid expires
value with <= boundary and otherwise the legacy snapshot flag; onlyExpired
shares that predicate. UI activation of either expiration mode clears the
other, while forged contradictory queries match nothing. Existing query/draft
persistence boundaries remain. See docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search106 case mode verification (bounded composite verified): caseSensitive defaults
false in current/named queries and finite last-used options on TS/Rust. Actual
prepared text/regex matching uses the chosen case mode; UI, Load/Save/Apply and
local Reset are connected. This uses existing JavaScript text/regex semantics,
not complete .NET InvariantCulture/Regex compatibility. No protected-value read
or search text persistence is added. See docs/ADVANCED-SEARCH-OPTIONS.md.

Advanced-search103-105 theme-token gate (bounded composite verified): the existing
AdvancedSearchDialog composes shared Button variant field and settings-note in
its existing block wrapper. It adds no CSS declaration, metric, font, palette,
token alias or replacement control. Existing ModalShell owns overflow and
focus; actual theme, locale and 320px component checks pass in the composite.
See docs/ADVANCED-SEARCH-OPTIONS.md.

Recent/text 97–102 bounded composite verification: frontend 1013, 1399 fully
exercised non-provider native tests, 11 new native groups and 36 actual-component
scenarios. Official casing 84 retains 18 explicit differences. The only full
verify remains red; original 100ms oracle isolation and uncovered continuation
are separate. Aggregate resource refusal is unresolved; full MRU/SprEngine/platform
parity remains open. See docs/RECENT-TEXT-OPTIONS-VERIFICATION.md.
No broad TODO is checked.

Auto-Type transforms100-102 implementation: only the existing
entry-editor field hint's localized text changes. Its markup, styles, fonts,
tokens and compact wrapping remain; actual localized longer-hint checks passed
across three themes, two languages and1280/320px. No control or CSS declaration is added.

Recent-database97-99 implementation: General composes the shared
card/heading/row/note, numeric TextField and action Button with the existing96px
numeric wrapper. Welcome adds a field Button below recent rows and a bounded
240px/32vh scroll wrapper with the existing6px gap/scrollbar token. Row chrome,
palette and tokens remain; actual theme/narrow previews passed with synthetic IPC.

Display fonts94-96 combined verification is complete for the bounded local-font
implementation: frontend1006,1388 fully exercised non-provider native tests,
replay29, options38/30 and24 actual-component theme/locale/width cases. Two
credential entries are default opt-out; native WebView and complete AceFont
remain open. One full attempt and uncovered continuation retain initial failures;
see docs/DISPLAY-FONT-SETTINGS-VERIFICATION.md. No broad TODO is checked.

Display fonts94-96 implementation: --font-standard contains the
unchanged original root stack, and --font-password defaults to existing
--font-mono. Three password size/weight/style tokens apply only when the document
password-font attribute enables marked text nodes. The input/textarea/span
selector outweighs scoped mono/control styles without !important. Shared font
cards add no scoped CSS, spacing or palette. Disabled overrides restore original
styles; actual multilingual three-theme1280/320px computed-font evidence is pending.

Password-reference91–93 bounded verification is complete:30 actual-component
scenarios cover three themes/two languages and1280/320px with inspected compact
layout and no observed overflow. Native WebView remains open; exact receipts and
retained failures are in docs/PASSWORD-REFERENCE-CONFIRMATION-VERIFICATION.md.

Password-reference91–93 development (historical plan): the confirmation branch reuses
existing ModalShell/Button/Feedback/settings-note; Appearance Display reuses
SettingToggleCard/shield. It adds no CSS, spacing metric, palette, font or token.
Existing compact theme-token gate is applied; actual three-theme multilingual
1280/320px component inspection is still pending.

Encrypted88-90 composite verification is complete; see
`docs/ENCRYPTED-KDBX-EXPORT-VERIFICATION.md` for exact source hashes and limits.
The gate covers992 frontend and1382 ordinary native tests, ACL2, complete-command
selectors38/30, official KeePassLib32 and actual-component previews26. Initial
failures and affected continuation remain recorded; no second full verify was
run. Synthetic symlink/8.3 availability, native WebView/OS/provider, foreign
metadata and process-memory limits remain open. The two command slice changes
borrow the selected keyfile path without changing admission or credential scope.

Encrypted export88–90 development (unverified): KdbxExportDialog reuses the
existing ModalShell, Select, SettingToggleCard, MasterPasswordFields, Button and
Feedback. Scoped layout uses canonical8px/6px gaps and shared text-secondary /
font-size-secondary tokens, with wrapping keyfile controls. The database option
adds no CSS. Theme-token reuse has been reviewed; actual multilingual three-theme
1280/320px rendering is pending the sole verifier.

Keyboard layout batches64–66 development (unverified): the Auto-Type option uses the canonical SettingToggleCard/keyboard icon, existing compact label/description and shared toggle. It adds no CSS, metrics, palette, font or theme token. Native capability controls availability. Theme-token reuse has been applied; actual light/dark/custom1280/320px component rendering remains pending and source markup alone is not proof.

Window actions batches61–63 development (unverified): the new Appearance Window option reuses SettingToggleCard with its existing minimize icon, label, wrapping description and toggle. No scoped CSS, theme token, metric, font or surface is introduced. Preserve the compact existing panel hierarchy during integration. Canonical shared control reuse is the theme-token gate; actual light/dark/custom1280/320px component inspection remains pending and cannot be inferred from source reuse.

Pending batches58–60: AutoTypeTimingCard composes the existing full-width compact TextField, two action Buttons, label, note, Feedback and setting-card/setting-row primitives. It introduces no style block, CSS declaration, spacing metric, palette or theme token. Numeric bounds and localized sequence examples belong to existing wrapping notes. Actual light/dark/custom and320px rendering is pending the unified gate; markup reuse alone is not visual proof.

Character picker batches55–57 development (not a green gate): CharPickerPrompt reuses ModalShell/Button field and action variants/TextField/Feedback and existing settings-note chrome. Its only scoped CSS is the30px auto-fill position grid,6px/4px gaps,240px scroll cap,10px result/action spacing and flex wrapping. Labels reuse --font-size-secondary and --text-muted; no palette, font stack, surface or theme token is added. The source-reveal setting uses SettingToggleCard without CSS. Actual light/dark/custom/320px rendering remains unverified.

# Project-wide UI Style and Theming

The fixed37–42 composite gate covers911 source files and915 frontend tests
(906 retained unchanged successes plus9 affected checks). Native1340 tests combine
1331 retained successes,8 affected transform checks and1 isolated unchanged URI
check; ACL2/bins/docs also pass. Ten new native groups cover config reload and
terminal conversions;21 complete-production synthetic groups exercise idle
timestamps, tickets, close admission and guarded exit. Repaired replay14, values
command15 and list/system29 groups pass. Eighteen mounted Security/Editor previews
cover light/dark/custom at1280/320px, support/refusal, numeric writes and exit masks.
Official complete parameter-parser/text-transform bodies execute54 literal cases:
49 agree,4 invalid percent/UTF-8 cases deliberately refuse and legacy .NET URI
punctuation differs. CompileInternal/TransformContent remain identity seams.
Original failures and exact supporting-source reuse remain recorded; this is not
one green verify. Real Windows/WebView/exit/input/clipboard, other-platform idle,
complete SprEngine/.NET Uri/client compatibility and process erasure remain partial.

Batch40–42 adds one existing .field-hint span after EntryEditorDialog's default
sequence TextField, with a bilingual T-CONV example and concise supported-scope
text. No CSS or token is added; long hint text uses the existing wrapping and
compact editor hierarchy. Actual mounted dark/light/custom1280/320px previews pass.

Batch37–39 reuses the existing Security setting-card/setting-heading/heading-inline,
clock icon and numeric TextField(size=control), including the existing96px
numeric wrapper; no CSS or token is added. Two existing SettingToggleCards
use lock icons and native/mobile capability rules. Always-exit disables the
cosmetic minimize-after-lock control while preserving its stored value. Numeric
seconds allow exact0–86400 input, with0 disabling. Actual dark/light/custom
and1280/320px mounted rendering passes in18 synthetic cases; WebView remains separate.

Entry-list reference Display controls compose existing SettingToggleCard/link
icons and canonical disabled primitives. Resolved/pending title, description and
cell text stays in the existing row nodes/styles. System-lock Security cards
reuse the lock icon and shared wrapping/disabled controls. No new palette, CSS,
dimensions or token alias is introduced.36 actual mounted previews pass for
light/dark/custom at1280/320px: Display dependency/masks, Security capabilities
7/2/0, synchronous/background table pending/resolved/late cancellation. Long
public text remains contained; screenshot inspection confirms compact shared
cards and narrow table ellipses. Native WebView/OS behavior remains separate.

The fixed31–36 composite gate covers899 source files,906 passing frontend tests,1330 native tests through retained whole-suite results and affected8/unchanged isolated URI1 continuation, plus ACL2. Fourteen new native groups cover config/list/workspace identities.29 complete-production synthetic groups cover list commands, system tickets/hooks and close adapters;36 actual-component previews cover three themes at1280/320px. Failed runs and corrected test-oracle assumptions remain recorded; this is not one green verify. Real Windows/WTS/WebView/clipboard/input, other-platform listeners, full SprEngine/.NET Uri and process erasure remain unverified.

System-lock batches82–84 development (unverified): The fourth event option
extends the existing systemLockKeys list and canonical SettingToggleCard/lock
icon/disabled behavior. The panel template and scoped CSS remain byte-identical
to its baseline; no token, metric, palette, font or layout is introduced.
Actual light/dark/custom1280/320px wrapping and capability-state rendering
remain part of the sole verifier's later combined gate.

Fixed batches4–12 are verified as a composite gate with retained failures and affected/remaining continuation. Frontend coverage combines744 unchanged successes,109 repaired-file checks and5 new picker checks (858); native1274 first ran1272 pass/2 fail, then the unchanged100ms URI oracle passed in isolation. The old zero-second clipboard test attempted a Windows binary-read API and returned Err; no contents were logged or persisted. It now requires explicit LIVE opt-in and returns a skip without it; that skip is not clipboard behavior evidence. Quick Find affected3, ACL2, contract, Clippy and final formatting pass.66 actual-component synthetic previews cover11 surfaces in three themes at1280/320px. Actual Windows/WebView, OS focus/input/clipboard, Android/provider and independent complete official semantics remain partial.

Text-preview preferences reuse ModalShell/headerActions/Button/Select/
Toggle/SettingToggleCard and canonical settings rows without control CSS or
new theme tokens. AttachmentPreviewDialog owns only its pre's min-width0 and
max-width100% containment and nowrap modifier (pre/normal/normal). Its existing
semantic surface/border/font/scroll chrome remains. Font overrides use numeric
8–32px/weight/style and code-owned local stacks; default0/family preserves the
shared mono/secondary contract. Only plain text receives these presentation
changes. Long-line horizontal scrolling, enlarged fonts, nested Escape and light/dark/custom/320px synthetic rendering pass; native WebView/provider behavior remains unverified.

Picker sequence comments reuse autotype-pick-meta/label single-line ellipsis
and existing text tokens. Their setting reuses the shared row/Toggle loop.
No CSS/token/color/font/dimension is introduced. Settings/picker synthetic renders pass across light/dark/custom themes and1280/320px, including long Unicode/raw text containment.

Advanced Auto-Type uses the existing ContextMenu cascade and settings toggle
card. Picker column controls add no CSS. Candidate metadata stays inside the
existing button surface using min-width0, single-line ellipsis, secondary/muted
text tokens and --font-mono for raw sequence preview. The existing4px list gap
also separates stacked details; no parallel palette or font stack. Three themes
and320px/desktop actual settings/picker renders pass; real native menu/WebView remains unverified.

AutoTypeSettingsPanel's input controls and filter editor reuse SettingToggleCard,
setting-card/settings-label/settings-note, TextField, Button and Feedback.
The abort-filter-footer and abort-filter-actions scoped wrappers add only flex
wrapping, shrinkable notes and right-aligned complete actions; 6/12px gaps and
8px spacing reuse existing compact metrics. Shared chrome/color/font/theme
variables remain unchanged. See docs/AUTOTYPE-SETTINGS-COMPACT-LAYOUT.md.
Light/dark/custom/320px runtime appearance remains a separate verification gate.

The two opening/startup window preference controls reuse the existing
SettingToggleCard primitive inside Appearance > Window with no new CSS/token.

Quick-find focus options reuse existing display SettingToggleCard controls.
AppToolbar adds event callbacks and EntryTable reuses existing row focus and
scroll handling; no CSS or theme tokens change. Actual light/dark/custom settings
and toolbar/table components at1280/320px retain contained cards and controls.
Space changes the five switches; Enter focuses selected virtualized results,
filtered first results or the empty list. Typing, modified/composing Enter and
disabled focus preference retain the search caret. Windows/WebView is separate.

HotkeyConflictPrompt and the checkHotKeys keyboard toggle compose existing
ModalShell/Button/Toggle/Feedback/SettingToggleCard and shared settings note/card
classes. No palette, dimensions, font, CSS declaration or theme token is added.
Actual light/dark/custom and320px synthetic warning/settings checks pass.

Quick Find's password-search and field-dereference options reuse Appearance
Display's SettingToggleCard and semantic icons. EntryTable's searchPending
uses the existing empty-state structure and aria-busy; localized searching
text replaces the existing heading without adding CSS or theme tokens.
Both options default off and dereference text explains indirect password
matching. Light/dark/custom and320px synthetic settings previews pass.

Entry-list auto-width reuses existing34px icon/70px action and30px minimum
data widths. Custom alternatingRowColor uses the existing palette/color-control,
TextField, Button, SettingToggleCard and Feedback primitives. Its empty value
uses existing card-bg color-mix; local --entry-zebra-color is an optional user
override, not a parallel theme token or palette. Hover uses hover-bg and selected
rows keep their current theme colors. Group-local parity ignores headings and
virtual slices. No font, palette or new setting CSS is added. Light/dark/custom desktop/default narrow and actual ResizeObserver/zebra selection checks pass; real pointer resizing and mobile full-columns remain unverified.

Minimize-after-copy and exit-clear settings reuse SettingToggleCard, existing
icons and the current Appearance Window/Security Clipboard containers. Native
capability checks disable unsupported controls and mobile hides the exit card.
No CSS, theme variable, font or palette is added. Rendered light/dark/custom and320px synthetic settings verification passes.

Save/close batch theme gate: reuse SettingToggleCard in Appearance
Display and existing AppToolbar tool-button/icon-only/btn-label/AppIcon patterns
for Close database. The action remains in the left group's existing horizontal
overflow and keyboard focus reveal. No new CSS, metrics, colors or theme tokens.
Actual light/dark/custom and320px Display settings verification passes; complete toolbar close interaction remains partial.

Tree/list batch theme gate: reuse the existing compact setting card,
heading-inline/shared Select, SettingToggleCard and ContextMenu checked-child
patterns. Explicit grouping modes reuse existing group separator header rows,
including the single-group header; no new CSS/colors/metrics/tokens. Automatic
parent tree selection reuses existing selected/reveal styles. Light/dark/custom and320px actual list/group-local zebra checks pass; real tree pointer and nested mode-menu behavior remain partial.

Database maintenance's UI composes the existing small scrollable
ModalShell, shared warning/action Button, inline Feedback, AppIcon and standard
SettingToggleCard. General settings uses the established database icon card;
More-menu children inherit ContextMenu. No CSS declarations, metrics, palette
or theme tokens are added. Long duplicate-scope descriptions wrap inside the
shared dialog; rendered dark/light/custom and320px synthetic cancellation/busy/result checks pass.

DatabaseSaveDirectoryCard reuses setting-card/heading, TextField, field Button
and Feedback. Its scoped flex controls sit 12px below the heading, with 8px gaps,
a shrinkable input capped at 360px and content-width actions separated by 6px.
The input/action group wraps only when space requires it; buttons retain the
shared 30px input-aligned size. ImportStatusDialog retains ModalShell. No new
palette, font stack or theme token is introduced. Actual drafts/live stages
have desktop/320px synthetic preview evidence in three themes.

Auto-Type keyboard dispatch additions reuse KeyboardSettingsPanel's existing
setting-card/toggle-card, heading/icon and shortcut-bindings/chip/add/disabled
primitives. Both global rows and app actions inherit the shared wrapping and
scrolling behavior. No CSS declaration, color, dimension or theme token is added.
Chinese light1280/320px and English dark320px previews retain contained cards;
long descriptions wrap within the existing narrow layout. The English custom
empty picker remains contained at1280/320px and Escape closes it. Images were
observed through the browser tool; no saved screenshot files are claimed.

The entry-menu global shortcut uses KeyboardSettingsPanel's existing
extraGlobals cards, binding chips and shared settings tokens. No CSS selector,
theme variable, color, density or layout primitive is added. The entry tree is
an OS native menu; DOM/settings appearance checks do not validate native popup
placement, hidden-main behavior or focus handoff.

AutoTypeSettingsPanel composes existing SettingToggleCard, settings-scroll/note
and auto-save-note primitives. SettingsDialog reuses its single-line scrolling
secondary tabs for Auto-Type. The picker empty state uses existing empty-note.
The earlier shared-control scope added no CSS; later abort-filter footer/action
wrappers own only wrapping layout. Its complete script and Button bindings stay
unchanged. Standalone mode omits the duplicate description; embedded mode keeps
it. New geometry/keyboard/theme acceptance is pending with the next batch.
Earlier Chinese light/English dark/custom settings previews at1280px and320px
retain contained card widths and the canonical Cascadia font stack. Empty picker
text wraps in its278px dialog at320px; keyboard toggles and Esc dismissal work.
These isolated synthetic previews do not prove native WebView execution.

EntryDuplicationOptions reuses the shared Toggle and semantic border/text/font
tokens: three flex rows with10px gap,8px vertical padding, no last border and
wrapping text. EntryDuplicationDialog uses small scrollable ModalShell and shared
Buttons; DatabaseSettingsPanel embeds the same controls in one grouped card.
No palette/font/token is added. Actual components/menus were inspected at1280px
and320px in Chinese light/English dark and the custom settings theme; text and
actions remain contained. Those disposable synthetic previews do not exercise
native IPC or prove desktop WebView rendering.

HistoryVersionDialog's Properties tab reuses the horizontal editor tabs, field/read-value/read-pre/diff/swap chrome and Button/Feedback primitives. Semantic property selectors compose the existing 230px auto-fit grid,10px gaps,6px padding and bounded240px/30vh keyboard-scrollable list. Strings pre-wrap and wrap anywhere; stored URL overrides are plain text. Colors, fonts, borders, radii and scrollbars use existing theme tokens. No theme variable, palette or setting is added. Isolated synthetic light/dark/custom/liquid and320px previews exercise full contents and keyboard switches; they do not prove native WebView behavior.

HistoryVersionDialog's foreground/background comparison reuses the time group's
full-width auto-fit grid, field labels, zero field margins,10px gaps and6px wrapped
row padding. The history-colors/history-color-value selectors share the existing
time rules. Swatches retain the stored color while text retains the theme's
foreground, so foreign vault colors never recolor labels or controls. No palette,
font, surface, metric or theme token is added; two labeled rows preserve keyboard
switches and contained320px geometry in isolated light/dark/custom/liquid previews.

HistoryVersionDialog's seven time rows reuse the existing field/read-value,
diff badge, read-pre and swap button chrome. The scoped group only adds a
full-width auto-fit grid,10px gaps,zero field margins and6px wrapped row padding.
It introduces no palette, font, surface or theme token. Chinese/English light,
dark, custom and both liquid-mode desktop/320px isolated Chrome previews confirm
contained values, identical Cascadia stacks, mouse/Enter switches, selection reset
and keyboard Close. These synthetic previews do not prove native WebView behavior.

Security grouping uses the existing SettingsDialog secondary navigation and
SecuritySettingsPanel card layout. Five localized groups share the existing
single-line scrolling row, focus outlines and compact metrics. No new CSS,
font, palette or theme token is introduced. Actual settings-route light/dark/
custom and320px checks retain contained card widths and the root Cascadia stack.

Copy-window preferences compose the existing SettingToggleCard/minimize icon in
Appearance Window. Native capability controls disabled state; descriptions wrap
within the canonical card. No font, palette, CSS declaration or metric changes.

## Independent liquid glass themes

`liquid-dark` and `liquid-light` are independent built-in modes alongside
`dark`, `light` and `custom`. They reuse the corresponding 21-color preset
without modifying it or the saved custom palette. Exact `data-theme` selectors
in `styles/liquid-glass.css` own their finish; legacy light selectors remain
light-only. StyleKit's glassmorphism/liquid-glass and DeepLethe's Solid Glass
are visual references, with original Svelte/CSS implementation and no new
framework or component-library dependency.

The optical variables are derived CSS values, not persisted palette fields:
`--glass-filter`, `--glass-card-fill`, `--glass-surface-fill`,
`--glass-sidebar-fill`, `--glass-rim`, `--glass-under`, `--glass-shade`,
`--glass-card-shadow`, `--glass-surface-shadow`, `--glass-settings-canvas`,
`--glass-menu-base` and `--glass-menu-decoration`. The material hierarchy adds
`--glass-card-filter`, `--glass-card-border`, `--glass-card-rim`,
`--glass-surface-border`, `--glass-selected-border` and `--glass-selected-fill`.
Reading cards use94% dark/92% light neutral faces without backdrop filtering,
quiet borders and a small contact shadow. Navigation and short overlays retain
glass: the sidebar/toolbar use14px frost, while overlays combine directional
88%/80% dark or92%/84% light faces, a fine rim and two contact/depth shadows.
Primary navigation, secondary navigation and theme/language choices share a
12% selection tint and32% selection edge; keyboard focus keeps its existing
stronger outline. All material values remain inside the exact liquid-mode and
accessibility gates, with legacy declarations as component fallbacks.
Settings shell/sidebar and AppToolbar consume the same material. Reading
panes and controls retain their existing dimensions, font, palette and layout.
The two swatches depict fixed preset colors; they are palette previews only.
Button keeps primary text on destructive actions in liquid-light for legibility;
the original light-only action decoration remains separately scoped.

`utils/liquid-glass.ts` exports the shared `liquidGlass` action and pure
`createRimMap` geometry. ModalShell, Select, ViewportMenuShell and ContextMenu's
cascade use the action. A local PNG displacement map has a neutral center and
a maximum eight-pixel rounded rim; Chromium applies an SVG backdrop filter
with four-pixel displacement and eight-pixel blur. Maps are bounded to
1024px per side, refreshed on geometry/mode changes and disposed with all
observers/listeners on unmount. Only geometry is rendered into the canvas;
page pixels, vault fields and credentials are never captured or transmitted.
Other engines use the CSS frosted finish. Reduced transparency, forced colors
and non-default contrast preferences disable the new finish and SVG optics.

ViewportMenuShell keeps refraction on a pointer-inert `::before` layer and
scrolling in `.viewport-menu__content`. Filtering the root would create a
containing block for its fixed cascades; preserve viewport positioning, menu
keyboard ownership and internal scrolling when changing this surface.

Isolated Chromium rendering covers both modes in Chinese/English and at320px,
modal/ported listbox optics, cascade keyboard focus and long-menu internal
scrolling. An optical grid comparison checks the rim against blur alone; closing
the surfaces removes their filters. The automated browser forces reduced
transparency, so full optics are inspected only in a fixture that overrides
that query locally. The real settings route retains the opaque fallback. Native
WebView execution and compositor performance remain separate evidence.

References:
[Glassmorphism](https://www.stylekit.top/zh/styles/glassmorphism),
[Liquid Glass](https://www.stylekit.top/zh/styles/liquid-glass),
[Solid Glass](https://github.com/deeplethe/solid-glass).

ShowEntriesOfSubGroups composes the existing folder-icon SettingToggleCard.
The More > View cascade composes existing ContextMenu/MenuItem checkbox chrome
and check/folder icons; false exposes an unchecked menuitemcheckbox too. No new
surface, CSS rule, font, palette, metric or theme token is added. Directory
separator and entry-row heights retain their existing half/full-height contract.
Five isolated desktop/320px Chinese-light/English-dark/custom browser checks
confirm contained settings/cascade widths, identical Cascadia stacks, mouse/
keyboard toggles and Escape focus return. Native WebView remains separate.

EntryEditorDialog linked fields reuse the existing custom row, field-hint,
link icon and shared field Button. A scoped flex/wrap hint row owns only6px
gaps/8px bottom spacing/anywhere wrapping below the field controls. No new
font, palette, metric token, surface or inline icon crowding is introduced.
EntryDetail reuses protected-badge chrome; history reuses the wrapped Metadata
policy summary, change badge and value-swap button. Chinese light/English dark
desktop/320px isolated browser checks retain identical Cascadia stacks, neutral
white-gray glass, contained hints and working mouse/Enter unlink operations.
History exposes same-value unlink counts and current/history switching. These
synthetic previews do not prove desktop WebView/provider behavior.

BitwardenImportSettingsDialog composes the existing medium/scrollable ModalShell,
Select, TextField, Feedback and Button. Its scoped layout uses compact10px/6px
gaps, semantic secondary/muted text and anywhere wrapping. WebsiteRulesPanel
and HistoryVersionDialog reuse existing hints for Bitwarden source semantics.
No font, palette, surface or theme token is added; controls retain shared chrome.
Chinese light/English dark desktop and320px previews confirm identical Cascadia
stacks,90px four-row source input, mouse/keyboard selection, invalid feedback,
multiple-group confirmation and cancellation. The short English Import action
keeps both footer buttons contained. History retains its source profile and
shared scrolling; keyboard focus brings Close into view on narrow displays.
These isolated synthetic previews do not prove native WebView/provider behavior.

WebsiteRulesPanel's v2 Prefix/JavaScript Regex choices reuse shared Select and
TextField controls. Regex shows an expression placeholder; the existing hint
explains case-sensitive literal prefixes and case-insensitive JS expressions.
History uses its existing read-only rule rows and new localized mode labels.
No CSS, font, surface, metric or theme token is added. Chinese light/English dark
desktop/320px isolated renders retain white-gray glass and the identical Cascadia
root stack without horizontal overflow; mouse/keyboard Select and history View
activation work. These synthetic previews do not establish native WebView behavior.

quickFindExcludeExpired uses the existing SettingToggleCard/search icon in the
display panel. It adds no CSS, palette, font or primitive; Chinese light/English
dark desktop/320px previews retain neutral glass surfaces, the identical Cascadia
root stack and contained descriptions/controls. The filter has no visual chrome.

The auto-reload setting composes the existing SettingToggleCard and refresh icon.
It introduces no CSS, color, surface or font token. FileReloadMonitor has no visible
markup. Main-page inert/key boundaries preserve layout and existing controls;
mounted inline-activity predicates add no styling. Isolated Chinese light/English
dark desktop/320px checks retain neutral white-gray surfaces, identical Cascadia
font stacks and contained descriptions. Native WebView/provider remains separate.

LocalBackupSettingsCard reuses shared settings cards, controls and feedback.
Its scoped CSS owns only count/action flex spacing, a96px numeric wrapper,
eight-pixel full-width note spacing and anywhere note wrapping. Chinese light/
English dark desktop and320px previews retain the Cascadia stack, neutral glass
surfaces and contained actions/errors. No theme token or control chrome is added.

LoggingSettingsCard reuses SettingToggleCard and Feedback. Its optional metadata
path owns compact spacing, text-secondary, secondary font size and anywhere
wrapping; no new font, control chrome, surface or theme token is introduced.
Chinese light and English dark desktop/320px previews cover toggle/path,
unavailable/full feedback and contained width with the same Cascadia root stack.

Keyfile search uses shared SettingToggleCard and Select. Its local list wrapper
is a min-width:0 flex column with6px top spacing; status notes use muted/secondary
tokens and anywhere wrapping. Candidate paths retain the existing Select menu
chrome/overflow behavior. No theme token, background or font is added.
Select portals the listbox to document.body so blurred/scrollable modals cannot
clip its fixed viewport position. The action removes the list on unmount; initial
list focus uses preventScroll to avoid an outside-scroll dismissal. Chinese light/
English dark and320px renders cover mouse/keyboard selection, Escape, full path
display and contained width with the shared Cascadia font.

MasterKeyExpiryRuleCard uses existing settings cards, TextField, field Button
and Feedback. Its wrapping heading row keeps the title/description on a 200px
flex basis and places the input/action controls beside it when width allows;
at narrow widths the controls fold onto their own row below the heading, with
an 8px row gap and 8px control gap. The input is capped at 280px and shrinks
while Apply retains its content width and shared 30px height. The format note
follows below using the shared 8px margin and anywhere text wrapping.
MasterKeyChangeForm retains existing field/keyfile spacing and uses a stretched
shared submit Button: primary in settings, warning for opening renewal.
MasterKeyExpiryDialog uses confirm/small ModalShell at prompt layer with only
compact semantic filename/note spacing and wrapping. No new palette, font or
theme token is introduced. Light rendering retains translucent white-gray
surfaces, shared Cascadia font and pale lemon-yellow warning buttons; dark
desktop and320px Chinese/English checks show contained text and reachable actions.

The Master key attempts card composes existing settings primitives and a shared
control-size numeric TextField; its only local layout rule reserves96px for the
number. TextField's optional min/max/step attributes add no CSS. Retry exhaustion
uses existing Feedback/Button layouts in VaultWelcome/LockScreen. Both themes
retain the shared Cascadia font and neutral translucent light surfaces.

KdfUpgradeDialog uses the existing confirm-size ModalShell at the prompt layer,
plain Later and warning Use recommended Buttons. Filename/cost paragraphs own
only compact margins, secondary text size, semantic text colors and anywhere
wrapping; no new font, palette, shell or footer rule is introduced. Light mode
retains neutral white-gray translucency and pale lemon-yellow warning actions.
The main-route KdfOpenPrompt host adds no CSS and is excluded from TCATO.

KdfWarningDialog reuses ModalShell's confirm size/prompt layer and Button's
existing warning variant (pale lemon yellow in light mode). Its threshold note
owns only zero margin and secondary font/color tokens. The security preference
uses SettingToggleCard; no new token, font, surface or control chrome is added.
An isolated component preview covers Chinese light/English dark and 320px
rendering without operating a vault or submitting a credential change.

The autoSaveOnClose setting reuses SettingToggleCard with the save icon and
existing compact card spacing. It adds no CSS, colors or fonts. Chinese light
and English dark desktop/320px rendering retain white-gray light surfaces,
the shared Cascadia Code root stack and contained wrapped descriptions.

MasterPasswordFields reuses TextField (32px welcome / 30px settings) and field
Button, retaining the six-pixel input/action gap and ten-pixel field spacing.
Its flex input wrapper has min-width:0; labels use existing secondary/muted/faint
tokens. The repeat row stays present when disabled, with a localized hint.
It introduces no surface/font/color token or child-control override. Rendered
light 320px and dark desktop settings and welcome checks show no horizontal
overflow and the same approved root font family.

EntryTable directory separators use half the effective entry height, with a
14px readability floor and line-height 1: desktop defaults are 15px/30px,
narrow defaults 18px/36px. Entry-row density stays unchanged. Prefix row offsets
drive mounted ranges, spacers, scroll clamping and focus; PageUp/PageDown travel
by rendered pixels and skip directory rows. Existing separator colors/borders
and the tiny-font token remain. Mixed-height unit/production-handler tests and
rendered desktop/narrow End/Home checks cover the scrolling contract.

Group rows use their existing compact dimensions for drag/drop. The top/bottom
quarters show a 2px insertion line using selection-color; the middle uses the
existing selection tint for nesting. The All entries row accepts top-level
group drops. Sources/targets are disabled for root, recycle-bin or read-only
operations. No new theme token, control size or background palette is added.

DatabaseSettingsDialog's KDF costs use shared numeric TextField controls in an
auto-fit grid with 100px minimum tracks (bounded by container width); benchmark
and explicit Apply suggestion use field Buttons in a six-pixel wrapped row.
Result text reuses secondary text/font tokens. Target and cost labels retain
the existing compact dialog hierarchy; no new theme token or surface is added.

The entry table supports an optional KeePass-style zebra striping (`alternatingRowColors`, default off): `EntryTable.svelte` shades odd rows with `color-mix(in srgb, var(--card-bg) 55%, transparent)` keyed off the stable virtual-row index (not `nth-child`, which shifts while scrolling); hover/selected states override it, no new color token. The group tree has optional connector lines (`groupTreeLines`, default off): `GroupTree` → `GroupNode` threads the `treeLines` prop and nested nodes use a single `inset 1px 0 0 var(--border-subtle)` box shadow. Both remain within the approved compact neutral language.

DatabaseSettingsDialog composes `templates/form/RadioGroup.svelte` for its three
storage-choice groups. The template owns the existing 30px choice chrome, 6px gap,
selection tint and theme variables. Labels stay on one line; complete choices may
wrap, and below 360px horizontal padding is 6px so default 320px labels fit.
Each group has one Tab stop; arrows/Home/End select and focus, while native
Enter/Space and outer Tab/Escape retain ownership. Global focus-visible remains.
No new color token, modal surface or scrollbar rule is introduced.

AdvancedSearchDialog and GroupAutoTypeDialog use the same RadioGroup with
`size="compact"` for 28px choices. Search supplies `stretch={false}` to keep
natural chip widths; group and database choices retain the default stretching.
Both keep localized labels, theme selection tint and six-pixel wrapping gaps.
Browser keyboard/ARIA and dark/light Chinese/English checks include 320px radios.

AdvancedSearchDialog places its keyword regex/exclusion options 8px below the
TextField, leaving room for both controls' external focus outlines. The scoped
keyword-options wrapper owns this gap; the other toggle rows and shared
TextField chrome retain their existing spacing and compact sizes.

History's explicit View rules action stays in the existing wrapped Metadata
summary. Loaded content spans that row's width; rule rows reuse read-value borders,
compact Button/inline Feedback and existing muted/secondary text metrics. Full URL
bytes render as read-only, pre-wrapped text with anywhere wrapping; mode labels
align at the first line via the scoped .website-rules .website-rule selector.
Source changes and hide clear contents immediately. No new tokens or native links
are introduced. The focusable list scrolls within min(240px,30vh), using existing
scrollbar/focus tokens and contained overscroll; shared modal scrolling keeps Close reachable;
the list's scoped noninteractive-tabindex annotation documents keyboard scrolling
and is backed by the rendered End-key scroll check, without changing its list semantics.
Keyboard activation retains focus on View/Hide and existing swap controls.

This is the authoritative style reference for SecPivot UI. Read it before any markup or CSS change. The visual language is derived from the Clipboard Desktop project and is intentionally kept compatible so settings can share identical primitives.

The user-approved light preset uses neutral white/gray surfaces and gray selection/focus.
All themes share the root Cascadia Code / SFMono-Regular UI font stack; light
must not override font-family. `settings-bootstrap` publishes the exact mode through
`data-theme`; mode-scoped styles never activate for dark/custom. The existing
21 tokens remain mirrored by Rust ThemeColors::light. Password/code fields keep
the existing mono font. Light setting cards use 12px corners, 86%/58% translucent
white gradients, 14px backdrop blur and quiet inset/drop shadows. Modal surfaces
use 16px corners, 90%/82% white gradients, 18px surface blur and a lighter blurred
backdrop. Shared RadioGroup/theme choices use neutral gray with pale text.
Primary Button uses a pale blue derived from linkColor; danger uses pale red,
and warning uses pale lemon yellow for the emergency-export action. Its light
preset warningColor is #807500 for readable semantic text; the button derives
90% saturation / 88% lightness (84% on hover) and a 65% / 68% border from that
yellow hue with relative HSL, avoiding tan fills or brown outlines. Light action text
uses textPrimary, including hover. These tints reuse existing semantic tokens;
the shell, cards, inputs and sidebar never gain blue or brown background fills.
Layouts, card padding and 28/30px controls stay compact. Glass decoration is gated
off under forced colors. This is renderer styling, not Windows desktop acrylic.
Preset neutral text/surface contrast is at least 4.97:1; selected choice text is 5.33:1.
Rendered light primary/danger/warning button text contrast is at least 10.60:1
at rest; hover keeps dark text and the corresponding semantic tint.
Browser inspection also measures composed card/control colors and theme switching.

## Style source-of-truth order

UrlOverridesSettingsPanel uses canonical setting-card/setting-heading/setting-icon
classes and shared 30px TextFields. The global template uses mono; custom inputs
stack below 480px with layout wrappers, preserving shared child-control ownership.
Light card gradients/radii therefore apply without a local surface/token duplicate.

1. `src/routes/+page.svelte` and the settings shell define the product's visual language.
2. `src/lib/types/theme.ts::{DARK_THEME_COLORS,LIGHT_THEME_COLORS}` defines preset values.
3. `src/lib/utils/theme.ts::applyThemeColors` defines the ThemeColors → CSS-variable mapping.
4. `src/app.css` provides root defaults, global reset, font variables, the shared modal backdrop/layer modifiers, focus/accessibility rules, and imports shared settings CSS.
5. `src/lib/styles/settings-shared.css` owns reusable settings-panel primitives.
6. `SettingsDialog.svelte` owns settings-shell layout and panel-specific styles.
7. Component-scoped CSS owns only component-specific layout/visual behavior.

When these disagree, inspect the rendered target and current code, fix the narrow source of divergence, and update this reference if the approved rule changes.

## Approved compact visual language

Preserve these characteristics unless the task explicitly requests a redesign:

- Dense desktop utility layout with one continuous neutral surface, subtle borders, compact spacing, and restrained radii.
- Near-black/dark-neutral surfaces with high-legibility primary text and progressively quieter secondary, muted, and faint text.
- Dark preset: light-green `--accent` for product/focus emphasis and gray `--selection-color`; light preset: neutral-gray accent/selection over white/gray surfaces. Both use blue `--link-color` and semantic success/danger/warning colors.
- Toolbar row (the top chrome, itself the drag region via `data-tauri-drag-region="deep"`, frame-less window) owns left/right action groups (all 18 toolbar buttons `newEntry/save/saveAs/lock` + right group `toggleDetail/securityReport/similarPasswords/hibpCheck/expiredEntries/clearHistory/importMenu/exportMenu/dbSettings/appSettings/moreMenu` + window `windowMinimize/Maximize/Close` are ordered globally via `toolbarFullOrder` 18, assigned per-button sides via `toolbarSides` left/right, and per-item dividers via `toolbarFullSeparators` → `toolbar-divider` within same side; each `toolbarItems` entry (now 15 + 3 window) controls whether that action shows directly on the toolbar or is collected into the More menu / hidden for window buttons, `moreMenu` always visible and sortable; detail toggle uses `eye/eye-off` and is bound to `showDetailOnSelect` (click entry auto-shows detail, `selectionVersion` re-triggers same entry after close, `eye` enabled / `eye-off` disabled), close hover = `--danger-color`). The General → Toolbar secondary group provides the full 18-item sortable list with left/right switches and `|` dividers; old configs without `toolbarItems` derive initial values from the legacy `toolbarOverflowMenu` platform default, empty `toolbarFullOrder` restores default full order. Search is intentionally low-emphasis: this is a password manager, so it must not dominate the header. The vault file name lives in the status bar, not the toolbar.
- The window is frame-less (`decorations: false`); `WindowControls.svelte` provides the shared minimize/maximize/close cluster with two variants: `toolbar` (bordered compact buttons matching `.icon-action`) and `chrome` (flat titlebar-style). The welcome/lock views get a 30px absolute top bar (`standalone-bar`) carrying the chrome variant and acting as the drag region; the settings shell deliberately shows NO window controls (only the ← back button) — window actions live in the main toolbar.
- Three-pane main layout: group tree (left) → entry list (center) → detail (right). The group-tree title bar owns its local tools in the order new subgroup → expand all → collapse all; adding a group uses the current selection as its parent and is not duplicated in the global toolbar. Rows are transparent at rest, use `--hover-bg` on hover/focus, and mix selection color into the selected state. The detail pane is hideable via the toolbar `eye/eye-off` (now bound to `showDetailOnSelect` – click entry auto-shows detail, `selectionVersion` allows same entry to re-open after close) or More → View → Show detail pane (the menu check uses saved showDetailOnSelect; hidden collapses `--detail-width` to `0` and unmounts the pane); when visible its body is organized into tabs 字段 (fields) / 元属性 (meta) / 附件 (attachments) / 历史 (history), with the active tab underlined in `--selection-color`. On the attachments tab the whole area is a drag-and-drop dropzone (`.attachment-dropzone`): a dashed `--border-subtle` frame with `--font-size-tiny` hint text, highlighting `--selection-color` with a `color-mix` tint while a file drag hovers it, and adding dropped files in memory via `add_attachments` (fields never rewritten). On the fields tab, fields and notes retain their natural column heights; the outer `.detail` scrolls the complete header/tabs/body when the pane is short, while `.fields-scroll` and `.detail-body` no longer own competing scroll areas. `.notes-section` preserves its140px minimum and existing content sizing via `resizeNotes`; taller note content can scroll inside its own editor. Input + blur still debounce auto-save via `update_entries`. Tabs and fitted header actions wrap; attachment/history rows have natural heights with compact 32px/36px minimums and wrapping 24px actions. Long labels/hints and empty-state text stay contained; inline edits use natural height above their 24px minimum. See `docs/ENTRY-DETAIL-CONTENT-SCROLL-REPAIR.md` and `docs/ENTRY-DETAIL-COMPACT-CONTAINMENT.md`; actual repaired acceptance is delegated. The notes area is dual-mode: a read view (`notes-view`) renders the note text with inline clickable contacts — URLs open externally, emails/phones render as plain text — and clicking anywhere else on the note switches to the `notes-textarea` editor; blur or switching entries returns to the read view. The group tree and detail pane are additionally resizable via their `--group-width` / `--detail-width` variables and col-resize handles.
- The entry table is a fixed-width grid (icon → configurable built-in/custom columns → actions). `EntryTable.svelte` owns its header/row markup, windowing using indexed row offsets, transient resize/reorder interaction state, and desktop/narrow scoped CSS; `+page.svelte` supplies sorted rows, persisted column state, selection actions, and vault mutations. Only the visible rows plus six overscan rows per edge are mounted, using normal-flow top/bottom spacers so horizontal alignment and native vertical scrolling stay intact; the entry-row height comes from the layout setting `density.entryRowHeight` (default 30px, `--entry-row-height` drives both the virtualization math and the CSS; narrow rows floor at 36px, group-separator rows use half that height with a 14px floor). Each column is a fixed px track: drag the header divider to resize (clamped 30–400px), drag a header to reorder (4px pointer threshold distinguishes drag from sort-click; the insertion point is marked with a `--selection-color` 2px line), right-click a header for the visibility config menu, and click a sortable header to cycle sort. The `general.entryColumns` array order is the persisted display order (resize + reorder both save via `saveLayout`). Columns are left-packed with the leftover space empty; the title column's `width: 0` is an auto sentinel that renders the 200px default. When the column total exceeds the window width, `.entry-table` scrolls horizontally as one unit — the rows carry `width: max-content` so the single horizontal scrollbar keeps them aligned under the full-width header bar. The URL subtitle (scheme stripped, shown only when a URL exists) is gated by the `showDescriptions` setting. Rows render the entry's background tag as a 3px `--row-color` bar and, when the entry has one, the KeePass `ForegroundColor` as the row text color (`--row-fg`; the row/title fall back to `--text-primary` when unset).
- Status bar is a low-contrast footer separated by one subtle border; its left side carries the entry count, the active group filter (筛选于 …), and the unsaved-changes indicator; popovers/dialogs are elevated surfaces with a border plus shadow.
- **Narrow / mobile layout (`@media (max-width: 720px)`):** the app-shell drops its `min-width` floor and becomes a single-column stack. Its sole grid column stays `minmax(0, 1fr)` so toolbar min-content cannot widen the main content beyond the viewport. Because `.main-content` switches to `display: block`, it and `.entry-panel` must keep an explicit height chain (`height: 100%` + `min-height: 0`); otherwise the entry panel grows to content height and `.entry-list` never overflows internally, leaving the page unscrollable by wheel under the shell's `overflow: hidden`. A `menu` toggle in `toolbar-left` opens the group tree as a left slide-in drawer (`.mobile-nav-open` on the shell + a `.mobile-drawer-backdrop` to dismiss; choosing a group closes it). The desktop entry grid collapses to a viewport-width summary list (icon, title/username, favorite/copy actions) with no horizontal scrollbar; the full persisted column grid remains desktop-only. The detail pane becomes a full-width overlay with a `back` button in `EntryDetail` (`onback` prop) returning to the list. Detail flex children must keep `min-width: 0`, field rows stay within the overlay, and long single-line values ellipsize instead of widening the viewport. Resize handles, desktop grid columns, and mobile window controls are hidden. Toolbar text labels are hidden so controls stay icon-only; at `max-width: 420px` the toolbar becomes two rows (primary actions above, search plus secondary actions below) and uses 32px touch targets. The per-item `toolbarItems` (now 15 + 3 window, `newEntry/save/lock` always `true`) and full-order `toolbarFullOrder` (18) defaults keep the same platform semantics (mobile starts with `saveAs/toggleDetail/securityReport/exportMenu/appSettings` collected into the More menu; desktop starts with `saveAs/toggleDetail/securityReport/exportMenu/appSettings` pinned, others collected, `moreMenu` always visible at right, window three at far right), each remains individually overridable in General → Toolbar (global order, left/right, dividers, auto-show `eye`), and window buttons remain hidden on mobile regardless; `showDetailOnSelect` (default `true`) controls click-to-show and is toggled by the toolbar `eye` button, settings card and More → View checkbox.
- **Narrow settings layout (`@media (max-width: 720px)`):** `SettingsDialog` removes the fixed 168px grid column and lets the content pane fill the viewport. A menu button in the section header opens the primary-category sidebar as a left drawer; the backdrop and category selection close it. The secondary category row remains single-line and horizontally scrollable when needed.
- Motion is short and functional. Respect the global reduced-motion rule.

The detail history hint describes the database's count and size limits. Do not
hard-code a version count or promise that the pre-restore version is always
retained: the configured limits also apply to restore snapshots. Keep this
copy in the existing muted `.history-hint` paragraph in both locales.

The Save As toolbar tooltip and Appearance toolbar description use the same
localized key. Explain that successful Save As switches future saves to the new
file; keep the compact visible label unchanged. A remote session becomes local.

AppToolbar reserves at least 160px for its search area. Left/right action groups
stay within their allocated width and scroll horizontally when custom visibility,
side assignments or labels exceed it. Buttons and the read-only badge do not
shrink; groups reuse the thin scrollbar token and contained horizontal overscroll.
Button focus keeps the existing theme outline inset so scrolling does not clip it.
Focus entry scrolls the button instantly with nearest block/inline alignment;
browser automatic focus scrolling alone can briefly leave the final button clipped.
At 420px and below the two-row grid uses a minimum 160px search track and a shrinkable
secondary track; the primary group is capped to the full row. All action buttons,
including the more-specific primary button rule, retain 32px touch targets there.
Sparse configurations remain compact without adding a scrollbar when they fit.
Actual rendered geometry and native keyboard traversal in the browser fixture
cover the access path; this is not Android/WebView or vault-operation evidence.

## Theme color contract

The entry editor's Website rules tab follows its existing compact, single-line,
scrolling tab row. `WebsiteRulesPanel` uses shared 30px TextField/Select/field
Button controls and Toggle/inline Feedback. Local CSS owns flex layout and hint
spacing only, using existing text/theme metrics without new tokens. Below 480px
each URL occupies a full row with scope/remove controls below it. Add/remove
restores focus to the new/nearest URL (or Add URL when empty). Load failures and
OverrideURL conflicts have visible recovery text; tab changes preserve the draft.

History details reuse the existing Metadata grid, read-value change border,
tab-dot and swap button for the website-policy presence summary. The rule change
also contributes to the existing difference count and timeline chip mapping.
Stored/Not set describes presence only, without fetching or exposing JSON rules.
The summary spans the Metadata grid width and wraps its compact controls on
narrow screens. History tabs reuse the editor's one-line, nonshrinking horizontal
scroll pattern, nearest focus scrolling and inset focus outline; localized labels
must not enlarge the modal content box.

The `ThemeColors` interface has 21 semantic values (identical names to Clipboard plus `linkColor` for URL/contact links):

| CSS variable          | ThemeColors key    | Purpose                           |
| --------------------- | ------------------ | --------------------------------- |
| `--bg-app`            | `bg`               | application/body background       |
| `--bg-settings`       | `settingsBg`       | main/settings shell background    |
| `--accent`            | `accent`           | product/focus accent              |
| `--text-primary`      | `textPrimary`      | primary content                   |
| `--text-secondary`    | `textSecondary`    | secondary content                 |
| `--text-muted`        | `textMuted`        | descriptions/metadata             |
| `--text-faint`        | `textFaint`        | lowest-emphasis text/icons        |
| `--placeholder-color` | `placeholderColor` | placeholders                      |
| `--border-color`      | `border`           | regular borders                   |
| `--border-subtle`     | `borderSubtle`     | dividers/quiet borders            |
| `--card-bg`           | `cardBg`           | card/elevated controls            |
| `--surface-bg`        | `surfaceBg`        | popovers/panels                   |
| `--statusbar-bg`      | `statusBarBg`      | footer/status bar                 |
| `--hover-bg`          | `hoverBg`          | hover and quiet selected surfaces |
| `--input-bg`          | `inputBg`          | inputs and inset surfaces         |
| `--selection-color`   | `selectionColor`   | selection/current state           |
| `--link-color`        | `linkColor`        | URL / clickable contact links     |
| `--success-color`     | `successColor`     | successful state                  |
| `--danger-color`      | `dangerColor`      | destructive/error state           |
| `--warning-color`     | `warningColor`     | caution/favorite emphasis         |
| `--scrollbar-color`   | `scrollbarColor`   | scroll thumb                      |

Use these variables for reusable surfaces, text, borders, controls, and status states. Derive translucency with `color-mix` instead of inventing parallel shades. URL link text uses `--link-color` (a dedicated theme token, editable in General → 外观), never `--selection-color`, which is reserved for selection/current state (see `.field-text.link`/`.field-text.contact` and `.notes-link` in `EntryDetail.svelte` and `.read-text.link` in `HistoryVersionDialog.svelte`).

## Global font and display variables

| Variable                  | Current default    | Use                                                                                                            |
| ------------------------- | ------------------ | -------------------------------------------------------------------------------------------------------------- |
| `--font-size-base`        | `14px`             | general UI/body                                                                                                |
| `--font-size-secondary`   | `11px`             | metadata/descriptions                                                                                          |
| `--font-size-tiny`        | `10px`             | smallest notes                                                                                                 |
| `--font-size-cardTitle`   | `13px`             | card title                                                                                                     |
| `--font-size-cardPreview` | `11px`             | card preview                                                                                                   |
| `--font-mono`             | ui-monospace stack | monospace code/ids (client IDs, TOTP codes, side-channel passwords); do not hardcode font stacks in components |

`settings-bootstrap.ts` applies these and the 21 theme variables at startup. Live settings panels must update the same contract; do not create alternate variable names for the same meaning.

## Settings semantic metrics

The settings shell defines the settings scope variables consumed by shell and child panels:

| Variable                                                                           | Standard fallback/use                           |
| ---------------------------------------------------------------------------------- | ----------------------------------------------- |
| `--settings-page-title-size`                                                       | base + 4px; standalone panel `h2`               |
| `--settings-heading-size`                                                          | card-title size; card/section heading           |
| `--settings-description-size`                                                      | secondary size; descriptions                    |
| `--settings-note-size`                                                             | tiny size; notes/counts                         |
| `--settings-control-size`                                                          | secondary size; buttons/inputs/select/list rows |
| `--settings-feedback-size`                                                         | description size                                |
| `--settings-feedback-radius`                                                       | 7px                                             |
| `--settings-card-radius`                                                           | 9px                                             |
| `--settings-control-radius`                                                        | 6px                                             |
| `--settings-icon-radius`                                                           | 7px                                             |
| `--settings-close-size` / `--settings-close-radius` / `--settings-close-font-size` | 28px / 7px / 19px                               |

## Template layer (controls)

All control chrome lives in `src/lib/components/templates/**` as Svelte
components with scoped styles — feature components compose them and never
re-declare primitive classes:

- `templates/form/Toggle.svelte` — switch + knob (`checked` bindable,
  `onchange`); replaces the retired `.toggle-switch`/`.toggle-knob`.
- `templates/form/TextField.svelte` — input/textarea with `mono`, `numeric`,
  `invalid`, `size="control"` (30px settings form), `paddingRightPx` (embedded
  trailing action), `autofocus`; replaces `.text-input` and `.settings-input`.
- `templates/form/Feedback.svelte` — success/danger banner, `inline` variant;
  replaces `.settings-feedback`.
- `templates/action/Button.svelte` — variants `plain`/`primary`/`danger`/`warning`
  (dialog footers), `action`/`field` (compact settings actions); replaces
  `.modal-button` and `.settings-action-button`.
- `templates/menu/MenuItem.svelte` — viewport-menu row with `leading` snippet;
  replaces `.menu-item`.

A static guard (`tests/ui-primitives.test.mjs`) fails when a retired class
name reappears in any component outside `templates/`. Extend its
`RETIRED_CLASSES` list as further primitives migrate.

## Shared settings layout primitives

`settings-shared.css` still owns the panel **layout** vocabulary (not controls):

- standalone `header`, `.eyebrow`, `h2`, header description, and `.close-button`;
- `.settings-scroll` (and scrollbar treatment) plus
  `.settings-scroll--stack-rows` for the sub-720px stacked rows;
- `.setting-card`, `.toggle-card`, `.setting-heading`, `.setting-icon`,
  `.heading-inline`, `.value-label`, `.setting-row`, `.settings-label`,
  `.settings-row`, `.settings-note(.warn)`;
- `.transparency-slider` including WebKit/Firefox tracks/thumbs;
- color-swatch/color-input helpers for the custom theme editor;
- `.theme-segmented` / `.theme-segment(.active)` and `.swatch*` — the shared
  segmented control used by the appearance theme mode and the general language
  switch;
- `.mirror-dir`, `.auto-save-note`, and the default pointer cursor.

`src/app.css` imports this file globally. Child panels must rely on these
layout classes and add only their panel-specific layout.
The theme/language option group wraps complete buttons when the available width
cannot fit their single-line labels. Buttons share each row's remaining space,
retain 30px height and 6px group gaps, and theme swatches never shrink below 12px.
Check both locales at the allowed maximum secondary font size on narrow screens.
`SettingToggleCard.svelte` and `SettingRangeCard.svelte` own the canonical
standard-card markup and consume these classes without defining parallel scoped
styles. Migrating these layout blocks into template components is planned
follow-up work.

## Modal surface

`ModalShell.svelte` is the canonical dialog surface: backdrop/prompt layer,
fixed size variants, bordered surface, header icon/title/description, optional
close button, optional scroll behavior, and the `.modal-actions` footer that
hosts `<Button>` templates from the caller's `actions` snippet. Dialogs supply
only their body/action snippets; do not reintroduce parallel modal surfaces,
header/icon blocks, or footer layouts.

Scrollable bodies own ordinary overflow with data-modal-scroll-region,8px focus
padding and natural header/actions heights. The outer surface retains overflow
as a very-short-window fallback; the body has a46px control/reveal minimum and
short content does not stretch to the height cap. Consumers needing guarded
programmatic reveal locate the nearest marked body. Non-scrollable callers
retain their existing layout. The213 actual-component gate is delegated;
see docs/MODAL-SHELL-LAYOUT.md.

`compactTop` is an opt-in surface mode for a caller whose own first row already
owns the transition below the header. It trims only the shell's 20px top inset
(to 10px for the entry editor, half of the shared default) and defaults off,
so other dialogs retain the canonical surface. `EntryEditorDialog` pairs it
with a `-4px` `.editor-tabs` top margin, which makes the 10px header-to-tabs
gap equal the compact top inset; its scrollable body keeps the shared `-8px`
margin and 8px focus padding, placing their top edge and focus outline 4px
inside the scrollport instead of 4px outside it. See
docs/ENTRY-EDITOR-COMPACT-TOP.md.

The shared footer wraps complete actions onto right-aligned rows when localized
labels exceed the available width, retaining the existing 8px gap and Button
metrics. The 166–182 English/320px color-dialog clipping repair is awaiting
the sole verifier's affected rendered checks; see docs/MODAL-ACTIONS-WRAP-REPAIR.md.

Its Tab trap recomputes enabled, rendered controls on each key. Negative
tabindex, effective `:disabled` (including fieldsets), inert ancestry and hidden
layout/visibility never define a wrap boundary. Hidden attachment file inputs
remain programmatically invoked by their visible Add button. Only the top modal
handles unconsumed keys. `tests/modal-focus.test.mjs` exercises the production
handler with a DOM seam; actual native Tab/layout needs browser verification.

EntryEditorDialog's secondary tabs retain compact padding (6px top / 4px
bottom vertical padding, 10px total, and 10px inline padding with the shared
2px row gap, giving 22px label-to-label spacing and the existing 26px CJK tab
height), one-line labels and nonshrinking items. Tab labels use balanced 6px
top / 4px bottom vertical padding with the existing normal line height: the
one-pixel top bias compensates the descender space and 2px underline so the
rendered CJK and Latin ink sits optically centered in the hover box without
changing tab height or row rhythm; see docs/ENTRY-EDITOR-TAB-CENTERING.md.
The row scrolls horizontally with the existing thin scrollbar token when
labels, locale or configured font exceed its width; at the default 11px size
the seven-tab strip measures 423.56px (was 451.56px before the inline padding
reduction), inside the 500px modal's 448px scrollport, so the default desktop
dialog has no horizontal tab scrollbar; see docs/ENTRY-EDITOR-TAB-SPACING.md.
Focus entry scrolls the item with nearest block/inline alignment so partially
visible tabs are fully revealed; the existing focus outline is inset to avoid
clipping.
The dialog opts into `ModalShell`'s `compactTop` mode (currently a 10px shell
top inset, half of the shared 20px default, matching its 10px header-to-tabs
gap) and keeps the tab row inside the scrollport's focus-safe top padding; see
docs/ENTRY-EDITOR-COMPACT-TOP.md and docs/ENTRY-EDITOR-TAB-SPACING.md. Keep
this overflow inside the tab row, including on narrow screens, rather than
widening the modal surface.

## Viewport menu

`ViewportMenuShell.svelte` is the canonical viewport-fixed popover menu: it
clamps to the window with an 8px margin on content/viewport resize, bounds its
width and height and scrolls internally when the menu exceeds the viewport.
It focuses the first enabled item on mount. `utils/menu-keyboard.ts` captures
menu navigation before page bubble shortcuts, scopes Up/Down/Home/End to the
current menu level and skips disabled items. Escape restores invocation focus;
leaf Enter/Space preserve native activation and stop page bubble shortcuts.
The page's earlier window-capture shortcuts also respect `activeContextMenu`.
Tab restores it before normal browser traversal. Cleanup restores only owned
focus; outside click/focus and newly focused dialogs keep their focus. It
closes on Escape, Tab or outside click/focus,
accepts role/aria label plus a `column-config` modifier for the bounded,
scrollable column picker, and owns the elevated-surface styles in its scoped
block. Items are composed from `templates/menu/MenuItem.svelte`; do not
introduce a second fixed-menu surface or duplicate item base rules.
`ContextMenu` cascades use viewport-fixed positioning to escape the scrollable
parent's clipping, flip beside the anchor when space permits, clamp within the
same margin and follow parent scroll/viewport resize. Long cascades scroll in
their own surface. Parents expose `aria-haspopup`/`aria-expanded`/`aria-controls`
with instance-scoped IDs. Right/Enter/Space enter enabled child rows; Left or
Escape returns to the parent, with a second Escape closing the root. Deferred
child focus must check connection, expanded identity and current parent focus.
Pointer movement that removes a focused child first transfers focus to the
enabled sibling (or previous parent for a disabled sibling), preserving Escape.
Items use `tabindex=-1`; the menu owns keyboard navigation, and global
`:focus-visible` supplies the existing theme/forced-colors outline. Reuse the
existing surface, border and scrollbar tokens.

## CSS ownership decision

Before adding a rule, place it at the narrowest correct stable level:

- Theme color or global accessibility/reset → `app.css`, `ThemeColors`, presets, and `theme.ts` together.
- Shared settings card/control/feedback primitive → `settings-shared.css`.
- Shared modal shell primitive → `ModalShell.svelte`.
- Shared control (toggle/text field/button/feedback/menu item) → the matching
  `templates/**` component.
- Settings shell/navigation layout → `SettingsDialog.svelte`.
- One reusable component's unique layout → that component's scoped `<style>`.

Do not use a parent scoped selector to style inside a child Svelte component.
Compose the child with props, wrap it in a layout element, or move a genuinely
shared rule into the owning template.

## Form and control conventions

- Toggle card: label/icon/description on the left, `<Toggle>` on the right in one row.
- Slider card: heading/value on one row, unwrapped `input[type="range"].transparency-slider` below, and `--slider-pct` updated from the current value.
- Number input: `TextField numeric` — textfield appearance, WebKit spin buttons hidden by the template.
- Select: use the shared `Select.svelte` component (button trigger with `aria-haspopup="listbox"`, fixed-position `role="listbox"` and keyboard navigation); never introduce raw `<select>` markup. Trigger matches settings control size/radius/colors; the list is a `--surface-bg` popover at the popover z-index with a short pop-in animation that respects reduced motion.
- Feedback: use `templates/form/Feedback.svelte` (`success` palette; `inline` for card-contained messages), dismissible by time and accessible.
- Buttons and inputs need visible focus. Never remove outline without a replacement.
- Segmented groups (theme/KDF/charset chips): 1px border, `--settings-control-radius`, active = selection-tinted.

Main-window transient tips reuse `TipKind` and the existing success/danger
palettes in `TipsHost.svelte`. Pass `"error"` from explicit failure branches
through page/flow callbacks; never select a color by parsing localized messages.
The severity repair adds no CSS variables, declarations or layout changes.

Tip body text uses `--text-primary` for legible dark/light/custom feedback.
Success/error identity stays in the existing tinted background and border;
do not lighten semantic colors with white for small message text. Measure the
rendered foreground/background contrast, not only the raw theme palette.
The fixed tip host stays content-sized up to 560px and the viewport minus
24px. Individual messages respect that width and wrap long filenames/URLs;
keep the existing 6px/12px padding, 11px secondary font and centered position.

## Fixed layer order

| Layer                                                               | Current z-index |
| ------------------------------------------------------------------- | --------------- |
| modal backdrop / dialog                                             | 50              |
| app-level security prompts (association approval, RPC side-channel) | 80              |
| transient tips / toast host (`TipsHost.svelte`)                     | 1000            |
| context menu / popover                                              | 9999            |

Use `.modal-backdrop` for the shared fixed, centered, dimmed layer at
z-index 50. App-level security prompts add `.modal-backdrop--prompt` to
select z-index 80; components own only their dialog surface.

Check the complete stacking context before changing a value; do not solve one overlap by arbitrary escalation.

## Frameless window drag regions

The window is frame-less, so chrome rows carry `data-tauri-drag-region`. Tauri (>= 2.6) reads three values, resolved by walking the composed path from the mousedown target upward and stopping at the first clickable element (button/input/select/textarea/label/summary/a, `contenteditable`, a `tabindex` other than `-1`, or an interactive `role`):

| Value   | Effect                                                                |
| ------- | --------------------------------------------------------------------- |
| bare    | self only — a click must land on this exact element, not a descendant |
| `deep`  | the whole subtree drags, except where a clickable element blocks it   |
| `false` | drag blocked here and for ancestors                                   |

Rules:

- A row whose visible area is entirely wrapped in child elements (the toolbar's three `toolbar-left`/`toolbar-center`/`toolbar-right` groups) must use `deep`, otherwise every blank stretch between controls is dead space. The hit-test still stops at the buttons and the search input, so they keep working.
- A container that is fully covered by interactive content (`.main-content`, `#settings-content`) must keep the bare form; `deep` there turns the entry list / settings body into a window-drag surface and breaks selection, text selection, and panel interaction.
- Never put the attribute on the interactive element itself — that is what makes a button drag the window.
- `tests/component-contracts.test.mjs` pins both halves of this rule (toolbar is `deep` and the only marked element; the full-surface containers stay bare).

## Style change gate

1. Identify whether the task changes the main page, settings, or a niche surface.
2. Inspect the target plus sibling components that use the same primitive.
3. Confirm token/ownership placement using this reference.
4. Search for duplicate selectors and raw colors/metrics before adding new declarations.
5. Keep markup hierarchy, keyboard focus, overflow, narrow-window behavior, and reduced/high-contrast behavior intact.
6. Run `npm run check` and `npm run build`.
7. Perform rendered/runtime comparison in dark and light/custom theme when the change affects theme-facing UI; test the target window size and a narrow size.
8. Run the documentation currency gate before commit.

Escape key action uses the existing setting-card/setting-heading/setting-icon
and heading-inline layout with shared Select and keyboard icon in Appearance Window. It adds no CSS, token, font, surface or metric; all five values reuse
existing control chrome. GroupNode consumes rename Escape and prevents a subsequent blur
commit, retaining compact row styling. Five isolated Chinese-light/English-dark/
custom desktop/320px browser cases retain the Cascadia stack, contained card/
Select widths and control/modal/menu cancellation ownership. Native WebView and desktop window lifecycle remain separate runtime gates.

ViewportMenuShell and ContextMenu cascades use explicit max-content widths,
bounded by the existing minimum/maximum widths. Moving a menu during viewport
clamping therefore cannot change its shrink-to-fit width and recursively resize
it. The shared scroll container, eight-pixel viewport margin, theme surfaces,
fonts and menu keyboard ownership retain their existing contracts. Isolated
mounted group/cascade/column menus cover content changes, viewport resizing,
End-key scrolling, child Escape, focus return and actual activation. Five
baseline theme/size cases reproduce ResizeObserver notifications; the width
fix removes them in those five cases. Seven checks on the integrated source,
including liquid-light/liquid-dark, also pass without notifications. Native
WebView remains a separate check.

# Tray controls (verified25–30 synthetic subset)

Appearance Window's three toggles compose canonical SettingToggleCard and
widgets/sliders/eye-off icons with updateGeneral and bilingual labels. No CSS,
font, metric, color, primitive or token is added. All three are gated by the
live-Windows-tray capability; unsupported desktop controls are disabled.
Six actual-component previews cover light/dark/custom at1280/320px, all eight
flag combinations, real Space toggles, synthetic persistence and containment.
Native grayscale derives only from the existing RGBA asset with alpha retained.
Real Windows/WebView/tray lifecycle remains unverified.

## Stable accessibility entry pages

The67–69 theme-token gate reuses SettingToggleCard/Toggle and action Button. EntryTable's small entry-list-pages strip uses existing --border-color, --text-secondary and --font-size-secondary; compact3px/6px padding and4px gap allow wrapping at narrow widths. The entry-title-button resets native chrome to transparent/inherited typography inside the existing title structure, preserving descriptions, columns, density, selection and global focus outline. Effective screen-reader mode renders a stable100-entry list with exposed native actions; normal virtual-window rendering stays on the same rows and styles. No new theme token aliases or palette literals are added. Actual three-theme/320px and accessibility-tree preview is pending unified verification.

# Version confirmation preference (70–72 development, unverified)

Appearance Display composes the existing SettingToggleCard with a shield icon,
bilingual label/description and updateGeneral for showDbOpenUnkVerDialog. It
introduces no CSS, dimensions, theme aliases or separate settings primitives.
Native confirmation is independent of this settings card and has no persistently
dismissing checkbox. Windows defaults to No; other platforms expose decline,
open and cancel. Actual dark/light/custom/narrow cards and native dialog focus,
layout, keyboard and default-button behavior still require unified validation.

## Command URL confirmation development (76–78)

The76–78 command-URL preference reuses SettingToggleCard/shield and the existing display section. No new semantic token, CSS declaration or primitive was introduced; EntryDetail changes are script-only and native confirmation uses the shared native dialog. Actual light/dark/custom and320px settings/component checks belong to the verifier; implementation alone is not visual evidence.

## Export post actions development (79–81)

The79–81 database controls use existing SettingToggleCard file/folder icons and settings-scroll placement. No style declaration, token or component primitive changes; page changes are script-only. Shared compact spacing and semantic tokens are retained. This is a source structural statement; actual light/dark/custom and320px rendering awaits the sole verifier.

## Scoped XML dialog theme gate (85–87 development)

XmlExportDialog composes ModalShell, Select, SettingToggleCard, Button and
Feedback with the global settings-shared.css. Its only local layout is a
min-width-zero grid with8px gap and a labeled selector with6px gap; text uses
--font-size-secondary and --text-secondary. Modal scrolling bounds height.
Database settings adds only the canonical folder toggle card. No theme aliases,
palette literals, font changes or replacement controls are introduced. Source
structure is not rendering evidence; dark/light/custom and320px verification
belongs to the sole verifier.

Scoped85–87 actual component rendering now has26 passing combined previews,
including three themes, two languages and1280/320px. Visual inspection retained
compact shared metrics/tokens without horizontal overflow; preview setup failures
remain in docs/SCOPED-XML-EXPORT-VERIFICATION.md. Native WebView remains unverified.

Group-previous-parent253–254 theme gate (development, unverified): one exact Move to previous parent group leaf is appended to the existing four-direction ContextMenu cascade using the existing undo glyph/chrome. The parent enables when any leaf is available, including a source with no sibling rearrangement. Existing root/bin/readonly/source/fixed-leaf guards remain. GroupNode and GroupTree style blocks keep their prior bytes; no token, control, dialog, setting or metric is added. Actual keyboard/touch/locale/theme/320px/short-window acceptance is delegated; see docs/GROUP-PREVIOUS-PARENT-LAYOUT.md.

Group-search-menu255–256 theme gate (development, unverified): Find in this group and Saved searches reuse existing ContextMenu rows, search/sliders glyphs, named-profile cascade and four localized action labels. No CSS/token/metric/dialog/settings primitive is introduced; the existing AdvancedSearchDialog owns editing. Exact enabled hierarchy and read-only search exceptions retain mutation boundaries. Both group style blocks remain unchanged. Current locale/theme/320px/short-window/keyboard/long-label inspection is delegated; see docs/GROUP-SEARCH-MENU-LAYOUT.md.

> Historical fixed 240–244 behavioral acceptance (2026-12-03) is recorded in
> docs/GROUP-TRANSFORM-REORDER-240-244-VERIFICATION.md. Its frozen evidence covers
> 1282 distinct frontend cases, 1498 exercised native cases plus two provider
> default opt-outs, ACL2, 20 command groups and 24 actual UI scenes/50 PNGs.
> The original full verify remains RED; the sole product build predates the
> later service activity and mover rollback repairs. Four missing fixture paths
> are integrated as exact sealed additions without replaying production changes.
> Current 245–256 combination verification, formatting and the final integration
> build remain assigned to the next unified milestone. Existing later development
> and TODO bytes are preserved; native WebView/OS/IME/provider/client limits remain.

> Bounded245–256 acceptance (2026-12-03) uses fixed ec0643cf/tree508dd1ba
> plus reviewed repairs, including integrated240. Later257+ source is excluded.
> The sole full verify stays RED;29 canonical stages were attempted,28 have
> final/supporting-source PASS and the sole historical build predates the
> subtree/ContextMenu repairs. Their final combination build is deferred.
> Coverage is1310 frontend,1507 fully exercised non-provider native plus ACL2,
> complete command24, official46 vectors/365 assertions, helper24/32 and
> actual-component16 scenes/50 passing PNGs with four manual inspections.
> Original v8 callback-absence timeouts retain RED/input/trace sources. Only
> two failed scenes rerun after real settings flush/tick; both controlled late
> ACK retirement oracles pass. Production guards and TODO bytes are retained.
> See docs/GROUP-BATCH-245-256-VERIFICATION.md for source mapping and limits.

Group-export257–258 theme gate: the existing ContextMenu supplies the export parent and two exact leaves, with existing download/lock icons; group components and both export dialogs keep their existing CSS bytes. initialScope affects the existing Select value only. No theme token, metric, layout hierarchy or alternate settings primitive is added. See docs/GROUP-EXPORT-MENU.md and docs/GROUP-EXPORT-MENU-LAYOUT.md; rendered acceptance is pending.

Entry-rearrange266–267 integration adds EntryReorder and metadata-only entry-reorder.ts, vault.reorderEntries(uuids,movement,revision,whenCurrent), exact returned complete-order/provenance validation, source/view/epoch/revision/mode-bound Page menu capture and enabled ancestor/direct-leaf dispatch. Sorted mode asks for deactivation and returns before IPC; accepted database order needs another action. Existing exclusive pending/disposal/view cleanup is shared with previous-parent. Current selection/browse/search are preserved at exact-publication completion. The compact entry-rearrange cascade replaces262 standalone previous-parent with four fixed directions plus its independent separated leaf. Product/formatter/actual-render/native/KDBX/official acceptance is delegated with257–267; no TODO is closed. See docs/ENTRY-REARRANGE-INTEGRATION.md and docs/ENTRY-REARRANGE-LAYOUT.md.

ContextMenu pointer ownership repair (frozen245–256, bounded acceptance recorded) keeps keyboard-focused cascades open when focus/scroll moves a row beneath a stationary mouse or pen. Mouse/pen hover is admitted from pointermove only at the event target's nearest submenu-anchor; nested bubbling cannot mutate an ancestor path. In this historical batch touch used pointerenter admission and ignored movement; development307 supersedes that behavior with click-owned touch toggling. Existing complete item/source/focus/scroll/disposal bodies and all previous tests remain. Six new regressions pass in the212-case affected closure; actual16-scene composition retains the original REDs and late-ACK test synchronization controls. Style bytes remain unchanged. The historical build predates this repair; the final assembled build belongs to the pending257–273 milestone. See docs/CONTEXT-MENU-POINTER-OWNERSHIP-REPAIR.md and docs/GROUP-BATCH-245-256-VERIFICATION.md.

Entry-move-group269 layout adds EntryMoveGroupDialog and the exact enabled direct entry-move-to-group leaf under entry-rearrange, with independent canMoveToGroup. Initial admitted uuid/name/path labels are captured once; later targets cannot appear. Current UUID intersection and first100 match presentation both guard Select and submit. The whole admitted list participates in name/path search; complete count over100 prompts narrower search and selected complete path uses a readonly two-row shared TextField. ModalShell/Select/TextField/Button and existing8/6px/minmax0 compact layout are reused; no theme token or existing CSS metrics change. Root supplies bounded targets, bilingual keys and source-owned Page integration; actual-component/narrow/theme/keyboard/product acceptance remains delegated. See docs/ENTRY-MOVE-GROUP-LAYOUT.md.

Entry-move-group271 Page adds the keyed captured chooser draft with copied targets and reactive local busy/error status. The exact enabled entry-rearrange/direct entry-move-to-group leaf repeats current root/raw source/view/epoch/revision admission. New chooser surface joins existing shortcut registry and view/disposal cleanup; idle stale sources retire, while all busy mutation boundaries independently refuse old owners. It shares the existing pending entry rearrangement slot, source-bound service/native transaction and exact raw-publication completion, refreshing current selected entry while retaining selection IDs/browse/search. Nine bilingual keys cover chooser,100-match display notice,empty names and preparation refusal. Page style bytes remain unchanged. Product/type/build/actual UI/native acceptance remains delegated. See docs/ENTRY-MOVE-GROUP-INTEGRATION.md.

Entry-parent-navigation273 adds only the fixed direct locate-entry-parent leaf to the existing toolbar Search cascade after Advanced search/Clear filters. Optional canLocateEntryParent defaultsfalse and shares canSearch/busy plus its own captured-source gate. Existing shortcut label and folder icon are reused; parent/other child ordering, separators, entry root menu and CSS/token/metrics remain unchanged. Root owns the common metadata-only Page navigation and source-bound callback; readonly/root/bin/browser navigation needs no write or IPC. Static ownership and theme/doc gate are recorded in docs/ENTRY-PARENT-NAVIGATION-LAYOUT.md; later actual UI/product acceptance is delegated outside frozen257–271.

Entry-parent-navigation272 shares metadata-only entry-parent-navigation.ts and captured Page owner across Ctrl+G, tree locate button and new273 Search/direct locate-entry-parent. Raw publication/root/entry UUID/revision/view/epoch are captured; exact parent/leaf authorization and busy/reload/close/surface guards precede navigation. Root maps to selectedGroup=null with explicitroot browse; readonly/bin/browser navigation is supported without IPC/data writes. Generation/source/selection/query/browse guards protect delayed reveal from newer work and disposal. Existing search/advanced query and entry selection remain; Page CSS unchanged. Product/actual UI/formatter acceptance remains delegated separately from frozen257–271. See docs/ENTRY-PARENT-NAVIGATION.md.

Group-menu settings ACK fixture boundary: updateGeneral(savedSearches) schedules120ms persistence; successful normalization publishes a new array/context and correctly retires an open captured menu. UI oracles that require an unchanged catalog must await the actual previewSettings.flush(true) plus Svelte tick, rather than two rAF alone. Two frozen245–256 failures pass that affected synchronization continuation and independently controlled held/released real synthetic set_config ACK retirement; production guards/old assertions and original RED traces stay intact. The precise v8 closing event remains untraced. Preparation-only record docs/GROUP-MENU-SETTINGS-ACK-FIXTURE-REPAIR.md is historical; executed hashes/limits are in docs/GROUP-BATCH-245-256-VERIFICATION.md. Root did no product rerun.

Expiry-find275 integration adds typed utils/expiry-find.ts, strict complete ID copying/browser calendar demo and vault.findExpiry(range,revision,requestId,whenCurrent?). Raw publication/root/active epoch/topology/revision checks bracket IPC without any database write or settings mutation. Page captures raw filter owners in a closure across the toolbar proxy, then authorizes Search/expiry/directleaf before exclusive whole-database IDs; locally reactive pending/error status reuses toolbar filter/clear and EntryTable pending. Effect cleanup cancels exact retired requests, including explicit clears/new ranges; source/view/revision/busy/filter changes refuse old results and focus. New owners retain no previous-view chain. Explicit tree/search changes clear expiry; Ctrl+G parent reveal retains global results. Both date paths bound1–9999; JS ambiguity remains a browser-only difference. Page CSS bytes remain unchanged. See docs/ENTRY-EXPIRY-FIND.md;276 layout and later combined product/formatter/native/official/actual-UI acceptance remain pending outside frozen257–273.

Expiry-find276 layout adds only Search/search-expiry and nine fixed direct find-expiry-* leaves from the typed EXPIRY_FIND_ACTIONS literal catalog. Optional canFindExpiry defaultsfalse and selectedExpiryRange defaultsnull; both ancestors and all leaves share !canSearch||busy||!canFindExpiry, and leaf checked follows only the current captured view. The existing folder-locate then separator/expiry then tags order is retained without a top-level row/dialog/settings/CSS/token/metrics change. Page275 supplies source-bound admission and three-level exact enabled dispatch. Theme gate reuses the unchanged ContextMenu clock/cascade/focus/scroll chrome; actual theme/narrow/keyboard/render acceptance is delegated with274–276 after frozen257–273. See docs/ENTRY-EXPIRY-FIND-LAYOUT.md; no broad TODO is closed.

Grouped-entry278 integration adds metadata-only utils/entry-grouped-menu.ts fixed path/unique enabled ancestor/directterminal authorization and captured Page Copy/Auto-Type admission. Entry menu captures raw vault/root/session/epoch/revision plus primary UUID, Set identity/version and copied IDs in a closure; replacements/member changes/user selection generations/busy/reload/close/disposal refuse old source. canCopyValues and canTcato supplement existing availability, advanced visibility/OTP/HOTP-readonly flags; terminal handlers/native workers/clipboard lifetimes stay the execution owners. Two localized copy/default-sequence labels and unchanged Page CSS preserve compact style. Layout277 owns menu-builder/doc; Root owns helper/Page/locales/sharedrefs, product/formatter/actual-component checks remain sole-verifier next batch after frozen257–273. See docs/ENTRY-GROUPED-MENU-ACTIONS.md; no TODO is closed. Browser copy uses current display-index primary/group membership, preserving opaque demo IDs without relaxing native mutation UUID gates.

Entry-menu277 reuses the existing ContextMenu cascades/icons/tokens without CSS or row metric changes. Copy and Auto-Type grouping reduces single-selection top-level rows16/17 to12 and multi-selection19/20 to15 (advanced hidden/visible). These are static source counts; actual theme/narrow/keyboard rendering remains queued with274–278. See docs/ENTRY-CONTEXT-COMPACT-LAYOUT.md.

Metadata-find281 reuses EntryTable/Toolbar and unchanged Page CSS/tokens/row metrics. A missing modified/size column is local to the report (190/110px default); existing title/icon/action grid metrics and normal columns stay owned by columns.svelte.ts. Narrow reports use existing horizontal columns; modified text shows localized seconds. Actual theme/narrow/short/keyboard acceptance remains delegated. See docs/ENTRY-METADATA-FIND-VIEW.md.

Find-layout282 adds two direct Search child rows, reusing clock/database icons and existing ContextMenu chrome/separators/scroll/focus. No top-level row, markup/CSS/token/spacing/setting changes. Page281 temporary columns and later actual visual acceptance remain delegated. See docs/ENTRY-METADATA-FIND-LAYOUT.md.

Metadata-report menu286 theme gate: selected Find leaves use the existing check icon pattern (inactive clock/database) while retaining checked ARIA state, labels, availability, row counts and ordinary ContextMenu chrome. checked alone does not paint a glyph in this menu because the existing checked style is scoped to column-config menus. No CSS/token/metric/shared primitive changes; docs/ENTRY-MENU-REPORT-LAYOUT-REVIEW.md retains static findings and pending actual narrow/theme/touch acceptance.

Duplicate-password-find288 integration adds typed duplicate-password-find.ts and vault.findDuplicatePasswords(revision,requestId,whenCurrent?). Complete native UUID topology/searching/preorder capture validates revision, dense nonempty groups of at least2, descending size, deterministic first-member ties, ascending member preorder and global unique membership before publishing copied IDs. Raw service publication/root/epoch/topology/active/revision plus Page source/view/filter-owner guards bracket IPC. Page shares exclusive report/expiry/tag/search cleanup, request cancellation and optional focus ownership; a local raw reactive report getter publishes results and pending/error state without blocking development UI. Existing DisplayRow group separators carry only localized group number/count, preserve native group/member order and entry interactions; ordinary columns remain authoritative. Metadata report columns/temporary widths retain their own kinds; duplicate reports display no saved sort arrow. Browser preview has no password-comparison fallback. Page CSS is byte-identical. Product/formatter/native/actual UI/official verification is deferred after frozen274–286; no TODO is closed. See docs/DUPLICATE-PASSWORD-FIND.md.

Duplicate-password-find289 menu integrates layout source936615fd via cherry-pick -x. Optional canFindDuplicatePasswords defaultsfalse; selectedEntryReport adds duplicates. The exact direct Search/find-duplicate-passwords leaf follows metadata reports before tags, using copy or current check/checked and independent canSearch/busy/capability admission. Four bilingual keys supply title/pending/failed and numbered group counts. Existing ContextMenu and DisplayRow chrome reuse approved semantic tokens and compact metrics with no new dialog/CSS. Root supplies strict native capability/source-owned Page dispatch and group presentation. Static gate only; actual theme/narrow/keyboard/touch/product acceptance is deferred after frozen274–286. See docs/DUPLICATE-PASSWORD-FIND-MENU.md and docs/DUPLICATE-PASSWORD-FIND.md.

Duplicate-group-selection291 development adds duplicatePasswordGroupIds and a closure-held entry-menu duplicateGroup owner. A current final duplicate report captures one complete unique group without password reads; the closure checks raw report owner/body plus source/view/epoch/revision and pending/error retirement across the menu proxy. Current primary/selection Set/version and full visible-member validation precede display and dispatch. The exact unique enabled direct select-duplicate-password-group leaf selects all group IDs in native order, retains the clicked primary and clears the range anchor, without write/IPC/readonly restriction or automatic editor opening. Browser/ordinary/metadata/pending/stale report menus offer no group plan. Page style bytes remain unchanged; layout agent owns count-gated menu/locale commit. Combined service/UI/source/selection-ABA/keyboard/narrow/formatter acceptance is deferred after frozen274–286. See docs/DUPLICATE-PASSWORD-GROUP-SELECTION.md; no TODO is closed.

Duplicate-group-selection292 integrates layout source04a70bd1 via cherry-pick -x. EntryMenuInput.duplicatePasswordGroupCount defaults0 and only safe integer2..100000 creates the unique direct select-duplicate-password-group leaf after entry-rearrange/before duplicate. The existing check icon and bilingual count label add one contextual row without CSS/spacing/dialog/settings changes; no writable/native requirement is imposed on selection. Page291 derives count from a complete current captured report/source/selection plan and repeats exact enabled-leaf admission before selecting. Invalid/stale/pending/ordinary views omit the action. Static theme/document gate only; actual keyboard/touch/narrow/product evidence is queued after frozen274–286. See docs/DUPLICATE-PASSWORD-GROUP-SELECTION-MENU.md and docs/DUPLICATE-PASSWORD-GROUP-SELECTION.md.

Password-quality-find295 menu uses unchanged ContextMenu compact row/icon/cascade/focus/scroll chrome; no CSS/markup/token/spacing/dialog/settings change. Bilingual column/score/hint labels distinguish the independent SecPivot estimate. Actual themes/narrow/keyboard/touch validation is delegated after frozen274–286; see docs/PASSWORD-QUALITY-FIND-MENU.md.

Password-quality-find297 reuses EntryTable/toolbar filter chrome with a temporary estimated-quality column and ascending arrow; header hint names the independent SecPivot policy, cells show compact N bit. Page style bytes remain unchanged, report width is local140px initially and clamp30..400. The sole layout agent supplies readable auto-width floors plus optional header hints separately; actual dark/light/narrow/keyboard/touch checks remain delegated. See docs/PASSWORD-QUALITY-FIND.md.

Entry-table-narrow-layout298 replaces43px automatic columns in the retained320px real screenshot with readable ID-based floors and existing horizontal scroller, while wide unconstrained columns still share available width. Title140/username110/date190/size110/path160, unknown/custom/quality-estimate140 are display-only minimums. Existing CSS/tokens/spacing/row height/focus/virtualization/stored/manual resize priority remain; optional model hint uses the existing header title. New geometry/render acceptance is delegated after frozen274–286, whose initial narrow screenshot remains unchanged evidence. See docs/ENTRY-TABLE-NARROW-COLUMN-LAYOUT.md.

ContextMenu touch gesture307 integrates source64005199. Non-touch pointermove keeps nearest-anchor hover ownership; touch enter/movement no longer opens a branch, so the existing click exclusively toggles it once. Scoped CSS, metrics, keyboard/item/source/focus/scroll/close bodies remain unchanged. The actual v4 double-toggle RED is retained; sole verifier owns touch/mouse/pen/keyboard affected continuation and latest assembled build. See docs/CONTEXT-MENU-TOUCH-GESTURE-REPAIR.md.

Similar-report312 adds copied SimilarPasswordReport membership/rank and repeated pair/center/member DisplayRows with occurrence IDs and one source-owned aggregate reportValue. EntryTable uses occurrence identity for keys/ARIA/group labels, deduplicates UUID dereference queries and retains actual entry actions. Existing separator/cell CSS bytes stay unchanged; Page/menu/temporary-column and delegated assembled acceptance follow outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-ROWS.md.

Similar-report313 integrates layout sourcef69c9c47 using cherry-pick -x. Two fixed direct Search leaves follow quality and precede tags, with independent canFindSimilarPasswords=false default, checked/check icons and similarPairs/similarClusters selected kinds. Ten bilingual keys label pairs/clusters/status/threshold counts and the temporary similarity column/center. Existing ContextMenu primitives and CSS metrics stay unchanged; Root owns exact source-bound Page dispatch and repeated-row integration. Static layout/document review only, assembled actual UI/formatter/product acceptance remains sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-MENU.md.

Similar-report314 connects both exact native Search leaves to a captured Page report with source/view/epoch/revision/filter ownership, per-request cancellation, local reactive status and guarded publication/focus. Current unique entries feed repeated pair/overlapping-center/member rows; the existing110px temporary30–400 column shows localized two-decimal f32 percentages or center labels, without saved layout/sort changes. Cluster threshold counts and all members enhance the official center summary. Page CSS stays unchanged; assembled product/formatter/selection/actual-UI/official acceptance remains sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-FIND-VIEW.md; no TODO is closed.

Similar-report316 adds a complete bounded occurrence context and source-owned physical-range selection. EntryTable forwards row IDs through click/context/Enter/accessibility paths; Page captures report/context/selection identity and deduplicates actual UUIDs for Shift ranges, refusing stale anchors. Existing entry actions and CSS bytes remain; context group IDs prepare subsequent menu selection. Actual assembled/formatter/interaction evidence is delegated outside frozen287–307. See docs/SIMILAR-PASSWORD-OCCURRENCE-SELECTION.md; no TODO is closed.

Similar-report317 integrates layout source7396e221 using cherry-pick -x. Optional similarPasswordGroupCount defaults0; only safe integer2..2000 shows the unique direct select-similar-password-group leaf adjacent to duplicate-group selection, with existingcheck icon and bilingualcount. Selection has no writable/native requirement; Root supplies captured occurrence/source/selection plans. Existing CSS/primitives/metrics remain; product/actual-UI/formatter acceptance stays sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-GROUP-SELECTION-MENU.md.

Similar-report318 connects the exact clicked occurrence group to a closure-held entry-menu plan. Exact raw report/context/rows/source/view/epoch/revision plus menu generation and selection Set/version/primary are repeated before unique enabled direct-leaf admission. Other/manual/foreign menus retire the old generation; synchronous after-close dispatch remains valid. Complete2–2000 visible unique IDs select the current pair/cluster, retain primary and clear range anchors without write/IPC/secret reads. Page CSS is unchanged; combined actual-UI/formatter/ABA acceptance stays sole-verifier outside frozen287–307. See docs/SIMILAR-PASSWORD-GROUP-SELECTION.md.

Touch-fixture321 integrates sole-verifier source4c8657cc using cherry-pick -x. The complete late-event fixture now matches the307 exclusive click contract, retains source/focus/keyboard refusal and adds open/close/leaf/disabled checks. Frozen274–286 affected49cases plus actual2touchPage scenes/6PNG pass; the pre-repair oldbuild is not upgraded. Current later source requires assembled287–307 build and subsequent308+ acceptance. See docs/ENTRY-BATCH-274-286-VERIFICATION.md.

ImportStatusDialog retains the approved small ModalShell and single settings-note
phase paragraph. It enables the shared scrollable body and outer fallback to
contain short windows; component CSS is unchanged. The shared 46px minimum body
can increase its normal single-line height, pending actual narrow/short-window
acceptance in docs/IMPORT-STATUS-COMPACT-LAYOUT.md. Its role=status/aria-live=polite uses
aria-atomic=true and no permanent aria-busy=true, allowing complete phase-text
announcements without an always-busy live region. No spinner, steps, percent
or false cancel action is introduced. See docs/NATIVE-IMPORT-STATUS-LAYOUT.md;
actual assistive technology/native WebView acceptance remains delegated.

## Temporary report column priority

Page promotes the active Modified/Size/History count/Estimated quality/Similarity criterion
to the first data track, followed by an already visible Title; remaining
ordinary columns keep relative order and widths. This is a display-only array,
including when the criterion is already visible. Missing criteria retain
report-owned widths. Ordinary visibility and saved ordering remain independent.
The existing columnLayoutOwner fixes report drag order and retires ordinary
drags crossing into a report; resize, sort exit and context-menu paths remain.
Both component style blocks, readable width floors and horizontal scroller
are unchanged. Actual narrow/theme/product acceptance is delegated; see
docs/ENTRY-REPORT-METRIC-LAYOUT.md.
Owner or displayed-column-order changes also retire current drag/resize through
an untracked cleanup effect. Detached callbacks remain retired across owner/
order ABA, and resize releases capture/restores the grid. Width changes alone
do not trigger this effect; see docs/ENTRY-REPORT-COLUMN-GESTURE-RETIREMENT.md.

Column drag movement/release/cancellation are limited to the captured pointer
ID. Owned pointercancel retires listeners/visible drag state without reordering
or saving; normal owned release keeps its existing commit path. Resize rules
remain unchanged. See docs/ENTRY-COLUMN-DRAG-CANCEL-REPAIR.md; product and
actual-pointer acceptance remain delegated.

History-count lookup adds one fixed direct Search leaf with independent default-off
capability and checked state, reusing existing clock/check icons and menu chrome.
The existing History column leads its temporary report with an 80px initial
width when hidden; existing visible widths and saved layout remain independent.
No component CSS or theme token is added. See docs/ENTRY-HISTORY-COUNT-FIND.md;
actual narrow/theme/keyboard acceptance belongs to the next assembled batch.

Settings/toolbar grouping theme gate (development): shared
`.settings-scroll` keeps its grid/scrollbar behavior, centers a
`--settings-content-max: 864px` column with wider side padding (top padding
14px→16px, bottom 48px→44px) and tightens to a 4px grid gap; `.setting-card`
uses `padding: 9px 13px`, `.setting-heading strong` uses `line-height: 1.2`,
`.setting-heading p` uses a 4px top margin with `line-height: 1.35`,
`.transparency-slider` uses a 10px top margin, and a direct card-child
`.radio-group` uses `margin-top: 10px`. New
`.settings-group-heading`/`.settings-group-description` use existing
`--text-muted`, `--text-faint`, `--border-subtle` and `--settings-note-size`
tokens with no raw palette value or parallel token; the heading uses
`margin: 0 2px`/`line-height: 1.25` and the description uses `margin: 0 2px`/
`line-height: 1.4`. The data-editor font card groups family, size unit and
pixel size into responsive `.font-controls` fields; the wide custom-family
detail and the point-size detail follow their owning field in DOM order,
sitting beside it when width allows and wrapping when tight, with actions
before helper text so visual and keyboard order agree while four style toggles
use an auto-fit grid and Reset wraps to the trailing edge. No flex `order`
moves a focusable control across another. Outside `.font-controls`,
`DisplayFontSettings` keeps its stacked rows and uses the shared detail
action-row and detail-to-row spacing guards. These font rules reuse existing
colors, radii, control heights and semantic tokens. AppToolbar full-mode
dividers now render only when a later visible button follows on the same side,
and default divider/order sets moved to grouped values (see
`data-contracts.md`); AppToolbar's pinned style block is unchanged (same SHA-256
guard). The later bottom-up settings regrouping changes grouping, navigation,
labels, and control placement without modifying these CSS primitives or
metrics; see docs/SETTINGS-GROUPING-REDESIGN.md and
docs/SETTINGS-TOOLBAR-GROUPING.md.

KeePass proxy settings (Integrations → Proxy) reuse existing settings
primitives: RadioGroup, TextField, Button, `.setting-card`, `.setting-row`,
`.setting-heading`, `.setting-icon`, `.setting-row-input`, `.settings-note`
(with `.warn` for unreadable-credential and limitation notes), and
`.settings-scroll--stack-rows`. ProxySettingsPanel adds only two scoped
layout-only helpers (`.proxy-credential-row` top margin and
`.proxy-secret-actions` flex-end alignment); no new theme tokens, palette
values, colors, radii, control heights, or typography are introduced. Shared
settings CSS bytes are unchanged. See docs/KEEPASS-PROXY-SETTINGS.md.
