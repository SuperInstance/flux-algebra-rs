# Changelog

## 0.2.2

Textbook documentation release: README rewritten to textbook standard (mathematics, worked examples, API, complexity, limits) verified against the source; no code or API changes.

## 0.2.1

Hardening release: version 0.2.0->0.2.1; README related-crates cross-links.

## 0.2.0

- `equal_temperament` gives `2^(i/n)` (0.1.0 gave `2^i / n`).
- `frequency` climbs an octave per turn of the scale; an empty scale gives NaN.
- `minimal_voice_leading` is exact for any number of voices. Chords of different size give `u32::MAX`, not 0.
- No panic or overflow for any ring modulus, argument or triad root.
- NaN is no longer dropped by tropical addition; `pow(a, 0)` is 0 for every `a`.
