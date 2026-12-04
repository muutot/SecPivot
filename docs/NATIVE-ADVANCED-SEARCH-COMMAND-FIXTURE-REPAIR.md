# Complete advanced-search command fixture repair

This is source preparation dated 2026-12-04. Runtime acceptance and formatting
are pending with the sole batch verifier. No product script, test, build,
compiler, Cargo, formatter, transpiler or renderer was executed by this repair
agent. Static Git reads, file reads, hashing and independent in-memory source
assembly were the only validation used here.

## Source identities and scope

- Repair parent: `732bb28833bc98a3a5e41c03b8631faef9060dc7`, a successful
  `git cherry-pick -x` of `e743db2829bebf8af518b6eb6508adc79b861cd7`.
- Frozen six-command source: `6c1da5443ac923f883d58a6b58d16ea907a71626`.
- Current seven-command source: Root
  `82f2fc9e563ec73e70ab708f44a07aaa5eb21761`; the five command/domain source
  files read for assembly had no working-tree changes.
- Owned changes: `scripts/test-native-advanced-search.mjs`,
  `tests/fixtures/native-advanced-search.rs`, and this independent document.
- Production registration, native domain tests, production command/domain
  modules, TODO, other worktrees and shared references were not changed.

The repair checkout's older production module is deliberately left intact.
This fixture targets the specified six/seven-command source compositions; it
does not retrofit this checkout's production code or silently accept its older
command count. Historical four-command acceptance retains its own original
sources and receipts.

## Complete source binding

The script checks every annotated command name in order and checks that the
number of attributes equals the number of parsed commands. Its exact sequence
is:

```text
validate_advanced_search_query
advanced_search_entries
find_expiry_entries
find_duplicate_passwords
find_password_quality
find_similar_passwords (seven-command source only)
cancel_advanced_search
```

Unknown, missing, duplicated or malformed annotated commands fail this gate.
The entire actual command module is inserted. Only Tauri command attributes
and Tauri API import roots adapt; no production command is sliced away or
replaced by a handwritten command body.

The unique actual duplicate/quality result declarations, and the similar
mode/pair/member/cluster/result declarations when present, are inserted whole
with their contiguous derive/serde attributes and actual fields. JSON assertions
serialize these actual DTOs, without adding Debug or changing production
visibility. Similar-only seams and test branches use a fixture Cargo feature
enabled only for the actual seven-command source. The actual expiry enum/window
extraction remains intact. The existing private copied lock, pinned dependencies,
offline serial execution and validated temporary cleanup remain intact;
`serde_json` is additionally pinned from the same committed lock.

Independent in-memory assembly checked both exact sources, all complete command
insertions, all complete DTO insertions and all filled markers. Unknown and
duplicate identity controls were rejected by the independently modeled gate.
These are static preparation results, not execution of the fixture script or
Rust tests. All SHA-256 values below use LF-normalized source text, matching the
script's existing read normalization.

| Source        | Original complete command                                          | Adapted complete command                                           | Assembled fixture                                                  |
| ------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| Frozen six    | `a33bab5534d7d153c238e278b21b4ef0df842f958133f70dc4529d6383be3d53` | `be0986eb13c51ebbf416f4d471672a83add797cb4a53af0f03da815e3d4bf0a3` | `376c89d27483f74ddc015a606e4b27fa8bc459070cf4cd3baea93b01c8cfda21` |
| Current seven | `02200c35b1b4ad9b3f5b37ebc359f8ed3fe5c4d37a41f56e14a1da916b96a72e` | `66837771f3efb0ae02b48f05d89defcf11266d90cbf7813ad4be2d223163d2a6` | `0fb77b138b087989e0d9faf45e8e4b2d86a26c22cf53553a8f50cc7c8d9c2e0f` |

| Complete actual declaration | SHA-256                                                            |
| --------------------------- | ------------------------------------------------------------------ |
| DuplicatePasswordFindResult | `1baa5de9c52ec7dcd3b302b9e80af816c6c863899f9ed1d2461ced8ee2f7c6bc` |
| PasswordQualityFindRow      | `e53196c15fccc4f4cc3f9d1f0f59167cca1e760b207aa743344cad295fa2edab` |
| PasswordQualityFindResult   | `a4c6af8a2fb66efe2a09561dc1bd6386bec166d07787a764a6b7968a8f5db6a4` |
| SimilarPasswordFindMode     | `610089d6d5c03b15637e8517505b13868cd0292e5b056817291c80962de98f7f` |
| SimilarPasswordFindPair     | `81085412e5d873bf6da716297bee0323b90a989032b5c998c9ccbbf9bf42edd6` |
| SimilarPasswordFindMember   | `590c45894cdea0b382191a0ab108e7204b625b99c47fbeac2df429b0d96e74b9` |
| SimilarPasswordFindCluster  | `739be85a1e1b657e3f3a193e68e6bfac611dfbd9960e5e2791fe9409f1e1320d` |
| SimilarPasswordFindResult   | `b9e67edd84e9187209560d92fa711032b70b30b14991391368245905422b6d9b` |

Both source compositions retain the same complete expiry enum/window plus
existing import prefix:
`c620f2363b5aeda610e40518a278f73c7fe60985248d12a5784cbccd004ae188`.

## Preservation evidence

Every original test function was extracted as a complete balanced Rust body and
compared byte-for-byte after LF normalization. All original 11 advanced-search
and seven expiry groups survive unchanged. All 85 original assertion lines also
survive in their original order. The prepared fixture has 25 test groups; that
count is a source count and must not be reported as 25 passing executions.

The actual Git patch for each owned code file was inverted in memory. Every
current hunk and both old/new hunk counts were checked before inversion, and the
result exactly equals the original parent blob:

| File                                     | Parent and inverse SHA-256                                         | Prepared SHA-256                                                   |
| ---------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| scripts/test-native-advanced-search.mjs  | `e02566bfec48f3c7e7971fd7dffb63df2198889f5a7de70fd2a465ce72ec55cd` | `b6d4e746dba548f759b31edaa9b2b1c6b23372d566bc4af6bd11e711562bbd32` |
| tests/fixtures/native-advanced-search.rs | `f30365314acafebd0581cca8aac3e43ae6bf8731d97fdc01290b43b44a5e142b` | `2883f07200d747b09d558ff7bee365433c348fd93273a6c0bab89e3d7b63cd63` |

The original complete Observation/Outcome/new fragment remains unchanged:
`7a21d6a0936602e9a0bfb3c7c12ce9a7c9387883973fdcab9c96b698b1fde38d`.
The complete original validation, native worker, expiry, origin matching,
validation-observer and session constructor bodies were independently compared
and remain unchanged. In particular, the original native worker seam hash is
`12711d5ab95d43bdee027957717fe318046f2c4d61d6929e703e037365f0e5a9`.

| Preserved complete original test                                                     | SHA-256                                                            |
| ------------------------------------------------------------------------------------ | ------------------------------------------------------------------ |
| complete_validation_main_busy_and_search_owners_are_independent                      | `6cfa6073ae2ba55400c226f0e81d6a36095290a18d9739df38261d36f9b2e2c8` |
| complete_validation_running_abort_retains_permit_until_real_worker_completion        | `f893e504f4b69dce1626dfd76e99708450303ded84d5da87e177fb49cd09d460` |
| complete_validation_queued_caller_abort_cannot_release_or_replace_the_worker_slot    | `880ca5c723c0e7aaff3883f7033dd9886a4e377dc052412720471c4edd9adabc` |
| complete_validation_errors_and_panic_release_actual_admission_with_fixed_categories  | `73da71ee95d953c388415ebc6580d4f29702112b4fc9a74a7857ad121d709ffe` |
| exact_request_identity_and_main_admission_preserve_existing_owner                    | `1d808eb4f086d2a28375b4dea115866de8eb6c31cf0c2b72e0ea9420fcf21743` |
| caller_permit_pointer_identity_rejects_same_id_aba_and_unrelated_cancel              | `71235dd572f15f5273d2888f0da8a315c5ec3fbb6ec7b043e74cf1313478b65e` |
| busy_stale_and_closing_refusals_never_enter_domain_worker                            | `05b80327e2f9c3ed99715631b6934ff7f7c81de930a318230fb07c340921e910` |
| abort_and_explicit_cancel_invalidate_running_worker_and_postmatch_publication        | `8d15a4fb4c3907ded104696eb99cf1f6d6ec2ae1737b2496d667cf8969b05d26` |
| queued_worker_captures_revision_lifetime_active_end_and_busy_state                   | `0f4dddb99b7e4ebc7591c627b9032a07bcc33dda75c22a06eb760aa5d4b70662` |
| safe_domain_errors_and_worker_panic_release_actual_caller_owner                      | `51752b6cd48de6861760be9ec4d161ce73dcc26d3af4b9c19f68927e840b330d` |
| successful_command_returns_only_ids_and_releases_owner                               | `77b3fae403b86829a7ac961a496a01768bf3f5ef2e84a651380c8fb62711f413` |
| expiry_busy_stale_and_closing_refusals_never_enter_domain_worker                     | `e840d8b0e458e5632c73c6b10a6e4621a4654ec026e2d28a33ab77d0d8cf69fc` |
| expiry_abort_and_explicit_cancel_invalidate_running_worker_and_postmatch_publication | `a1bd6068ca6fa8f19de2df4a63b285c3e2e4644beb8433e442e2b449a03e4da6` |
| expiry_queued_worker_captures_revision_lifetime_active_end_and_busy_state            | `5fe5661907b679a9474334fc9190df77011abfa4d1eed5dd02f75a6342f7710c` |
| expiry_safe_domain_errors_and_worker_panic_release_actual_caller_owner               | `d41c95083a829d497b2d9946af792f09b24c0f7ef2625b3130f038f368e6ebab` |
| expiry_successful_command_returns_only_ids_and_releases_owner                        | `3744a60116f01161d78a202bf67c59897a814ff3f8072d7b35e2edbfc1d3ea21` |
| expiry_all_nine_clock_queries_and_uuid_main_admission_preserve_owner                 | `d899accf5eb47404480c9a7d286721d8dfb6b2d660a3487c8fb5906b43c27548` |
| expiry_advanced_cross_replacement_uses_same_actual_caller_permit                     | `5f9a6635474e580151b7821895d22af9a4f052655148b71f635c197cf66c25aa` |

## Added report command groups and boundaries

The seven new groups cover prepared assertions for complete metadata
serialization and caller-owner release; main/exact UUID admission; busy,
revision, closing and active-source refusal before domain entry; running abort
and explicit cancellation preventing publication; queued revision/lifetime,
active away-back, busy and abort refusal; fixed error mapping and worker panic;
and cross-report replacement preserving the newer actual caller permit.

Duplicate/quality/similar domain seams first delegate to the unchanged native
Observation worker. Only a successful observation constructs synthetic metadata
with the actual DTO shapes. This retains the held worker, domain call count,
started/completed/cancelled signals, bounded release, refusal and panic paths.
The command and permit bodies are actual production source. Domain algorithms,
vault/watch/Tauri boundaries and metadata contents remain synthetic; no real
vault, password, master key, provider, clipboard or OS input is used. These
fixtures do not prove duplicate/quality/similar domain algorithm correctness,
native IPC, WebView behavior, production queue/CPU pressure or process erasure.

## Documentation currency and handoff

The staged scope introduces no production IPC, DTO, schema, security, layout or
ownership change. Existing shared guidance that the fixture injects the complete
command module remains accurate; this independent document records the bounded
six/seven-command binding and its preparation limits. Shared references and TODO
remain with Root for its final composition/currency review. No TODO is checked.

The sole verifier owns formatting and affected/consolidated acceptance against
the exact frozen/latest composition. Integrate this logical repair using its
full commit hash and `git cherry-pick -x`; preserve the earlier source/failure
receipts and record the new acceptance separately.
