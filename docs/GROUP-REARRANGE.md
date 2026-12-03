# Group sibling rearrangement

Development unit242 adds source-bound `top`, `up`, `down` and `bottom` group
actions. Unit243 supplies the compact context submenu. This is development
evidence; product, persistence, official and rendered acceptance are pending a
later combined verification batch. No broad TODO is checked.

## Official behavior and scope

The pinned official `KeePass/Forms/MainForm.cs` handlers
`OnGroupMoveToTop`, `OnGroupMoveOneUp`, `OnGroupMoveOneDown` and
`OnGroupMoveToBottom` call `MoveSelectedGroup(-2/-1/1/2)`.
`MainForm_Functions.cs::MoveSelectedGroup` rearranges the selected group's
parent collection, updates `LocationChanged`, refreshes the tree and reveals
the selected group. It does not rename the group or sort its contents.

SecPivot implements these four positions among ordinary siblings in stored
order. Its existing recycle-bin-last display policy remains: root and recycled
subtrees are refused, and the bin is excluded from ordinary sibling positions.
The insertion uses the next ordinary sibling, or appends after the final one.
This may shift the bin's stored index while preserving its identity and content;
the renderer still puts it last. This explicit policy differs from treating the
bin as another manually movable group.

## Implementation and contract

- `src/lib/types/vault.ts::GroupReorder` and native `vault/group_reorder.rs`
  expose exactly four camelCase string values. Invalid native values fail serde.
- `group-reorder.ts` owns the fixed action labels/IDs, a context built once per
  root snapshot and a pure move plan. Available directions exclude boundaries,
  root, recycle-bin ancestry and inconsistent parent links.
- `vault.reorderGroup(uuid, movement, revision, whenCurrent?)` captures session
  identity, epoch and the existing topology revision, obtains the nonsecret
  `entry_quick_edit_offer`,
  validates its lifetime token, flushes settings and rechecks the caller before
  mutation. Every admission also requires the captured topology revision,
  independently refusing active A-to-B-to-A even without a page callback.
  It verifies the native result's0/1 change count and exact revision.
- `reorder_group({sessionId,uuid,movement,expectedRevision,token})` returns
  `EntryQuickEditResult`. It shares the group/icon worker admission and
  persistence queue, captures actual active-origin ownership before awaiting,
  and rechecks active origin, lifetime, revision and writability under the
  source lock. The worker owns its permits through completion.
- `VaultSession::reorder_group` computes the native sibling position, then calls
  the existing complete `move_group` transaction. Only an effective move
  changes `LocationChanged`, dirty state and edit revision. Boundary no-ops
  return a snapshot without modifying these values. Candidate publication and
  snapshot failure use the mover's database/cache/revision rollback, including
  ownership of the actual staged file-reload candidate. See
  GROUP-MOVER-RELOAD-ROLLBACK-REPAIR.md for the retained failure and correction.
- The page binds the action to the captured root, visible session epoch and
  request generation. Successful completion reveals only a still-selected
  source group in the returned snapshot. Raw store publication and the page's
  own Svelte root proxy are compared at their respective boundaries; an
  intervening selection or snapshot
  cannot be overwritten by a late reveal or error.

No config default, schema, vendor patch or dependency is added. Protected fields,
attachments, history, subtree identities, previous-parent provenance and group
contents are handled by the existing mover; they are not sent as new arguments.
No passwords, expanded values or master keys enter this action's offer or args.

The browser preview uses the same admitted sibling plan and existing demo mover.
Its existing demo edit-revision behavior is unchanged; it proves neither native
source ownership nor KDBX persistence.

## Combined acceptance still required

The designated verifier should cover each direction at root-child and nested
levels; first/last/single-child no-ops; an interleaved bin; duplicate names;
root/recycled/invalid direction or source refusal; stale revision/lifetime,
read-only, caller cancellation and A-to-B-to-A during offer/queueing; worker
admission and rollback; and synthetic save/reopen preserving all unaffected
metadata, history, attachments and subtree contents. Execute the pinned official
collection bodies for position comparisons while retaining the bin policy
difference. Actual-component submenu ownership, keyboard/touch, old-source
callbacks, repeated actions and locale/theme/320px rendering belong to the same
combined batch. Real WebView, OS input, providers and full-client behavior remain
separate evidence gaps. Root has run no product checks or formatter.
