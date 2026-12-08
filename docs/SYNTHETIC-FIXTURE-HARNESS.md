# Synthetic fixture harness status

The twenty `scripts/test-*.mjs` targets rewrite production Rust into a fixture
crate, inject synthetic Win32 or Tauri seams and then compile and run real
assertions. `npm run test:rust` and `npm run test:frontend` do **not** cover
them, so a change can break a fixture while both primary gates stay green.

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

## Open

`test:custom-icons-command` fails with `visibility pub(super) is not followed
by an item` at its generated `fixture.rs:492`. The same failure reproduces on
`origin/main`, so it predates the current work and needs its own repair: the
`adapted()` rewrite and the injected `custom_icons.rs` no longer agree.

## Rule

Run every `scripts/test-*.mjs` target before claiming a native change is
verified; the two primary gates do not include them.
