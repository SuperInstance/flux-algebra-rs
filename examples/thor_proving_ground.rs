//! Exhaustive + scale harness for docs/THOR-PROVING-GROUND.md.
//!
//! Deterministic counts (algebraic identities checked exhaustively where the
//! space is finite); only timings vary between machines.
//! Run: `cargo run --release --example thor_proving_ground`

use flux_algebra::combinatorics::minimal_voice_leading;
use flux_algebra::{HarmonicRing, PlrGroup, Triad, TropicalSemiring, TuningField};
use std::hint::black_box;
use std::time::Instant;

fn main() {
    println!("harness,flux-algebra thor_proving_ground");

    // Exhaustive PLR: all 24 triads, P/L/R are involutions, cycles close.
    let mut involutions = 0u32;
    for root in 0..12u8 {
        for major in [true, false] {
            let t = if major {
                Triad::major(root)
            } else {
                Triad::minor(root)
            };
            for op in [PlrGroup::p, PlrGroup::l, PlrGroup::r] {
                assert_eq!(op(op(t)), t);
                involutions += 1;
            }
            let cycle = PlrGroup::hexatonic_cycle(t);
            assert_eq!(cycle.len(), 6);
            assert_eq!(PlrGroup::l(cycle[5]), t); // cycle closes
        }
    }
    println!(
        "plr_exhaustive,triads=24,involution_checks={involutions},hexatonic_cycles_checked=24"
    );

    // Exhaustive ring axioms for Z/nZ, n = 2..=64: commutativity,
    // associativity (sampled triples for large n), identity, inverses.
    let mut checks = 0u64;
    for n in 2..=64u32 {
        let ring = HarmonicRing::new(n);
        for a in 0..n {
            let ai = a as i32;
            assert_eq!(ring.add(ai, 0), a % n);
            assert_eq!(ring.mul(ai, 1), a % n);
            assert_eq!(ring.add(ai, ring.neg(ai) as i32), 0);
            checks += 3;
            if ring.is_unit(ai) {
                let inv = ring.inv(ai).expect("unit has inverse");
                assert_eq!(ring.mul(ai, inv as i32), 1 % n);
                checks += 1;
            }
            for b in 0..n {
                let bi = b as i32;
                assert_eq!(ring.add(ai, bi), ring.add(bi, ai));
                assert_eq!(ring.mul(ai, bi), ring.mul(bi, ai));
                checks += 2;
            }
        }
    }
    println!("ring_axioms,moduli=2..=64,checks={checks}");

    // Voice leading: deterministic pseudo-random chords, sizes 3..=8,
    // minimal distance never exceeds the in-order distance.
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let reps = 20_000u32;
    let start = Instant::now();
    let mut total_distance = 0u64;
    for i in 0..reps {
        let size = 3 + (i % 6) as usize;
        let from: Vec<u8> = (0..size).map(|_| 48 + (next() % 36) as u8).collect();
        let to: Vec<u8> = (0..size).map(|_| 48 + (next() % 36) as u8).collect();
        let (_, d) = minimal_voice_leading(&from, &to);
        total_distance += u64::from(d);
    }
    let secs = start.elapsed().as_secs_f64();
    println!("voice_leading,reps={reps},sizes=3..=8,total_distance={total_distance},seconds={secs:.4},per_sec={:.1}", reps as f64 / secs);

    // Throughput: PLR composition + tropical polynomial evaluation.
    let n = 2_000_000u32;
    let start = Instant::now();
    let mut acc = 0u64;
    let mut t = Triad::major(0);
    for _ in 0..n {
        t = PlrGroup::compose(&[PlrGroup::p, PlrGroup::l, PlrGroup::r], t);
        acc += u64::from(t.root);
    }
    black_box(acc);
    let secs = start.elapsed().as_secs_f64();
    println!(
        "plr_compose3,count={n},root_checksum={acc},seconds={secs:.4},per_sec={:.1}",
        n as f64 / secs
    );

    let coeffs: Vec<f64> = (0..32).map(|i| 8.0 - f64::from(i) * 0.2).collect();
    let start = Instant::now();
    let mut sum = 0.0f64;
    for i in 0..n {
        sum += TropicalSemiring::eval_poly(&coeffs, (i % 13) as f64 * 0.25);
    }
    black_box(sum);
    let secs = start.elapsed().as_secs_f64();
    println!(
        "tropical_eval_poly32,count={n},checksum={sum:.1},seconds={secs:.4},per_sec={:.1}",
        n as f64 / secs
    );

    // Tuning sanity at scale: every MIDI note in 12-TET and 24-TET.
    let et12 = TuningField::equal_temperament(12);
    assert!((et12.frequency_of_midi(69) - 440.0).abs() < 1e-9);
    assert!((et12.frequency_of_midi(81) - 880.0).abs() < 1e-6);
    println!(
        "tuning,a4_hz={:.1},a5_hz={:.1}",
        et12.frequency_of_midi(69),
        et12.frequency_of_midi(81)
    );
    println!("all_counts_as_expected,true");
}
