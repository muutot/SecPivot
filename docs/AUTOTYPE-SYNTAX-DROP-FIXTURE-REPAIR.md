# Auto-Type syntax Drop fixture repair

The prepared `syntax_batch_tests.rs` is copied unchanged into a separate parent
commit from the frozen batch source under
`.workbuddy/todo-verification/group-autotype-210-230-gate-20261203-v1/source`.
The verifier retained `error[E0509]` at lines 86-89: `AutotypeContext` implements
`Drop`, so struct-update initialization attempts to move its owned strings out
of the temporary default context.

The repair creates a complete mutable default context and then assigns the
synthetic password fixture. The six test groups, every assertion, production
context and its Zeroize/Drop implementation remain unchanged. It neither removes
Drop nor clones or replaces production context/token definitions.

No product check, build, Cargo command or formatter ran in the repair checkout.
The sole verifier owns affected native/lint continuation and final batch
acceptance, preserving the original compile failure. Shared-reference currency
and TODO decisions remain with the primary integrator.
