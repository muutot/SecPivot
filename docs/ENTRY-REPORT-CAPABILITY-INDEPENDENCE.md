# Independent metadata report availability (285 development)

281 shared the captured source/filter target used by expiry queries. Its source
capture also required expiryFindContext, so a complete valid metadata report
could be disabled by unrelated expiry/search-membership metadata.280 intentionally
reads only IDs, ownership, modified time and size; report availability must
follow that complete report contract rather than the expiry search contract.

The shared target now captures a valid raw publication/root/revision/view/epoch
and current filter owners without requiring expiry membership. Metadata report
menu/dispatch/publication still require the relevant independently complete
report and all existing source/filter/command-surface guards.

Expiry availability remains separate: the visible menu, after-close exact
Search/expiry/leaf authorization and applyExpiryFind all require the current
complete expiryFindContext. A direct call with missing expiry context returns
before clearing filters or publishing a pending view. Strict native result
membership and browser calendar/ID handling are unchanged. One unavailable
report does not disable another complete report or offer a partial result.

No UI markup, style, setting, database write or new command is added. The shared
capture name is retained to keep existing captured-menu wiring stable. Root
performed static source/Git/doc review only. The sole verifier owns tests,
formatter/type/build and actual independent menu-state acceptance in the next
assembled batch: valid report plus rejected expiry context, independent malformed
modified/size, direct expiry refusal with unchanged prior filters, source/view/
selection/filter ABA and ordinary valid expiry queries. No TODO is checked.
