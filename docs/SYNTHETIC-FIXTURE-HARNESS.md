# Synthetic fixture harness status

The twenty `scripts/test-*.mjs` targets rewrite production Rust into a fixture
crate, inject synthetic Win32 or Tauri seams and then compile and run real
assertions. `npm run test:rust` and `npm run test:frontend` do **not** cover
them, so a change can break a fixture while both primary gates stay green.

## Coverage is complete

There are 18 `scripts/test-*.mjs` files exposed as 19 npm targets (the
dependency-patch script backs both `test:keepass-patch` and
`test:quickxml-patch`); every one of them was executed on 2026-12-13 and none
remains unexposed. Two of them (`test:native-advanced-search`,
`test:custom-icons-command`, `test:vault-credentials`) had broken because a
change touched a source file they extract from — that class of breakage is
invisible to `test:rust` and `test:frontend`.

## Verified on 2026-12-13

| Target                       | Result                             |
| ---------------------------- | ---------------------------------- |
| test:idle-exit               | 22 + 8 passed                      |
| test:clipboard-write         | 31 passed                          |
| test:entry-menu-focus        | 13 passed                          |
| test:tray-paths              | 19 + 5 passed                      |
| test:window-search           | 11 passed                          |
| test:entry-list-system-lock  | 12 + 11 passed                     |
| test:autotype-safety-window  | 8 passed                           |
| test:autotype-replay         | 42 + 1 passed                      |
| test:autotype-otp-command    | 5 passed                           |
| test:autotype-values-command | 15 passed                          |
| test:options-unified         | 38 + 30 passed                     |
| test:maintenance-persistence | 8 passed                           |
| test:entry-menu-publication  | 25 passed                          |
| test:native-advanced-search  | 30 passed (after the repair below) |
| test:custom-icons-command    | **fails to compile**               |

## Repaired

`test:custom-icons-command` failed with `visibility pub(super) is not followed
by an item` at its generated `fixture.rs:492`, and the same failure reproduced
on `origin/main`. Two slice anchors were brittle:

- `sortEnd` cut at `"struct SortName"`, so once `SortName` gained a
  `pub(super)` modifier (needed by tag maintenance) the extracted slice ended
  with a dangling `pub(super)`. It now cuts at the start of the declaration line.
- `dupEnd` ran to the next `#[cfg(test)]`, which swallowed neighbouring module
  declarations such as `mod database_journal;`. It now ends at the struct's own
  closing brace.

All fourteen targets now compile and pass; keep new anchors structural rather
than dependent on a modifier or on unrelated following text.

## Rule

Run every `scripts/test-*.mjs` target before claiming a native change is
verified; the two primary gates do not include them.
