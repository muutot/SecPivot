# Font-family parent compiler import repair (prepared)

The product draft repair and its local formatter freeze at
`e3906d91ceeb865167682d658319d07d52c4906d`. The 1452-blob repair receipt has
SHA-256 `33f8dd2f6b1f0782652cd83d558804bf6138b8d7899ef3cb4072f206217c3f6b`.
Its affected frontend invocation completed seven groups with the five original
groups passing. Both new complete-component groups refused during module
loading, before their test bodies could exercise the product repair.

The immutable original affected log remains
`.workbuddy/todo-verification/local-font-families-gate-20261205-v1/frontend-affected.log`,
SHA-256 `3273b3b6400a4abe41b222157bde3aae0afff33e62eed42ad0e7e0d43a7af30f`.
The refusal names `svelte/internal/disclose-version`, automatically imported by
the locked Svelte component compiler. The older compileModule fixture does not
generate this component side-effect import.

The fixture now resolves and imports the real locked package's exported
`svelte/internal/disclose-version` module, using the same createRequire and
file-URL mechanism as its actual client runtime. The complete-component import
adapter returns that exact imported module namespace for this one known import.
Its real browser version disclosure side effect is retained; no empty module,
stub, removed generated import or arbitrary import whitelist is introduced.
Unexpected imports still refuse explicitly.

All seven complete group bodies and assertions remain byte-for-byte unchanged.
The entire real production script, actual `$props` compilation, shared parent
font source, original handlers/effect and both prepared regression bodies
remain. FontFamilySettings product bytes, parent components, types, size helpers,
markup and rendering do not change. This is only the observed compiler-module
loading seam; it does not relax the product draft expectation.

Only this fixture and focused document change. Root owns shared maintenance
references and links this repair during whole-commit `git cherry-pick -x`
integration. No schema, theme, security or TODO changes apply. This agent did
source/Git/static review only and ran no checks, tests, compiler, formatter,
build or UI commands. The sole verifier retains the original failed import
evidence and continues only the affected file; the ongoing actual-font UI
continuation retains the unchanged product repair source.
