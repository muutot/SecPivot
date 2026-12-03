# Auto-Type insertion parameters (development224, unverified)

buildAutoTypeSequenceInsertion(id, parameter?) accepts only an exact fixed
insertion-catalog ID. Standard fields reject supplied parameters. Fixed special,
function and numeric-keypad keys permit an optional safe integer count0–4096;
omitting the count means one. One retains the short `{KEY}` spelling, while zero
and other counts emit `{KEY N}` for the bounded native planner from unit223.

The two timing IDs retain their existing defaults1000/200ms. A supplied safe
integer0–2147483647 produces `{DELAY N}` or `{DELAY=N}`, preserving the difference
between a single pause and the following per-key interval. This editing range is
within the existing native unsigned delay range. No range value is silently
clamped, rounded or coerced. Unknown IDs, extra field parameters, null, strings,
nonintegers and out-of-range values throw a static error without source text.

This utility handles source configuration only, without reading entry fields,
parsing/resolving the complete draft, executing input or changing a database.
The final complete literal still passes the existing UTF-8/selection boundary
checks before insertion. Bilingual parameter labels and range hints are present;
the shared dialog's compact parameter controls are integrated in unit225.

The sole verifier owns builder type/range/default/zero checks, numeric draft
preservation, actual caret/selection insertion and theme/narrow-window checks
on the final assembled batch. Root has not run product checks or a formatter.
No broad Auto-Type or visual-layout TODO is closed by this implementation.
