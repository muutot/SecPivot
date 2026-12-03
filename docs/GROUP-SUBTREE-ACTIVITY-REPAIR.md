# Subtree expansion activity repair (245–256, unverified)

The frozen source is `ec0643cf10038bb9c6b9e222463725e5f451c7bd`, tree
`508dd1ba93094a80ca06014163c61d92d72dd24d`. The original frontend continuation
reported `Unexpected stale-source mutation set_group_subtree_expanded/offer/aba`
in `tests/group-batch-services.test.mjs:232`. Preserve
`group-batch-245-256-gate-20261203-v1/unexecuted-test-frontend.log`, SHA-256
`a0d3545a146db7d5c9f110667b163e65866e0542dd06b0c361813d8a1b8282ef`.

`vault.setGroupSubtreeExpanded` now captures the existing `topologyRevision`
before its first await and requires equality in its existing admission
predicate. A completed A→B→A can preserve the session content epoch, active ID,
revision and a still-true callback; the successful topology transitions change
this generation. Initial admission, the returned expansion offer and the native
delta all retain their existing checks. A changed generation follows the
existing `GROUP_EXPANSION_CANCELLED` refusal before mutation or publication.

Only two production lines are added to this method. Existing argument,
source/epoch/active/revision/caller, complete scope, origin token, exact delta,
count, persistence status and publication guards retain their bodies. Browser
display-state behavior and the existing native display-state command contract
are unchanged. Other services, Page, group components, dialogs, native commands
and later 257–262 features are outside this correction.

The strict original ABA assertion is retained unchanged. This repair agent ran
no product tests, checks, builds or formatters. Static review does not establish
acceptance; the sole verifier owns affected continuation and matching-source
evidence. The original failed full gate and original frontend failure remain
separate records. No broad TODO is checked.
