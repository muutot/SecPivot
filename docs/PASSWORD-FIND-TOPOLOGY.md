# Shared password-report topology — development309

`password_find_rows.rs` owns the complete iterative raw topology walk used by
duplicate and quality reports and the upcoming similar-password finders. Source
revision/admission still precedes capture. Pending history and100000 group/entry
limits, nil/duplicate IDs, exact parent ownership, full reachability/counts,
inherited searching, searching-enabled recycle descendants, preorder and shared
cancellation/time/text/step budgets retain their complete existing bodies.

Static comparison found the two prior complete walk bodies identical after only
normalizing their operation-specific error prefixes. The extracted helper accepts
those same fixed error strings, preserving callers' public errors. Budget
construction now precedes the inexpensive object-count preflight; it still
precedes all iteration and password reads. Rows retain only IDs/search/bin policy;
no titles, tags, history, paths or passwords are copied for capture. The callers'
complete expansion, eligibility, digest/estimate and result-ordering bodies remain.

This is preparation for full pair/cluster reports, not a new claimed UI feature.
It is outside frozen287–307. The sole verifier will exercise old duplicate/quality
regressions and complete malformed/deep/cancel/refusal topology cases with the next
combined batch. Root reviewed source/Git only; no product command/formatter ran
and no TODO is checked.
