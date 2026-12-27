# Thor proving ground — huffman-entropy 0.2.0

Measured 2026-12-26 (AKST) on two boxes, `CARGO_BUILD_JOBS=2`, sequential:
ProArt (WSL, x86_64, cargo 1.93.1) and Jetson AGX Thor (aarch64, cargo 1.100.1).
Reproduce: `cargo run --example proving_ground` (deterministic, seeded/fixed inputs).

| check | ProArt | Thor |
|---|---|---|
| tests passed | 25 | 25 |
| test exit | 0 | 0 |
| clippy --all-targets -D warnings exit | 0 | 0 |
| fmt --check exit | 0 | 0 |
| cargo test wall (incl. compile/contention) | 3s | 2s |

Proving-ground example output (parity: **MATCH**):

```
ProArt: PROVING huffman-entropy entropy=2.000000000 encoded_bits=6 codes=4 checksum=2000006004
Thor:   PROVING huffman-entropy entropy=2.000000000 encoded_bits=6 codes=4 checksum=2000006004
```

License: MIT (manifest + LICENSE file checked). Metadata: homepage,
documentation (docs.rs), readme, keywords, categories completed 2026-12-26.
