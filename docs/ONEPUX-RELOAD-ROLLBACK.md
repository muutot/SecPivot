# 1PUX publication rollback

The 2026-12-04 development restores the pending file-reload candidate when a
1PUX import fails to publish its masked snapshot. Acceptance is pending with
the next assembled batch; no TODO is closed.

`mark_dirty` invalidates `pending_file_reload`. The prior 1PUX rollback restored
the database, dirty flag, revision, modification time and cache but omitted this
candidate. The guarded publication now takes it with the other original
metadata and restores it on failure. A successful import continues to retire
the previous candidate because the database revision has changed.

No reload token, contents or credential is exposed. Preparation and refusal
before publication keep their existing behavior. The sole verifier will check
failed publication preserves the complete candidate and retry, while successful
import invalidates it, alongside the existing complete 1PUX rollback/KDBX tests.
Root performed source/Git review only.
