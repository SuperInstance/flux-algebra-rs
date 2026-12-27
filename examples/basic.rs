//! A tour of flux-algebra: ring, PLR group, tropical semiring, tuning,
//! and exact minimal voice leading.

use flux_algebra::combinatorics::minimal_voice_leading;
use flux_algebra::{HarmonicRing, PlrGroup, Triad, TropicalSemiring, TuningField};

fn main() {
    // Pitch-class ring Z/12Z.
    let ring = HarmonicRing::chromatic();
    assert_eq!(ring.add(7, 5), 0);
    assert_eq!(ring.transpose(&[0u32, 4, 7], 5), vec![5, 9, 0]);
    println!("C major transposed +5 -> F major pitch classes [5, 9, 0]");

    // Neo-Riemannian PLR transformations and the hexatonic cycle.
    let c = Triad::major(0);
    println!(
        "P(C) root {} major={}; L(C) root {} major={}; R(C) root {} major={}",
        PlrGroup::p(c).root,
        PlrGroup::p(c).major,
        PlrGroup::l(c).root,
        PlrGroup::l(c).major,
        PlrGroup::r(c).root,
        PlrGroup::r(c).major
    );
    let cycle = PlrGroup::hexatonic_cycle(c);
    assert_eq!(cycle.len(), 6);
    assert_eq!(PlrGroup::l(cycle[5]), c); // next L step closes the cycle
    println!("PL hexatonic cycle closes after 6 triads");

    // Tropical (min-plus) semiring: add = min, mul = +.
    assert_eq!(TropicalSemiring::add(3.0, 5.0), 3.0);
    assert_eq!(TropicalSemiring::eval_poly(&[1.0, 2.0, 0.0], 3.0), 1.0);
    println!("tropical polynomial min(1, 2+3, 0+6) = 1");

    // Tuning fields.
    let et = TuningField::equal_temperament(12);
    assert!((et.frequency_of_midi(69) - 440.0).abs() < 1e-9);
    let ji = TuningField::just_intonation();
    println!(
        "A4 = {:.1} Hz; just major third is {:.2} cents from ET",
        et.frequency_of_midi(69),
        ji.cents_deviation(ji.intervals[2])
    );

    // Exact minimal voice leading: C major voicing to F major voicing.
    let (voicing, distance) = minimal_voice_leading(&[60, 64, 67], &[65, 69, 72]);
    println!("minimal voice leading to {voicing:?} costs {distance} semitones total");
}
