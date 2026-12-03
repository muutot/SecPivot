# Later group service activity guard propagation

This separate later-scope correction starts from Root development source
`aad34a2034f4337e1ed4d188c3782afce45861b6`.
Its explicit dependency chain retains two frozen source repairs with
`git cherry-pick -x`:

- `93187747743004a5ad4a1a2c54ddf04b0abdbeee` becomes
  `565c373c9dfdb302d889df2ad303f074304be813` for the independent reorder
  service topology guard.
- `5572b80eb91e856e7f217b31bfa6e8684dc55103` becomes
  parent `6555da16f2cd503d1cd2f9d4bde00a184c33f141` for actual staged-reload
  ownership rollback in the complete mover.

Reference-only cherry-pick conflicts retain both Root's existing independent
notes and the exact incoming repair paragraphs. Production changes preserve
their original minimal guard/ownership statements. Root already integrating
the original source repairs should apply only this later correction, rather
than also replaying these dependency copies.

The correction adds the existing topology-generation capture and equality
requirement to `vault.duplicateGroup`, `vault.sortGroups` and
`vault.moveGroupPreviousParent`. Each service captures before its first await
and uses its existing admission closure initially and after offer, strict
settings flush and native completion. A completed registry transition,
including active A-to-B-to-A with the same original session epoch, independently
refuses the stale action or publication. No page callback is required for that
service-level refusal.

Session/epoch/active ID, optional caller, original raw publication for previous
parent, revision and lifetime/strict-flush/result checks remain intact. The
previous-parent mover inherits the explicit staged-reload rollback dependency;
it still changes provenance/parent/location only through its existing complete
transaction. No global generation mutation, new state/setting, DTO/IPC,
native command, markup or CSS change is added by this later correction.

The original frozen reorder-service direct ABA RED and staged-reload native
FAIL are recorded in GROUP-REORDER-ACTIVITY-REPAIR.md and
GROUP-MOVER-RELOAD-ROLLBACK-REPAIR.md. Those failures prove the frozen-source
defects; they do not constitute new passing or failed execution of these three
later services. Frozen 240–244 acceptance excludes this entire later source.

The repair agent performs static source/diff review and Git integration only.
The related later feature batch must be assembled before the sole verifier's
unified checks. No local product/build, Cargo, UI or formatter runs, no TODO
completion and no later acceptance are claimed.
