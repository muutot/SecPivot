# Bitwarden URI test isolation

The native test suite shares the process-wide domain parser in
`src-tauri/src/vault/bitwarden_uri.rs`. Its bounded queue and QuickJS context
serve both the official URI oracle and tests that deliberately interrupt parsing
or submit maximum-size batches. These tests acquire one shared
`domain_worker_test_guard()` before fixture preparation and request deadlines.
The guard remains held until the owning test returns or unwinds.

The helper and its crate-visible re-export exist only under `cfg(test)`.
Production worker initialization, parser execution, interruption, cleanup,
queueing, replies and fail-closed deadlines are unchanged. The mutex protects
test scheduling only; recovering its unit-state poison allows later tests to
execute without changing the original failed assertion.

## Guarded test entries

`vault/bitwarden_uri_tests.rs`:

- `six_modes_and_source_domain_host_projections_match_the_independent_official_node_oracle`
- `initialized_domain_worker_returns_the_official_projection_for_the_maximum_batch`
- `domain_worker_rejects_expired_queued_requests_before_running_javascript_and_recovers`
- `domain_worker_clears_actual_quickjs_interruptions_before_reusing_the_engine`
- `official_domain_parser_keeps_private_tenants_localhost_and_unknown_host_boundaries`

`vault/import/bitwarden_native_tests.rs`:

- `six_uri_modes_defaults_raw_source_and_profiles_survive_native_import_kdbx_history_xml_and_hosts`
- `native_bitwarden_preserves_empty_exact_folders_memberships_fields_and_protected_source`
- `exact_literal_source_values_are_not_internal_keepass_uuid_references`
- `only_folders_or_only_collections_and_legacy_idless_items_are_supported`
- `snapshot_failure_restores_a_staged_external_reload_and_its_token`
- `bitwarden_publication_rejects_stale_readonly_and_missing_target_without_partial_mutation`

The native URI round trip also submits requests through login matching and the
Bridge/RPC adapters. The other five entries prepare the shared native fixture,
including its BOM form, whose inherited Domain rule initializes the same worker.

`commands/import_bitwarden_tests.rs`:

- `actual_bitwarden_worker_returns_masked_native_state_and_rejects_extension_override`
- `bitwarden_completion_can_update_parked_origin_but_never_reopened_or_closed_origin`

The first command test holds its guard while the admitted async worker finishes;
the second prepares the same native fixture before checking origin lifetimes.
Helpers do not acquire the mutex again, so these nested calls cannot deadlock on
the test guard.

## Callers that do not reach this worker

The source-profile refusal test returns before worker admission for expired,
oversized or excessive inputs, and its remaining successful match is Exact.
The host/whitespace test uses native URL and punycode helpers only.

The native linked-field test supplies an empty URI list. Malformed URI/settings,
identity/metadata and resource-bound tests reject before worker initialization
or have no Domain rules. The typed-item normalization test has no URI list.
Legacy Bitwarden row parsers and website/history tests without a source-account
profile also do not use this worker. These entries remain unguarded.

## Verification boundary

This is a test scheduling repair, pending the designated verifier's checks.
Keep the exact official fixture, every projection and matching assertion, the
original 100 ms deadlines, maximum batches and real interruption/recovery
controls. Run the guarded groups together under the ordinary parallel native
harness after integration; isolated oracle success alone does not verify the
repair. Check formatting and Clippy in that same verification phase.

The guard prevents participating tests from deliberately contending with one
another. It does not isolate the process from other CPU consumers, promise
latency under real queue pressure, drain abandoned requests after a failed test,
or prove that the production 100 ms authorization budget always succeeds.
Production still refuses exhausted requests. Preserve earlier red logs and
report subsequent affected coverage separately; no TODO is completed by this
change or by a skipped test.
