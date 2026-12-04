# 1PUX per-website source identity and metadata (development, unverified)

Each native 1PUX `overview.urls` occurrence now has four protected custom fields:
`1Password Website N URL`, `Label`, `Source` and `Metadata`. The original URL and
Label fields keep their exact names/order/raw values. Source records the full
`accounts[a].vaults[v].items[i].overview.urls[u]` archive position; repeated item
UUIDs in separate accounts/vaults cannot alias this origin. Metadata retains the
complete JSON website value, including nullable labels, unknown attributes,
source IDs and any exported future behavior data. Labels are not field names or
native policy controls.

The mapper adds these fields with the existing allocator before source sections.
Colliding section fields remain separate under the existing suffix convention.
All four fields use protected KeePass Values and the existing masked snapshot
and explicit protected-field getter. Metadata serialization uses the existing
Zeroizing JSON helper. The complete protected Source Item and Export Data archives
remain; no plaintext row or new IPC/schema/settings surface is added.

At most 128 website occurrences per entry are admitted before field expansion.
All values also use the existing aggregate text/field plan budgets. Preparation
refuses as a whole before destination mutation. The existing primary URL behavior
is preserved: a nonempty explicit `overview.url` wins; otherwise the first source
occurrence supplies it, including an empty first occurrence. The importer does
not trim, deduplicate or merge source URLs.

These fields preserve exported facts. They do not infer matching rules from
unknown properties or absent account behavior settings, create WebsiteRuleSet,
or represent password-only source history as a complete native historical entry.
Source rule interpretation, complete source history and real 1Password exports
remain broader compatibility boundaries.

Three complete native groups are prepared for exact metadata/null/raw values,
collision/protection/masked IPC/encrypted temporary KDBX reopen/explicit getter,
cross-account/vault/item source positions and the 128/129 occurrence boundary.
All original native test bodies/oracles remain, with one existing direct private
mapper call supplying its new source path. Root executes no tests, compiler,
formatter, build or product UI. The sole verifier accepts the assembled later
1PIF/metafile/1PUX composition once, after complete entry-exchange acceptance.
Any real failures go to an independent repair agent; broad TODOs remain partial.
