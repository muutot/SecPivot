# Advanced search ranges139 (bounded composite verified)

The advanced dialog has transient Current view / Entire database / Selected
group choices. Selected group is available only when an actual group was
selected at opening; its captured name is shown, and searches include descendants.
Changing the draft range does not change the list until Apply. The page checks
that the captured group still exists before applying and refuses stale/deleted
group targets rather than falling back to the entire vault.

Entire database selects the existing virtual All entries scope; the existing
recycle-bin exclusion and effective group-search settings remain authoritative.
Selected group uses the existing subtree pipeline, including an explicitly
selected recycle-bin subtree when its search settings permit it. This scope
switch affects only the currently open database, with no cross-vault search.

Range is not serialized in AdvancedSearchQuery, named profiles or last-used
options. Local Reset changes search switches only. Cancel leaves scope/filter
unchanged; Clear clears conditions within the current browsing scope. Applying
clears the old toolbar text and installs a copied query. The dialog waits for
the page's acceptance before writing last-used options or closing, so a refused
Apply leaves both the draft and preferences intact.

The compact shared RadioGroup/label/settings-note retain existing tokens and
sizes. The139–152 composite executes actual page range/subtree handlers,
controllers and full filter against public and native ID candidates. Browse/
selection independence, deletion refusal, descendants, database bin exclusion,
explicit bin subtree and cancellation pass. Actual localized controls render
across five themes at1280/320px. See SEARCH-MENU-REGEX-VERIFICATION.md for hashes
and platform limits. No broad TODO is checked; later153–165 is separate.
