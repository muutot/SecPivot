# Group properties200 (development, unverified)

The new get_group_properties and update_group_properties commands bind to the
explicit originating session, revision and lifetime. Virtual root resolves in
that Database; reads return the actual KDBX UUID/name, exact notes/own tag list,
raw nullable searching flag and both raw expiry flag/date. Navigation snapshots
and their approved root name do not acquire new fields. Reading does not change
the database and is permitted for read-only sources.

The nullable/omitted patch fields keep existing values. Name and notes are
literal, without implicit trimming; empty notes clear the override. Tags use
an explicit array preserving order/duplicates. Changed tags must fit the
existing writer's lossless ordinary-name boundary; unchanged legacy raw tags
are not rewritten. Searching explicitly selects inherit/enabled/disabled.
Expiry At requires a valid RFC3339 instant in UTC years1–9999 without a leap
second; invalid dates refuse the entire patch. Never disables an active flag
while retaining its dormant date; already inactive nullable flags remain raw.
Omitted expiry preserves both fields exactly, including dormant dates.

The command shares the existing caller-owned OpenGuard/IconOrigin and single
icon-worker/persistence permits. Cancellation, source replacement/away-back and
revision changes refuse before worker mutation. The worker retains its permits
through actual completion. Writable state is required for mutations; pending
tracked history is refused before candidate cloning. Name is bounded to4096
UTF8 bytes, notes1MiB, tags4096 with4096 bytes each/1MiB aggregate, and database
group/entry counts100000 each. These are admission limits, not whole-process
memory/CPU/queue guarantees.

Native validates the entire patch and resolves its actual target before cloning.
An empty/effectively identical patch returns changed0 with no dirty/revision/time/
history/cache/pending-reload edits. A real change updates only the target's
requested metadata, modification/access time and existing use-count policy, then
publishes one candidate. Existing publication failure restores the complete
database/session/cache/pending reload. Children, entries/history, icons/fallbacks,
custom data, tree order and locations retain their original values. No password
or vault-master-key read, file operation or automatic save is introduced.

The pinned official GroupForm OnBtnOK assigns Name/Notes/Expires/ExpiryTime/Tags
and nullable EnableSearching after Touch(true,false). This implementation adds
same-value refusal and atomic publication. General editing is wired in the next
development unit; standalone icon/Auto-Type actions and complete custom-data/
GroupForm/platform parity remain separate open work.

Root reviewed sources, contracts and Git only. The sole verifier must cover raw
root UUID/name, literal/empty text, tags/order/lossless refusal, inherited flags,
active/inactive/dormant/date-offset/invalid expiry, combined changes/no-op,
readonly/missing/stale/away-back/queued cancellation, publication rollback and
disposable KDBX save/reopen. It queues after the frozen183–196 batch. No broad
TODO is checked; native WebView/provider and full client parity remain open.
