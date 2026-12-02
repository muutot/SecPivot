# Entry tag parser lint repair (bounded verification)

The retained 153–165 affected-v1 Clippy report identifies
`manual_pattern_char_comparison` in `vault/serialize.rs::parse_tags`.
The original failed evidence remains unchanged.

The repair replaces only the `split` character-comparison closure with
`[',', ';', '\t', '，']`. The delimiter set is identical. The subsequent
`str::trim`, empty-value filter, owned-string conversion and collection are
unchanged; order, duplicates and interior spaces retain their existing behavior.

Documentation currency gate: no skill/reference update is needed because this
equivalent pattern changes no parsing contract, type or ownership boundary.
The sole batch verifier's affected-v2 frozen source passes Clippy, formatting
and the ordinary native suite (1436 harness passes, three ignored, including two
default credential opt-out invocations; 1434 fully exercised non-provider tests).
The frontend/build source bytes are unchanged by this equivalent Rust pattern.
See SEARCH-TAG-MENU-VERIFICATION.md for the retained first failure, exact hashes,
source-matched composite evidence and limitations. No broad TODO is checked.
