# Native history custom-icon fallback projection (prepared)

The native get_entry_history projection used the active Icon enum for its
optional icon field. When the active icon was Custom, it returned only the
custom UUID and omitted the independent raw builtin fallback. history_diff
already compared that fallback, and the KDBX model already preserved it, so a
fallback-only change could be marked changed without exposing the numbers in
the history view.

HistoryVersion.icon now reads historical.icon_builtin(). The customIcon UUID
continues to use the existing active custom reference. Both optional fields
can therefore be present, an explicit zero survives, and an absent raw fallback
stays omitted. Builtin-only and default entries keep their existing projection.
TypeScript and Rust comments document the same independent pair. No new DTO
field, command, schema, config, save operation or password read is added.

Three prepared native groups are included by the existing complete
history_metadata_tests module. They exercise 12 custom pair/identity variants,
builtin zero/68/default controls, masked output, unchanged complete databases
and session flags, stable selection tokens, and disposable KDBX reopen,
restore, undo and save/reopen with absent/zero/68 fallbacks. The existing seven
metadata test bodies remain unchanged. Assertions route through the full
get_entry_history, history_diff and existing native persistence/restore paths.

Root performed source/Git/API review only. No native test, compiler, formatter,
product or UI command ran on Root. This correction joins the later historical
custom-icon preview and favorite-comparison combination, after the frozen
252c1650 template/multi/settings batch. The sole verifier owns final native,
frontend, formatting, build and actual historical/current display acceptance.
The frontend browser service continues to refuse history with an empty list;
synthetic frontend paired fixtures are not native execution evidence. No broad
history or custom-icon TODO is closed.
