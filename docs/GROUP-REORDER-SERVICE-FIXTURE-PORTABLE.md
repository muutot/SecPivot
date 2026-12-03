# Portable bounded reorder service fixture

This self-contained integration starts from Root source
`aad34a2034f4337e1ed4d188c3782afce45861b6`, which lacked
`tests/group-reorder-service.test.mjs`. It adds that complete final test blob
from independent bounded-settlement correction
`264c436350334272ff69ad7e142c0c5f3f25f1be`.
The exact Git blob is `7f1081b94e87d27d0a86e0721bd70486b81dfac0`.
Original frozen fixture preparation is
`cea3d2dee0472510e659d6609cc21fe66ee4d41f`, based on
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b`; its original file
SHA-256 is
`a6097556d074647d5ee07db75b84616a0b348ce8c229b3161b78cb8835a2de31`.
No other earlier preparation or production changes are replayed.

The original suite hang log SHA-256 is
`582d49dabe06a9090e28d148616e044925571eae1eb2c2ef3dec2d3a6f53baab`.
The sole verifier then ran the bounded fixture against the immutable original
service and obtained one direct failure:
`Unexpected stale-source mutation: offeraba`.
That diagnostic log SHA-256 is
`dadbe60e4e7c036864d1ca1709710c56830c78f480557bc5dcffe0583f20e136`;
diagnostic freeze SHA-256 is
`951155428b4c4bbd06ee86448b6da40e5260be8b0fad7cf43e2e987fb0668e71`.
Original suite/diagnostic artifacts under `.workbuddy/todo-verification/`
remain immutable and distinct from repaired acceptance.

The full file retains all four real service paths with exact offer/flush/args/
raw publication/revision assertions, invalid input/offer/config/result controls,
native no-op publication and every caller/active/ABA/epoch/close rejection at
offer and mutation boundaries. Expected-rejection settlement permits at most
100 event-loop turns. Unexpected mutation IPC is rejected/released and
independently fails; timeout also fails after cleanup. Rejection and
no-revision-2 publication oracles remain unchanged.

Root should cherry-pick this portable source commit with `-x` rather than
replaying the whole original preparation or a modify-file patch against a
missing file. The separate service production fix is
`93187747743004a5ad4a1a2c54ddf04b0abdbeee`; this test integration
does not modify production, settings, IPC, native sources, CSS or markup.

The repair agent performs source/blob/diff review only. No product checks,
builds, Cargo, UI or formatter runs here. The sole verifier owns assembled
affected continuation, and no TODO or repaired acceptance is claimed.
