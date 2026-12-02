# Settings secondary navigation layout (development, unverified)

SettingsDialog previously enabled horizontal secondary-navigation scrolling
and nonshrinking buttons only at viewport widths720px and below. Above that
threshold, the168px primary sidebar further reduced the content width, but the
secondary buttons could still shrink and wrap their labels. Security's six
sections and long English labels were especially sensitive to the maximum
configured secondary-font size16px.

The secondary row now uses the same bounded, single-row layout at every window
width: min-width0/max-width100%, no flex wrapping, horizontal auto overflow and
contained horizontal overscroll. Each button retains its natural width with
flex0 0 auto and nowrap text. The complete labels remain available through the
row's scrollbar rather than being compressed, wrapped or truncated. Sparse
rows retain their existing compact geometry without an unnecessary scrollbar.

Scrolling uses the existing thin scrollbar and scrollbar-color semantic token,
matching EntryEditorDialog, HistoryVersionDialog and AppToolbar. The old narrow
scrollbar-hiding rule is removed, so overflow has a visible affordance at both
sides of the720px threshold. Button focus retains the global theme/forced-color
outline and uses the existing inset offset-2px pattern from editor tabs and the
toolbar, keeping the visible ring inside the scrolling row.

The existing2px option gap,4px/10px button padding,12px row top margin and9px
single-section margin remain. Radius, text colors, hover/selection styling,
light/liquid-theme decoration and typography retain their original tokens.
This is component-owned layout CSS only; no markup, script, token, palette,
font stack, control size, setting or persistence contract is added.

Section/active-tab state, category resets, current child panel, mobile drawer,
keyboard native button activation and the existing close/save/busy behavior
are unchanged. This row still uses the existing button Tab order; it does not
introduce an independent tablist or shortcut model. Browser focus scrolling
remains responsible for bringing an offscreen focused button into view.

Only source review and git diff --check were performed here. No product check,
test, build, formatter or rendering was run. This development unit210 is outside
the frozen197–209 validation batch. The sole verifier must exercise the final
assembled source, including:

- Security's six sections, Appearance's five and Integrations' four in English
  and Chinese, default and16px secondary text, all five themes.
- Widths320,720,721 and1280px, especially the sidebar-induced content reduction
  above720; labels stay single-line and the row contains horizontal overflow.
- Pointer/trackpad horizontal scrolling and Tab/Shift+Tab traversal to the last
  option; focused labels and their normal/forced-color outlines remain visible.
- Narrow/wide resize, category switches, active-state retention, short rows and
  the single-section label; no extra global/page scrollbar or drawer regression.
- Native Enter/Space section activation, child scroll/close controls and theme
  switching; route/config changes remain exactly as before.

No broad TODO is checked from this development change. Native WebView and
platform rendering remain separate evidence.
