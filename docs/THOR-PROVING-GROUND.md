# Thor proving ground — flux-algebra 0.2.0

Measured 2026-12-26 by running the shipped harness in release mode:

```sh
cargo run --release --example thor_proving_ground
```

Machines: **Thor** (Jetson AGX Thor, aarch64, 14 cores, rustc 1.100.1) and
**ProArt** (WSL2 x86_64, cargo 1.93.1) as cross-check. Every deterministic
count and checksum matched exactly between the two machines; only timings
differ.

## Exhaustive checks (both machines, identical)

- PLR group: all 24 triads — P, L, R each verified as involutions
  (72 checks); all 24 PL hexatonic cycles have length 6 and close.
- Harmonic rings Z/nZ for n = 2..=64: 186,374 axiom checks (identity,
  additive inverse, unit inverses, commutativity of + and *).
- Voice leading: 20,000 deterministic pseudo-random chords, sizes 3-8,
  total minimal distance 690,223 semitones on both machines.
- Tuning: A4 = 440.0 Hz, A5 = 880.0 Hz in 12-TET.

## Throughput

| Workload | Count | Thor sec | Thor /sec | ProArt sec | ProArt /sec |
|---|---:|---:|---:|---:|---:|
| Minimal voice leading, sizes 3-8 | 20,000 | 0.0088 | 2,275,641 | 0.0051 | 3,904,978 |
| PLR compose (P then L then R) | 2,000,000 | 0.0499 | 40,062,705 | 0.0260 | 76,932,691 |
| Tropical eval, degree-31 poly | 2,000,000 | 0.1711 | 11,688,041 | 0.1978 | 10,111,606 |

Checksums: PLR root checksum 5,000,000 and tropical checksum 15,046,148.6
on both machines. Full test suite also passed on both (21 unit +
8 integration + 3 repair + 1 doctest).
