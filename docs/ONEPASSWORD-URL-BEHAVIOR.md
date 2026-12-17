# 1Password per-website behavior stays unmapped

Decision (2026-12-18): 1PUX `overview.urls` records keep their archived URL,
label and metadata fields, but SecPivot does not map them to per-website
auto-fill or matching behavior.

The official 1Password 1PUX format page
(<https://support.1password.com/1pux-format/>), retrieved on 2026-12-18,
documents `overview.urls` as an array of URL objects where each object contains
a label and a URL string. It does not document an exported per-website behavior
setting. The importer therefore does not guess a field name or reinterpret
unknown attributes as a policy.

This also matches the native website rules: SecPivot's KPRPC accuracy and
`blockedURLs` veto are entry-wide, while 1Password scopes behavior per website.
A direct mapping would change matching scope and could broaden where
credentials are offered. Every source record remains available in the
protected `1Password Website N Metadata` and `1Password Source Item` fields for
a future importer if 1Password publishes a documented encoding.

Prepared native coverage is recorded in
[ONEPUX-WEBSITE-FIELDS.md](ONEPUX-WEBSITE-FIELDS.md) and
[ONEPUX-WEBSITE-METADATA.md](ONEPUX-WEBSITE-METADATA.md). Real 1PIF/1PUX
exports and the native picker remain a separate real-device check.
