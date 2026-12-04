# Historical favorite glyph follows the selected side (prepared)

HistoryVersionDialog already switches its favorite text between the historical
and current entry, but its star glyph always used version.favorite. Comparing
an unstarred historical entry with a starred current entry therefore produced
a hollow star alongside the current favorited label, and the reverse pair
produced a filled star alongside a not-favorited label.

The existing AppIcon filled prop now uses the same current/history choice as
the adjacent text. The existing backend favorite diff, swap action, values,
labels, complete script, CSS and compact row remain unchanged. There is no
content edit, IPC, extra field read, setting, token or control.

Root reviewed the single markup expression and byte-identical script/style.
This reversible display correction adds no test that merely repeats the
expression. The sole verifier should include both unequal favorite pairs in
the complete historical metadata view, toggle to current and back, and observe
the matching glyph/text with the existing diff badge. These two actual scenes
join the later history custom-icon combination; product/format/UI acceptance
is pending and no broad TODO is closed.
