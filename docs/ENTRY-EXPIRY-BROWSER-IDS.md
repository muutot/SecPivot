# Browser identifiers in expiry lookup (279 development)

The bundled demo uses opaque IDs such as ent-proton and grp-email. The earlier
expiry view reused the strict native previous-parent membership context, which
refused these IDs and disabled every demo range before execution.

buildBrowserExpiryFindContext now uses the bounded complete group preorder and
copies only entry/group ownership IDs. It refuses missing, sparse, duplicate,
wrong-parent, oversized, empty or control-character IDs and invalid searching
flags before returning any result. IDs are at most128 characters; groups and
entries each remain bounded to100,000. No passwords, previous-parent metadata,
history, custom field values or OTP sources are copied or resolved.

Page uses this context only outside Tauri. Native Page admission, service
validation and default result copying retain the original strict UUID context;
native mutations and the bundled demo identities are unchanged. The result
copy function accepts only the root/entries membership shape, still rejecting
wrong revision, unknown IDs, sparse arrays and duplicates as a complete result.
Browser lookup shares its one context walk. UTC calendar-to-local-day-end
conversion also refuses local or UTC year overflow outside1–9999.

Page CSS bytes remain identical. This is static development evidence, with
product/formatter/runtime acceptance delegated to the next combined batch after
frozen257–273. The verifier should use the actual bundled demo, exercise all
nine ranges on synthetic expiry metadata and retain strict native UUID refusal,
metadata-only getters, malformed topology and date-boundary assertions. Browser
Date ambiguity and native WebView/platform parity remain open. No TODO is closed.
