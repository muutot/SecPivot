# Similar-password pair and cluster finders — development310

Native `find_similar_passwords({sessionId,revision,requestId,mode})` accepts only
`pairs` or `clusters`. It reuses main-only source/lifetime/revision admission,
active-end and caller-drop cancellation, the shared search request slot and exact
request retirement. The complete raw topology309 is accepted before password
reads; inherited searching determines membership, current exact `<TAN>` titles
and empty expanded values are excluded. Quality-check and expiry flags do not
add exclusions. Passwords expand through the read-only report context, including
its explicit remaining NonActive limits. There is no vault/settings/history/time
write, save or browser password fallback. The original310 commit alone was not
a user-facing feature. Development311–314 supplies service, copied metadata,
menu and source-owned repeated list integration; assembled acceptance remains
pending (see docs/SIMILAR-PASSWORD-FIND-VIEW.md).

Pair scores use classic insertion/deletion/substitution Levenshtein distance
over UTF-16 units with single-precision `1 - distance / max(lengthA,lengthB)`.
Equal expanded passwords are excluded; unequal zero-similarity pairs remain.
Every eligible pair is evaluated, with a bounded heap retaining the strongest
`max(n/2,20)` pairs rather than collecting the entire quadratic list. Ordering
is descending score then preorder pair identity; official same-score List.Sort
instability is an explicit deterministic presentation difference. Only canonical
UUID pairs and scores leave native memory.

Clusters use the complete symmetric similarity matrix, zero for self/equal
passwords, and center weight `sum(s/(1-s))`. Centers descend by weight with
preorder ties. Each center includes every distinct member with similarity strictly
greater than50%, sorted by score/preorder, and returns exact strict >90/>70/>50
counts. Centers with no members are omitted; at most `min(max(n/2,20),n)` centers
are returned. Overlapping centers/members are retained, as in the inspected
official center-based method; these are not disjoint transitive edit-distance
groups. A centrality aggregate is returned for source-bound ordering validation.

Bounds: at most2000 nonempty eligible passwords,4096 UTF-16 units each,100000
returned cluster members, shared2s cooperative time/2M steps/64MiB admission and
full100000-object raw topology limits. Matrix allocation is charged before
construction, with at most4M f32 cells; every DP cell and pair/matrix/member step
checks cancellation. Any bound/failure rejects the whole result; there is no
silent prefix of analyzed passwords. Input strings/UTF-16 vectors, two DP rows,
matrix and weights are zeroizing. Password vectors drop before sorting/UUID
projection; no values/digests reach DTOs/logs/renderer/config. This does not claim
a hard scheduler deadline or complete process/allocator erasure.

The read-only official EntryUtil.GetEntryPasswords, pair/cluster methods and full
TextSimilarity.LevenshteinDistance establish the behavior; no official code or
resources are distributed. Native numeric/order/threshold/UTF-16/equal/TAN/search
and complete command/ABA/cancel/refusal/cleanup/rollback regressions remain assigned
to the sole verifier after frozen287–307. Root performed source/Git review only,
without product commands or formatter. Full SprEngine/platform/client/UI and
quality-model parity remain open; no TODO is checked.

## Frontend admission — development311

The typed `vault.findSimilarPasswords(mode,revision,requestId,whenCurrent?)`
service captures the active native session, epoch, topology generation, raw vault
publication, root and revision. Optional Page ownership is checked before and
after IPC. Only fixed modes and UUID-v4 requests are accepted. The complete
metadata-only topology context excludes exact current TAN titles and disabled
searching, without reading passwords or approximating expanded emptiness.

`copySimilarPasswordFindResult` copies explicit metadata fields only. It rejects
sparse/wrong-mode results, ineligible identities, duplicate pairs/centers/members,
nonfinite/out-of-range scores, wrong native f32 ordering, invalid preorder ties,
self edges, oversized results and inconsistent strict threshold counts. Returned
center edges must be reciprocal with the same normalized f32 score; overlapping
clusters remain valid. Public metadata cannot establish expanded emptiness or
recompute complete centrality, so this gate makes neither claim.

The service publishes no secret state, browser analysis, settings or database
mutation. UI/menu remain subsequent development; frozen287–307 evidence does not
cover311. Root completed source/Git review only, with product/formatter/actual-UI
acceptance deferred to the sole verifier. No TODO is closed.
