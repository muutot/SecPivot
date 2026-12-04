# Final View preference fixture repair

This independent repair is based exactly on formatted source
`e20c0b8adb1a92d067276ceb84dde09f1a579d11`, outside the sole verifier's
frozen directory. Only four frontend fixtures and this document change.
Product source, complete Page guards, component markup/CSS and shared
references remain outside this repair's ownership.

## Retained original failure

The sole previously unexecuted frontend continuation ran 1,645 groups:
1,639 passed and six failed. The original log remains at
`.workbuddy/todo-verification/detail-toolbar-language-view-gate-20261204-v1/`
`final-continuation-v1/unexecuted-test-frontend.log` in the B-drive repository,
with verified SHA-256
`4a9f8b51c2e5497d073b2b8ef019b89b7cd5ea69c93a57b0ed3030271a861042`.
The frozen source SHA-256 is
`b499e2daf4cac984c156e8508d3754c0078a87bbb1efe0b8fba08701d1e5a814`.

Three existing Page fixtures expected one subscription but reported two:
detail line 460, toolbar line 467 and language line 513. Three actual
toolbar SSR groups failed at layout fixture lines 209, 229 and 268 because
`AppIcon_svelte_1.default` was not a function. These original failures are
not rewritten or converted into passing records.

The verifier separately reported passing own-menu regression groups and
actual Page/settings UI continuation. No additional product failure is
being repaired here.

## Subscription observation

Each fixture's complete observer begins with `get(appSettings)`, which
subscribes and immediately unsubscribes to obtain a snapshot. The actual
captured Page effect then creates its persistent subscription. Counting
cumulative calls as live observers made the original expected-one assertion
fail even though the snapshot subscription had already ended.

The fixture now observes active subscriptions through the actual returned
unsubscribe function and independently records cumulative subscription
calls. The original expected-one assertions and complete original test
bodies remain. Three additional groups assert exactly two total calls
(one snapshot read and one complete effect), exactly one active subscription,
no observer restart after an unrelated setting update, zero active
subscriptions after repeated disposal and no new subscription or owner
publication from retained late callbacks. Counting active subscriptions
therefore cannot conceal reactive teardown/re-subscription.

## Complete component module mapping

The SSR helper compiled the full production components into CommonJS module
exports, then discarded the emitted ESModule namespace marker and manually
wrapped only the default function. Default-import interoperability wrapped
that unmarked object again, leaving an object where the component function
was required.

The helper now returns the complete actual compiled exports namespace,
asserts its existing default is callable and its ESModule marker is present,
and passes that namespace directly to child imports. Only the top-level
render extracts the actual default function. All complete production source
compilation, dependency admission, real child markup, original SSR cases,
button/menu assertions, AST gates and CSS hash oracle remain unchanged.

## Handoff and documentation currency

The repair agent performs source/Git inspection and `git diff --check` only;
no fixture, parser, compiler, formatter, build, Cargo or UI execution occurs
here. Root integrates the complete English gitmoji commit with
`git cherry-pick -x`. The sole verifier owns formatting and the four affected
fixture continuations; already successful suites and the sole product build
are reused within their recorded source scope.

There is no product contract, theme or routing change. This document records
the fixture boundaries; Root can link the retained failure and affected
continuation from its shared maintenance/acceptance record without
overlapping fixture-agent ownership. No TODO is checked by this repair.
