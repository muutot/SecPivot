# Whole-database metadata find reports (280 development)

The official MainForm.OnFindLastMod/OnFindLarge actions call complete
EntryUtil.FindLastModEntries/FindLargeEntries methods. Both list every current
entry in the recursive root, including recycled, expired, TAN and search-disabled
entries. Modification sorts descending using TimeUtil.CompareLastMod(..., true);
size sorts descending using PwEntry.GetSize(). Neither uses keyword search flags.

entry-metadata-find.ts builds the two reports from the current published snapshot.
The existing native serializer already publishes whole-second UTC modification
metadata and GetSize accounting (fields, attachments and nested history). The
new helper reads only UUID/group ownership, modified and size, with one complete
bounded preorder. It never resolves field values, reads password/OTP/REF data,
traverses historical values or starts native I/O. Groups and entries are each
bounded to100,000; duplicate/sparse/wrong-parent/empty/control-character or
oversized identifiers refuse the complete context. Opaque demo IDs remain valid.

LastModified accepts exact valid Gregorian YYYY-MM-DDTHH:mm:ssZ in years1–9999.
Missing dates and the official legacy unknown interval2999-12-27T23:59:59Z through
2999-12-29T23:59:59Z with minute/second59 sort last. A malformed date refuses only
the modification report. Size requires complete nonnegative safe-integer byte
metadata; missing/negative/fractional/unsafe values refuse only that report.
The bundled demo has no size, so its large-entry action remains unavailable;
no estimated field or secret sizes are invented. Empty valid roots return two
empty reports. The reports retain only copied IDs and ordinal ranks.

Stable equal-key preorder is a SecPivot enhancement over the official unstable
List.Sort. Absent-date handling is explicit; subsecond distinctions are outside
the existing snapshot serializer's precision and are not claimed. These reports
show all current entries, rather than a threshold or top-N subset. Full History
Events and password quality/similarity reports are independent features.

Page281 will own source/session/revision/epoch capture, exclusive filtering,
flat report ordering and temporary modified/size columns. Layout282 owns two
fixed direct Search leaves. Existing preferences and database state are not
written merely to open a report. Source replacement, busy/reload/close and
explicit filter/navigation changes must retire a report; direct Ctrl+G may
reveal a selected entry's parent while retaining its global result list.

On2026-12-04 this is static development evidence. The sole verifier should use
actual published/native size metadata and the bundled demo, run complete
metadata-only getter/topology/date/safe-integer matrices, compare the complete
pinned official bodies and exercise Page/menu source ABA plus actual compact
narrow/short/theme/keyboard rendering in the next combined batch. Root ran no
product tests/check/build/formatter. No broad TODO is closed.

Pinned source SHA-256 from local read-only official checkout:

- KeePass/Util/EntryUtil.cs: 74c7ceebcb62343f995974c9ee5e86724deb9060684af2c9b59a158d5069a6ce
- KeePass/Forms/MainForm.cs: 0487d4339a241bae4c360b964f14d2367a778f479b6dd855affb229811a65153
- KeePassLib/Utility/TimeUtil.cs: 76ebc4b9e0b11f03919835071804c2991cea0db7601a72fc5a58ace8f175f570
