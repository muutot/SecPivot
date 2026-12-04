# Compact Configure Columns dialog

`EntryColumnsDialog.svelte` supplies the view for Root's Configure Columns
integration. Props contain only column ID, localized label, visibility and width.
The component captures a complete local draft once with `untrack`; later props
cannot replace that transaction. It never reads entry values, invokes native IPC
or writes settings. Root owns the catalog, source guards, safe application and
the final close after an accepted apply.

Each row has its full global position, wrapping name/ID, a shared Toggle, numeric
TextField and two shared Button/AppIcon move controls. Moving Up or Down swaps
the adjacent item in the complete draft, including neighbors excluded by search
or located on another page. Search matches ID/label case-insensitively and only
changes display. At most 100 matches are mounted; total, matched, shown and page
range are exact. All columns remain accessible through complete pagination.

Widths are literal decimal integers from 30 to 400. Only the exact `title` ID
also accepts 0, preserving the existing automatic-width sentinel. Input stays
local and invalid text is retained. Every invalid width blocks Apply, including
hidden columns, search-excluded columns and later pages. Inline feedback names
the first invalid column and the complete invalid count. Malformed/duplicate
source catalogs refuse application. Apply serializes the complete global draft
as copied `{id, visible, width}` objects, omitting labels and input text.

Cancel and the shared Escape path invoke only `onclose`; they never call Apply.
The transaction ends after one apply or cancel callback. Disposed/finished
handlers refuse later edits, moves and callbacks. A moved column follows its new
page and receives guarded focus after Svelte's tick. Fixed data selectors compare
IDs as strings, so unusual IDs cannot alter a CSS selector. Source/list/lifetime
checks refuse late focus. Only the nearest shared modal body scrolls for reveal.

The existing large, scrollable ModalShell owns surface, header/footer, focus,
Escape and short-window overflow. Toggle, TextField, Button and AppIcon retain
their own control chrome. Scoped rows use existing text/border/font metrics and
shrinking tracks. At 480px and below names occupy a full row and controls occupy
the next row. Long names/IDs wrap anywhere; pagination and footer actions wrap.
No shared primitive, theme token, card surface or control metric is introduced.

Root supplies `colconfig.title`, `description`, `search`, `width`, `widthHint`,
`invalidWidth`, `moveUp`, `moveDown`, `count`, `previousPage`, `nextPage`, `pages`,
`pageRange` and `empty`. Count placeholders are `{shown}`, `{matched}`, `{total}`;
page range uses `{first}`, `{last}`, `{matched}`; the pagination navigation label
passes one-based `{page}` and total `{pages}`; invalid width uses `{label}` and
`{count}`. Apply/Cancel reuse existing common labels. The markup fixture executes
the complete actual navigation label expression for the first, middle and final
page, observing its translation arguments so placeholders cannot be omitted.

`tests/entry-columns-dialog.test.mjs` prepares seven groups using unique complete
production TypeScript declarations and actual Svelte markup. Synthetic inputs
cover one-time metadata copying/forbidden value getters, malformed catalogs,
integer bounds/title sentinel, complete search/page/global move order, hidden
and off-page invalid widths, once-only complete apply, cancel/disposal and
source/list/lifetime focus retirement. The focus seam is a synthetic local DOM
observation; no OS input, clipboard, vault or provider is touched.

Only source/static Git review is performed by this development agent. The sole
verifier must execute these with Root's final catalog/controller/locales and the
batch's single build. Actual dark/light, English/Chinese, 320px/short-window,
large-font, long-name, 100/101-row page boundary, filtered adjacent move,
off-page invalid-feedback, keyboard/focus and Apply/Cancel/source-retirement
scenes remain pending. Structural helpers do not prove rendered geometry,
settings persistence or native WebView behavior. No broad TODO is checked.

This columns unit belongs to the next development batch after the frozen detail/
topmost batch. Root owns shared references and must add final component/catalog/
controller ownership to `project-structure.md`, compact layout to `css-theming.md`
and its applicable settings/data contracts. This agent changes only the new
component, its independent prepared fixture and this document.
