# Configure Columns attribute fixture repair

This independent preparation commit starts from complete Main
`b151668708ebe212fcfbf8d47d07146ae6405b48`. The current detail/view verification
batch remains separate and excludes Configure Columns.

Static review following the detail fixture's original AST failures found the
same array-only assumption in the prepared pagination-label fixture. Installed
Svelte's primary Attribute declaration admits both a single ExpressionTag and an
array of text/expression tags. The actual unquoted pagination aria-label can use
the single-tag form; the former `.value.length` and `.value[0].expression` reads
would refuse it before observing translation arguments.

The fixture now normalizes a single Attribute value to one item while retaining
an existing array unchanged. All seven original groups and assertion meanings
remain: unique navigation and aria-label, exactly one complete label expression,
actual CallExpression type, full production expression slice and first/middle/
final-page `{page, pages}` translation arguments. Unknown nonexpression values
still fail the existing CallExpression admission. Complete production function
and Svelte markup admission remain unchanged; no source is substituted or
truncated. This is a static preparation repair, not an executed Columns result.

Only `tests/entry-columns-dialog.test.mjs` and this document change. Product
components, Page, controller/helpers, locales, shared references, TODO and
user-protected paths are untouched. Source and static Git review are performed;
no product parser, test, formatter, check, build or Rust command is executed.
Root integrates the complete English gitmoji commit with `cherry-pick -x`.
The sole verifier runs this complete seven-group fixture with the later assembled
Configure Columns batch and retains the separate original detail RED evidence.
