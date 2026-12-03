# Temporary report column width (284 development)

The metadata reports append a missing Modified or Size column without changing
saved visibility.281 initially sent every resize through the ordinary column
state callback. That changed a hidden column width and saved layout while the
report kept rendering its fixed190/110px default, so the temporary column did
not retain the width chosen by the user after pointer release.

Each published EntryReportView now owns a reactive columnState.width with the
same190/110px initial values. Page uses this width only for the temporary
column. Its derived resize callback captures the exact report owner and column
ID, validates the live source before updating, and applies the existing30–400px
limits. It returns false to keep that interaction out of saved layout. Explicit
resizes of ordinary visible columns retain the existing update/save behavior.
Closing, replacing or retiring the report releases the temporary width. Opening
a new report starts from its own default even for the same report kind.

EntryTable's optional columnLayoutOwner resets manual grid overrides when a
report is replaced. Each resize gesture captures its resize and save callbacks
at pointer-down. Pointer-up cleans up the gesture before refusing a replaced
resize callback; an old report cannot commit a width into a new callback or
trigger its layout save. Return false from oncolumnresize means the caller
handled a local width and no layout save is requested. Existing callers that
return void still save normally. Cancellation/destruction retain the existing
listener/cursor cleanup. Automatic grid sizing and shared narrow-column
scrolling remain available.

Theme gate: the existing table grid and resize handle are reused. No token,
CSS block, row metric, control or menu row is added. Page and EntryTable style
blocks are byte-identical to283. No credential, field value or database write
is involved. Root performed static source/doc/Git review only.

The sole verifier owns formatting, contract/type/build and actual resize
acceptance in the assembled274–286 batch: both report kinds, persisted-visible
versus temporary columns,30/400px bounds, hidden-column preferences and save
counts, repeat/replace/clear/source retirement during a drag, auto-size on/off,
keyboard menu opening and320px/1280px themes. Product/visual acceptance is
pending; no TODO is closed from this source change.
