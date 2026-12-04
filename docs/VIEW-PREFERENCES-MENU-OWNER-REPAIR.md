# View preference menu ownership repair

This is a complete development repair based on formatted Main
`1e51bfcb3a9fc4092046cce58bf93fb0d4283d69`. It is prepared for the sole
verifier's affected continuation. No test, formatter, compiler, build, native
command or UI execution was performed by the repair agent, and no TODO is
checked here.

## Original observed failure

The actual complete Page at dark English, 1280 × 550 and mouse
failed while opening More → View's Show Details leaf. The original harness
labeled this writable, but its later seed had set readOnly=true; the sole
verifier retained that correction and the valid read-only preference failure:

`assert(await leaf.isEnabled())`. The receipt contains no completed checks
or observations. Opening More itself invalidated the three preference
targets because their complete current guards rejected an open toolbar
menu. Show Toolbar and language used the same failing guard.

The original immutable evidence stays under
`.workbuddy/todo-verification/detail-toolbar-language-view-gate-20261204-v1/`
in the B-drive repository:

- Formatted source freeze SHA-256:
  `dba4f8bda95b7ef9e34e51d107943d03a3f8a2c82206708c58c8d22e9d8d352a`.
- Original `src/routes/+page.svelte` SHA-256:
  `473cb0ca8ff298ab13ac9faf36b292d469498ea6c360932339a9aef432ed2f08`.
- `detail-toolbar-language-ui-results-v1/receipt.json` SHA-256:
  `1510ab3917033821af4a1a6da953bbdf102cd775f654cdfdad79efe3d5a3ea31`.
- Original `dark-en-1280-550-mouse-writable-initial-details-toolbar.png`
  SHA-256:
  `78cd0c377ec201701de8c842e698b0611feaab8782db6b5e59c39e3a36d0c2b4`.

## Product change

`isCommandSurfaceOpen` gains an explicit `allowToolbarMenu` option, false
by default. Only the three captured preference targets opt into it during
their current check. Their initial capture still uses the default complete
predicate and refuses capture through any open command surface.

Each target additionally requires the open menu's corresponding target to
hold its captured `current` callback. The callback retains identity through
Svelte's nested state proxies; comparing the target object directly would
incorrectly reject its own proxied menu. A replacement target, absent target
or unrelated callback refuses. A null menu preserves the existing actual
callback's close-before-dispatch timing.

All other predicate terms and the captured source, session view, epoch,
root, preference generation/value, disposal, busy, reload and pending close
guards remain. The dispatcher, persisted settings, markup, CSS, tokens,
menu hierarchy and layout metrics are unchanged.

## Prepared regression scope

The three existing complete Page fixtures now extract the actual complete
`isCommandSurfaceOpen` function and supply every real blocker. The former
`context.modal` substitution is removed; the child-modal service boundary
continues to read that synthetic flag. Existing complete capture, toolbar
opening, dispatcher, settings subscription and source/ABA assertions remain.

Nine new groups cover the three actions through their own menu, real nested
Svelte proxies, the exact actual derived preference admission expressions,
default callers and strict fresh capture, all 39 other production blocker
states both with and without the owning menu, replacement/foreign menus,
close timing and epoch retirement. Rejected blockers share one initialized
fixture per action and never cause settings persistence. These are prepared
groups, not passing execution evidence.

Root integrates this committed unit with `git cherry-pick -x`; the sole
verifier owns one affected formatting pass, the previously unexecuted
frontend continuation and actual preference UI continuation. The retained
successful canonical stages and original failure are not overwritten.

## Documentation currency decision

The stable skill routing and theme contract do not change. Root owns shared
references and must update the assembled Page preference ownership entry in
`project-structure.md` to describe the explicit owning-menu exception and
proxy-stable callback identity, and link this repair from the maintenance
workflow. The independent document records that required integration update
without overlapping another agent's shared reference edits.
