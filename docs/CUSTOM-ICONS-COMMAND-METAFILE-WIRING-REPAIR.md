# Custom-icon command fixture metafile wiring repair

Prepared on 2026-12-05 from the complete formatted import/icons/layout v2 source
`0eefd824b82d0abcd9129a1cb0e8f63e2ef6306c`.

Canonical stage 23 reported two E0433 errors at generated `fixture.rs:879-880`:
the complete production `custom_icon_images.rs` body now calls its sibling
`metafiles`, which the command fixture did not supply. The actual production
scope is `vault::custom_icons::{images, metafiles}`. The parser also needs its
Windows native module and production Windows binding features.

## Complete dependency boundary

The builder retains its original complete image-body injection and adds a
`vault::custom_icons::metafiles` sibling reexport. It creates a normal local
decoder dependency crate inside the existing owned temporary workspace. Raw
`copyFileSync` copies the complete production images, metafiles, native and
metafile-test files, without extraction, rewriting, filtering or stubbing.
The dependency root includes the original image/metafile modules and only
directly forwards their original `recognizes(bytes)` and `decode(bytes)` calls.

The dependency uses the same locked image version and seven raster features.
Its Windows dependency is the actual production `windows-sys = 0.59.0` with
`Win32_Foundation`, `Win32_Graphics_Gdi` and `Win32_Graphics_GdiPlus`. The locked
binding source was inspected: GDI/GDI+ signatures reference Foundation types,
and GDI+ metafile constructors require Gdi. The command fixture's existing
`windows-sys = 0.61.2` FileSystem binding, Cargo invocation, lock copy, worker,
transaction and temporary-directory cleanup remain unchanged.

Normal dependency compilation leaves its original `#[cfg(test)]` registration
inactive. The complete real metafile tests remain unchanged in the actual vault
module; canonical native stage 28 executes its applicable admission, native
rendering and encrypted-KDBX groups against the real `VaultSession`. They are
not routed into the command fixture's synthetic session or replaced by mocks.
The command fixture preserves all its own original test bodies and oracles.

## Source-only evidence

Whole-file raw-byte inverse comparisons passed. Removing the three new wiring
additions restores the complete original 9400-byte builder; its repaired size
is 10476 bytes. Removing the one sibling reexport module restores the complete
original 86295-byte command fixture; its repaired size is 86419 bytes. The new
dependency root was compared with its exact direct-forwarding source.

All four complete source files match both the original Git blobs and immutable
`formatted-source-v2` bytes:

| File                             | Bytes | SHA-256                                                            |
| -------------------------------- | ----: | ------------------------------------------------------------------ |
| `custom_icon_images.rs`          |  3098 | `4b1b8a2a1f7d334efb5fbe9a61656aeb83a779722b56290941d1ee729e3d66bd` |
| `custom_icon_metafiles.rs`       | 21835 | `54ed04503544818b9e39a868d6b1c69973a656d477fdce7351e88e3679805bbe` |
| `custom_icon_metafile_native.rs` |  6269 | `9988f2be2825e4d9ab9daa7673acea84e3128d4472067cd27a30a64bf7050052` |
| `custom_icon_metafile_tests.rs`  | 20492 | `757f3b1112b19f3aeb86672d31c5ab2b1e33167544e960967ac741424b2cb007` |

Repository-wide static search found only this generator directly injecting the
real `custom_icon_images.rs`; no second generated fixture requires the same
repair. No product source, dependency lock, original test, shared reference or
TODO was edited. Existing domain/security contracts remain current; the focused
record documents the fixture dependency boundary for the integration owner.

Original immutable log:
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/import-icons-layout-verification-gate-20261205-v1/canonical-23-test-custom-icons-command-v2.log`.
Its independently checked SHA-256 is
`873d37147d0bb42b601ae85b4dababf9a8493e96be4490d51f1f064f005aa6e6`.
The receipt records exit 101 from `2026-12-05T01:28:10.190Z` to
`2026-12-05T01:28:13.154Z`, frozen source unchanged and zero production builds.

The repair agent ran only source/Git and builtin static comparisons: no tests,
compiler, formatter, npm/Cargo command, build, native drawing or UI. Root
integrates the complete commit with `git cherry-pick -x`; the sole verifier
resumes the failed command stage and remaining affected/unexecuted scopes,
retaining all prior passing evidence and the original RED. This source repair
does not claim an executed command-fixture pass.
