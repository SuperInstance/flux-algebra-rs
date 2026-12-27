# flux-algebra

Algebraic structures for music theory — pure Rust port of the
[flux-algebra](https://github.com/SuperInstance/flux-algebra) family.

Four small structures, each a piece of textbook algebra wearing musical
clothes: the pitch-class ring `Z/nZ`, the Neo-Riemannian PLR group of triad
transformations, the tropical (min-plus) semiring, and tuning fields
(equal temperament and 5-limit just intonation) — plus exact minimal
voice-leading. Only dependency: `serde`.

> **Naming.** The repository is `flux-algebra-rs`, but the Cargo package (and
> therefore the crate you import) is named **`flux-algebra`** — i.e.
> `use flux_algebra::...`. The `-rs` suffix is only the repo name.

## Install

```toml
[dependencies]
flux-algebra = "0.2"
```

Or `cargo add flux-algebra`.

## 1. The pitch-class ring `Z/nZ`

Identify pitches that differ by an octave. With 12 semitones per octave a
pitch class is a residue modulo 12 — C = 0, C♯ = 1, ..., B = 11 — and the
set of residues with addition and multiplication mod 12 is the ring
`Z/12Z`. Transposition is addition, inversion is negation (about an axis),
and the musically meaningful multiplications are the *units*: residues
coprime to 12, namely {1, 5, 7, 11}, which are exactly the multipliers that
permute the pitch classes. `7` is its own inverse (`7*7 = 49 ≡ 1`), which is
why the circle of fifths (step 7) and circle of fourths (step 5) generate
the same cycle in opposite directions. `HarmonicRing::new(n)` generalises to
`Z/nZ` for any `n` (microtonal divisions included); `n = 0` is treated as
12 rather than dividing by zero. Inverses are computed by the extended
Euclidean algorithm and return `None` for non-units — in `Z/12Z`, `inv(2)`
does not exist, because doubling is two-to-one.

```rust
use flux_algebra::HarmonicRing;

let ring = HarmonicRing::chromatic();       // Z/12Z
assert_eq!(ring.add(7, 5), 0);              // fifth + fourth = octave
assert_eq!(ring.mul(7, 7), 1);              // 49 mod 12
assert_eq!(ring.inv(7), Some(7));
assert_eq!(ring.inv(2), None);              // 2 is not a unit mod 12
assert_eq!(ring.transpose(&[0u32, 4, 7], 5), vec![5, 9, 0]); // C major -> F major
assert_eq!(ring.invert(&[0u32, 4, 7], 0), vec![0, 8, 5]);    // about C
```

## 2. Neo-Riemannian PLR transformations

A major or minor triad is `(root, quality)`; its pitch classes are
`{r, r+4, r+7}` (major) or `{r, r+3, r+7}` (minor), mod 12. Three
transformations move between triads while holding two common tones and
moving the third by semitone or whole tone — maximal smoothness, which is
why film scores love them:

| Op | Name | Major triad on `r` | Minor triad on `r` | Example |
|---|---|---|---|---|
| `P` | Parallel | minor on `r` | major on `r` | C → Cm (holds C, G) |
| `L` | Leading-tone exchange | minor on `r+4` | major on `r-4` | C → Em (holds E, G); Am → F (holds A, C) |
| `R` | Relative | minor on `r+9` | major on `r+3` | C → Am (holds C, E) |

Each is an *involution*: applying it twice returns the original triad
(`L(L(t)) = t` for all 24 triads; the test suite checks this exhaustively,
because an earlier minor branch of `L` broke it). Together `P, L, R`
generate the PLR group, the symmetry group of the Tonnetz. Alternating `P`
and `L` cycles through six triads — one of Cohn's hexatonic systems — whose
pitch classes form a single augmented hexatonic collection:

```text
C -> Cm -> Ab -> Abm -> E -> Em -> (back to C)
pitch classes used: {0, 3, 4, 7, 8, 11}
```

```rust
use flux_algebra::{PlrGroup, Triad};

assert_eq!(PlrGroup::p(Triad::major(0)), Triad::minor(0));  // C -> Cm
assert_eq!(PlrGroup::l(Triad::major(0)), Triad::minor(4));  // C -> Em
assert_eq!(PlrGroup::r(Triad::major(0)), Triad::minor(9));  // C -> Am
assert_eq!(PlrGroup::l(Triad::minor(9)), Triad::major(5));  // Am -> F

let cycle = PlrGroup::hexatonic_cycle(Triad::major(0));
assert_eq!(cycle.len(), 6);
assert_eq!(cycle[2], Triad::major(8)); // Ab

// compose applies operations left to right.
let t = PlrGroup::compose(&[PlrGroup::p, PlrGroup::l], Triad::major(0));
assert_eq!(t, cycle[2]);
```

Roots are expected in `0..12`. The constructors do not normalise: `third()`
and `fifth()` reduce mod 12, but `pcs()[0]` returns the root as stored, so
`Triad::major(13)` is a malformed triad, not C♯ major.

## 3. The tropical (min-plus) semiring

Replace the operations of arithmetic: tropical "addition" is `min`,
tropical "multiplication" is ordinary `+`. The structure
`(R ∪ {∞}, min, +)` is a semiring — `min` is associative, commutative, and
idempotent with identity `∞`; `+` is associative with identity `0`; and
`+` distributes over `min` because `a + min(b, c) = min(a+b, a+c)`. There is
no subtraction and no additive inverse, which is exactly right for
shortest-path and scheduling problems: the tropical product of two matrices
*is* the all-pairs shortest-path relaxation. A tropical polynomial
`min_i (c_i + i*x)` is a piecewise-linear concave function whose breakpoints
are where two terms tie — the shadow of an algebraic curve, hence "tropical
geometry".

```rust
use flux_algebra::TropicalSemiring;

assert_eq!(TropicalSemiring::add(3.0, 5.0), 3.0);   // min
assert_eq!(TropicalSemiring::mul(3.0, 5.0), 8.0);   // sum
assert_eq!(TropicalSemiring::zero(), f64::INFINITY);
assert_eq!(TropicalSemiring::one(), 0.0);
assert_eq!(TropicalSemiring::pow(2.5, 4), 10.0);    // a added to itself 4 times
// min(0, 2 + x, 1 + 2x) at x = 1 is min(0, 3, 3) = 0.
assert_eq!(TropicalSemiring::eval_poly(&[0.0, 2.0, 1.0], 1.0), 0.0);
```

`add` propagates `NaN` rather than silently dropping it (raw `f64::min`
would return the other operand), so a poisoned input stays visible.

## 4. Tuning fields

Pitch perception is logarithmic: equal *ratios* sound like equal steps. An
`n`-tone equal temperament divides the octave ratio 2 into `n` equal
multiplicative steps of `2^(1/n)`, so degree `i` has ratio `2^(i/n)` above
the base. (Not `2^i / n` — temperament is geometric, not arithmetic; the
test suite guards this because an earlier version got it wrong.) The cent
measures log-ratio in hundredths of a 12-TET semitone:
`cents(r) = 1200 * log2(r)`, so an octave is 1200¢ and a just major third
`5/4` is `1200*log2(1.25) ≈ 386.31¢` — about 13.69¢ flat of the tempered
400¢ third, the audible "colour" difference between just and equal tuning.
`just_intonation()` gives the 5-limit major scale
`1/1, 9/8, 5/4, 4/3, 3/2, 5/3, 15/8`. Frequencies are anchored at
A4 = 440 Hz; `frequency(degree)` wraps degrees into octaves, while
`frequency_of_midi` is always standard 12-TET (`440 * 2^((m-69)/12)`)
regardless of the field's own divisions, because MIDI numbers are defined
that way.

```rust
use flux_algebra::TuningField;

let et = TuningField::equal_temperament(12);
assert!((et.intervals[7] - 1.498307).abs() < 1e-6); // tempered fifth 2^(7/12)
assert!((et.frequency_of_midi(69) - 440.0).abs() < 1e-9); // A4
assert!((et.frequency_of_midi(60) - 261.6256).abs() < 1e-3); // middle C

let ji = TuningField::just_intonation();
assert_eq!(ji.intervals[2], 1.25);                  // just major third 5/4
assert!((ji.cents(1.25) - 386.31).abs() < 0.01);
assert!((ji.cents_deviation(1.25) - (-13.69)).abs() < 0.01);
```

`equal_temperament(0)` and absurd division counts (over
`MAX_DIVISIONS = 100_000`) yield an empty field whose `frequency` is `NaN`,
rather than allocating without bound.

## 5. Minimal voice leading

Given two chords as lists of pitches (actual pitches, not pitch classes —
motion is counted on a line, so 11 → 0 costs 11, not 1), assign target
notes to voices minimising total absolute motion `sum |from_i - to_{pi(i)}|`.
The optimum has a one-line proof: by the rearrangement inequality for the
line, matching the k-th lowest voice to the k-th lowest target note is
optimal — any crossing pair can be uncrossed without increasing total
motion. So the exact answer is two sorts, `O(n log n)`, for any number of
voices; no search is needed. Chords of different sizes return
`(vec![], u32::MAX)`, and `voice_leading_distance` likewise returns
`u32::MAX` on a size mismatch.

```rust
use flux_algebra::combinatorics::{minimal_voice_leading, voice_leading_distance};

assert_eq!(voice_leading_distance(&[0, 4, 7], &[0, 3, 7]), 1); // C -> Cm
let (arranged, distance) = minimal_voice_leading(&[0, 4, 7], &[5, 9, 0]);
assert_eq!(arranged, vec![0, 5, 9]);
assert_eq!(distance, 3);
```

## API summary

| Type | Operations |
|---|---|
| `HarmonicRing` | `new(n)`, `chromatic()`, `add`, `sub`, `mul`, `neg`, `is_unit`, `inv`, `transpose`, `invert` |
| `Triad` | `major(root)`, `minor(root)`, `third`, `fifth`, `pcs` |
| `PlrGroup` | `p`, `l`, `r`, `compose`, `hexatonic_cycle` |
| `TropicalSemiring` | `add = min`, `mul = +`, `pow`, `zero = ∞`, `one = 0`, `eval_poly` |
| `TuningField` | `equal_temperament(n)`, `just_intonation()`, `frequency`, `frequency_of_midi`, `cents`, `cents_deviation` |
| `combinatorics` | `voice_leading_distance`, `minimal_voice_leading` |

## Complexity

Ring and PLR operations are `O(1)` (transpose/invert are `O(n)` in the
number of notes). `eval_poly` is `O(n)` in the number of coefficients.
`minimal_voice_leading` is `O(n log n)`. Building an equal-temperament
field is `O(n)` in the divisions, capped at 100,000.

## Limits

- Pitch classes and triad roots are `u8` values expected in `0..12`; they
  are not validated or normalised on construction.
- Voice leading counts motion on a line with no octave wrap and no
  regard for voice crossing, doubling, or any other rule of part-writing —
  it minimises total semitone motion and nothing else.
- Tuning fields are ratio tables anchored at 440 Hz, not a temperament
  solver: no meantone/well-temperament construction, no pitch spelling.
- The tropical semiring is over `f64`; `∞` is the additive identity and
  `NaN` propagates through `add`/`eval_poly`.

## Examples and tests

```sh
cargo run --example basic
cargo run --release --example thor_proving_ground
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

`basic` walks the ring, PLR group, tropical semiring, tuning fields, and
voice leading. `thor_proving_ground` is the exhaustive/scale harness whose
measured output is recorded in
[docs/THOR-PROVING-GROUND.md](docs/THOR-PROVING-GROUND.md). Coverage spans
ring arithmetic, PLR involutions and the hexatonic cycle, tropical axioms,
temperament ratios and cents, and voice leading checked against exhaustive
search.

## References

- Cohn, R. "Maximally Smooth Cycles, Hexatonic Systems, and the Analysis of
  Late-Romantic Triadic Progressions." *Music Analysis* 15 (1996).
- Tymoczko, D. *A Geometry of Music* (Oxford, 2011) — voice leading as
  geometry; the rearrangement argument in §5.
- Maclagan, D. & Sturmfels, B. *Introduction to Tropical Geometry* (AMS,
  2015), chapter 1.
- Rossing, T. D. *The Science of Sound* — cents and temperament.

## Related

- [flux-algebra](https://github.com/SuperInstance/flux-algebra) — original Python implementation
- [flux-algebra-c](https://github.com/SuperInstance/flux-algebra-c) — C99 port
- [lau-harmonic-analysis](https://crates.io/crates/lau-harmonic-analysis) — Discrete signal processing: DFT/FFT, Fourier series, windows, Haar wavelet, periodograms, numerical Laplace and Z transforms
- [ternary-tensor](https://crates.io/crates/ternary-tensor) — Tensor operations for ternary multi-dimensional arrays

Part of the [SuperInstance](https://github.com/SuperInstance) ecosystem.

## Version history

See [CHANGELOG.md](CHANGELOG.md) and crates.io.

## License

MIT
