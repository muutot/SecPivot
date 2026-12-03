# Group menu settings acknowledgement fixture repair

> Historical preparation record. The sole verifier subsequently passed the two
> affected scenes and both controlled late-ACK retirement oracles on unchanged
> frozen production source. See docs/GROUP-BATCH-245-256-VERIFICATION.md for the
> executed v10-ack log SHA and retained original failures. The precise original
> v8 closing event remains untraced; no production change was made here.

## Retained failures and exact source

The 2026-12-03 affected group-batch 245–256 menu archive is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-batch-245-256-affected-menu-20261203-v1`.
Its freeze identity is
`70319d6133f68a56df1fbd25cca7d237f4a8de40e0cce23fc8968ee3a332d4c1`.
Diagnosis reads this frozen source, rather than later main development.

The original v8 run retained 14 passing scenes and two failures:
custom/en/1280×800 and dark/zh-CN/320×550. Both timed out for 30 seconds in
`Find in this group…`/`在此分组中查找…` `isDisabled()` after callback removal.
The failure snapshot has no menus, focus on Synthetic middle's group-select
button and no pageerror. The exact closure event was not recorded in v8.

- `ui-v8.log` SHA-256:
  `97bc48fbda8714b40ae7c8a747253c8a0a5b5fc4b4db97fc443b2dd9a2f2f795`.
- `group-batch-ui-results-v8/receipt.json` SHA-256:
  `7293a8bfd3bb80af19eb9e1b2eb4d879cecc9fe29d79b59af31b4e56b68751cc`.
- Original v8 emitter SHA-256:
  `2fe505110b701d415db56a352b7fa77fcd2c72f486ba5c8f6b125f72c49161c4`.
- v8 Preview SHA-256:
  `d032114233845bd9fdb251ab6ddd93759f5f1e3615fe67f316d1ffaf0b829cc6`.
- v8 index.html SHA-256:
  `f031e8ff334ed0340cd6d5143d1140ddaa8a51c0f53b485bb83e4490f2b2ea5b`.

The v9 observation continuation passed only those two scenes, on the same
freeze. It added document input listeners, menu-count MutationObserver and a
Preview state inspector, without changing production or assertions. The
callback-absent menus mounted at 8235.8 and 3439.5 in the two retained traces,
then were closed by the test's own final Escape at about 8244.9 and 3447.6.
These are relative trace timestamps, not wall time. No settings acknowledgement
event was recorded. This observation pass does not resolve the original race.

- Original v9 emitter SHA-256:
  `ac5cb5d659fff32553f95bb22efbc578324dbb448aed375c398804a867141b2f`.
- `group-batch-ui-results-v9/receipt.json` SHA-256:
  `aec364bacdc0d4979ca3366efc65f48939cb459dd4dce67d517116ebc51295d4`.
- `ui-v9.log` SHA-256:
  `b17f44a467436df5b5fa77bde3b673b6fb6f9c70495e5b754fabf0d91012034e`.

## Static causal path

The v8/v9 empty-catalog step updates savedSearches, waits two animation frames,
opens the menu, checks Saved searches disabled, presses Escape, removes
callbacks, immediately opens another menu and checks Find disabled. It does
not wait for settings persistence.

The frozen settings service schedules persistence after 120 ms. Its successful
Tauri acknowledgement runs `applyPersistedSettings`, publishing
`normalizeSettings(saved, submitted)`. `normalizeSavedSearches` uses map and
creates a new array even for an empty catalog. The synthetic set_config reply
is a structured clone and uses this actual settings path.

GroupTree publishes that array as searchProfiles and rebuilds its
GroupSearchContext. GroupNode's existing lifetime guard compares the captured
menu searchContext and closes the menu when that source changes. This is the
designed retirement of an old source. The last assertion competes with the
120 ms acknowledgement; two animation frames do not drain that persistence.
The static path is established, while the precise v8 closing event remains
unobserved. Changing ContextMenu's source or external-focus guards would not
establish or repair this fixture boundary.

Inspected frozen source SHA-256 identities:

- ContextMenu: `162021c5c5057a0e6afe6fc59166a3596b00279a0c5a5c991f3a876bdbcac248`.
- GroupNode: `2c01ec270852d32ca87d4327fd34b531442664a370dacca6ca4555c3b11bda2f`.
- GroupTree: `1b0879ec73113f9b5c7242bc0356801ecd9ecf711ade67801d34b87bb846794a`.
- settings: `84c8caf4ce0f60c8ff893963855a6545d81b1f41c0b2dacfc144db6dfb88b6c0`.
- latest-persist-queue: `571b0146b96b5101779ade18b0899515059c12ff4549ee3b00ed048b971ca678`.
- group-search-menu: `a6835554d54ca28c747e27df39b1c47620409996047baece72b614178cf7d023`.

## Independent emitter adaptation

The immutable v9 emitter is copied to an ignored independent repair emitter;
the original v8/v9 inputs, assertions, logs and receipts remain untouched.
The copy retains the exact two-scene filter and original observation listeners.
Its outputs use the fresh `group-batch-ui-inputs-v10-ack` and
`group-batch-ui-results-v10-ack` directories, refusing existing output paths.

The empty-catalog step now awaits actual `previewSettings.flush(true)`, the
Preview's actual Svelte tick and the original two animation frames before its
original menu assertion. Callback removal also awaits that tick before opening
the menu. Original disabled, source, keyboard, pointer, long-press and action
assertions are preserved. No timeout is enlarged and no sleep is introduced.

A separate controlled case holds only the next synthetic set_config response.
The actual service locally publishes an empty catalog, starts a real strict
flush and waits until that acknowledgement is held. It opens the actual menu
with callbacks absent and asserts both original disabled leaves. Releasing
the response resumes the complete persistence publication and captured-source
retirement. The oracle requires a new empty catalog identity, the captured
menu disconnected, no menus remaining, focus returned to Synthetic middle,
exactly held/released phases and no search action. Production bodies and
admission guards are unchanged; this is a browser fixture, not native IPC.

The complete adaptation, unified patch, preparation helper and static receipt
are under
`C:/Users/admin/.codex/worktrees/bitwarden-uri-worker-guard/SecPivot/.workbuddy/`:

- `repair-group-batch-ui-245-256-settings-ack-20261203-v1.mjs` SHA-256:
  `a24b02d25dc67939caf998340c04af93a60f5b3375d76baffc7a30a6fb5f4646`.
- Matching `.patch` SHA-256:
  `af616c530ff1a55072675748c6d62ce91f3d5e1e297d498fc9fd9951d04bc8f5`.
- Matching `.receipt.json` records the baseline, output and patch identities.
- `prepare-group-menu-settings-ack-repair.py` performs exact-once substitutions,
  checks the immutable baseline hash and refuses overwrites. It only prepares
  source artifacts and never executes the emitter.

Only static artifact preparation and review have occurred. No product test,
type check, build or formatter has been run by the repair agent. The sole
verifier owns review and execution of the two failed scenes plus the controlled
case; 14 prior passing scenes and unaffected product checks need not repeat.
This adaptation remains pending execution. Original failures stay retained;
no broad TODO is checked and no native WebView/OS behavior is claimed.
