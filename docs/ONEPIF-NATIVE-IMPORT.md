# Native 1PIF file import

Development source, 2026-12-05; final assembled verification is pending.

The 1Password 1PIF menu now sends a selected path and optional provider display
name directly to `import_1pif_file`. Reading, parsing and entry preparation run
in a bounded native worker. Only generic progress phases, the imported item
count and the masked destination state return to the renderer. The menu no
longer calls `read_text_file`, `parse_1pif`, group creation or bulk row IPC.
The legacy parser command remains available for compatibility.

The command requires an originating session and captures its native lifetime
and target group before file I/O. It resolves that origin again before applying
the complete plan. A parked origin may receive its own import; closing,
reopening or replacing its database rejects the old plan. Missing groups and
read-only sessions are rejected before reading and before publication. Ordinary
edits in the same surviving session remain compatible with the deferred import.
The renderer captures its view, operation, session epoch and source for picker,
progress and feedback ownership, using the existing native import primitives.

The filesystem extension must be `.1pif` regardless of the supplied display
name. Android document URIs require a display name with that extension. The
extension is a format filter, not path authorization. The adapter reads at most
8 MiB into a Zeroizing buffer; invalid UTF-8 fails closed. A conservative scan
before JSON allocation bounds all nonempty nonseparator records to 8192,
structural tokens to 262144 and nesting below 64. It is not a JSON validator.
The existing owned parser supplies duplicate-key, schema, website and
whole-document validation. Prepared rows allow at most 4096 custom fields per
item, 65536 custom fields in total and 64 MiB of mapped text including names and
source archives. These are bounded admission limits, not total process memory
estimates.

Native preparation moves each mapped string and protection flag into its owned
plan without serializing credentials or copying through JSON DTOs. The plan's
Drop clears its field strings and custom names/values on completion or failure;
the existing parser rows also clear their remaining owned values. This is a
local ownership claim, not complete framework or process memory erasure.
Standard and Windows OpVault mappings, protected raw Source Item records,
website occurrences, collision-safe field names and OTP behavior are retained.
Folder hierarchy and attachments still fail closed; source password history
remains protected data rather than fabricated complete native history.

All accepted active items enter the captured destination group as one flat
transaction through the existing entry candidate publisher. Fresh entry IDs,
protection, destination settings, rollback of database/revision/cache/pending
reload and no automatic save use that publisher. An all-trashed valid source
returns zero items without a mutation. No extra import group or archive entry
is introduced. No setting, locale key, markup, CSS token or control metric changes.

Root prepares four complete native mapping/publication/resource/rollback groups,
two real-command worker/origin groups and seven complete frontend menu/picker
and cancellation groups. The shared status fixture gains the native route in
its existing rejection matrix; the session-publication fixture adds a full
close/replacement group. All original parser, status and publication test bodies
remain, with only the two status route catalogs and one dispatcher case extended.
Root performs source/Git review only. The sole verifier runs formatting and
these groups with the later 1PIF/1PUX/metafile/layout composition, then builds
that final product once. Real exports, native WebView/selector and Android
provider/APK evidence remain open; no broad TODO is checked.
