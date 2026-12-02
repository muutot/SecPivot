# Entry tag parser lint repair (verification pending)

The retained 153–165 affected-v1 Clippy report identifies
`manual_pattern_char_comparison` in `vault/serialize.rs::parse_tags`.
The original failed evidence remains unchanged.

The repair replaces only the `split` character-comparison closure with
`[',', ';', '\t', '，']`. The delimiter set is identical. The subsequent
`str::trim`, empty-value filter, owned-string conversion and collection are
unchanged; order, duplicates and interior spaces retain their existing behavior.

Documentation currency gate: no skill/reference update is needed because this
equivalent pattern changes no parsing contract, type or ownership boundary.
Only static source review was performed. Tests, Clippy, build and formatting
remain delegated to the sole batch verifier; this is not a passing gate receipt.
No TODO, vendor source or frozen evidence is changed.
