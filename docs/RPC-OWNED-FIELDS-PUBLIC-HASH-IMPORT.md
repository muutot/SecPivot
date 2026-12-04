# RPC owned fields public hash import repair

This minimal product repair is based on exact frozen formatter commit
`2d3c5e3ba079e0fa33f6614daa714f21fa8976c1`. The retained native continuation
stopped before any Rust tests ran with E0603 at `rpc_owned_fields.rs:5`:
`crypto::primitives` is private. The original
`entry-icons-rpc-gate-20261204-v1/canonical-unexecuted-v2.log` under the
B-drive repository's `.workbuddy/todo-verification/` has verified SHA-256
`e0e1608dd3becb57094fbbf3b225fce0c881dc7dbd737506eff12379285ab6af`.

`crypto/mod.rs` deliberately keeps `primitives` private and already publicly
re-exports its symbols with `pub use self::primitives::*`. The sole product
change imports `sha256_bytes` through that existing public module API. The
hash implementation, field ownership/cleanup bodies and module visibility
are unchanged. Later template development is excluded.

Source/Git inspection and `git diff --check` are the repair agent's only
verification. No parser, formatter, build, Rust test, lint or UI execution
is performed here. Root integrates the complete commit with
`git cherry-pick -x`; the sole verifier resumes only the failed or previously
unexecuted native test/lint stages and preserves the original failure.

Documentation currency: no cryptographic, serialization, ownership, theme
or skill-routing contract changes. The existing public crypto API remains
authoritative; this focused document records the import correction and its
retained evidence. Shared acceptance links remain Root-owned. No TODO is
checked.
