use flux_algebra::combinatorics::{minimal_voice_leading, voice_leading_distance};
use flux_algebra::{HarmonicRing, Triad, TropicalSemiring, TuningField};

fn brute(from: &[u8], rest: &mut Vec<u8>, i: usize) -> u32 {
    if i == from.len() {
        return 0;
    }
    let mut best = u32::MAX;
    for j in 0..rest.len() {
        let t = rest.remove(j);
        best = best.min(u32::from(from[i].abs_diff(t)) + brute(from, rest, i + 1));
        rest.insert(j, t);
    }
    best
}

#[test]
fn voice_leading_is_minimal_for_any_size() {
    let mut s = 3u64;
    let mut next = |m: u64| {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((s >> 33) % m) as u8
    };
    for _ in 0..400 {
        let n = 1 + usize::from(next(8));
        let from: Vec<u8> = (0..n).map(|_| next(30)).collect();
        let to: Vec<u8> = (0..n).map(|_| next(30)).collect();
        let (perm, d) = minimal_voice_leading(&from, &to);
        assert_eq!(d, brute(&from, &mut to.clone(), 0), "{from:?} {to:?}");
        assert_eq!(d, voice_leading_distance(&from, &perm));
    }
    assert_eq!(minimal_voice_leading(&[1, 2], &[1]).1, u32::MAX);
    assert_eq!(voice_leading_distance(&[1, 2], &[1]), u32::MAX);
}

#[test]
fn extreme_inputs_do_not_panic() {
    for n in [0u32, 1, 12, u32::MAX] {
        let r = HarmonicRing { n };
        for a in [i32::MIN, -1, 0, 5, i32::MAX] {
            for b in [i32::MIN, 7, i32::MAX] {
                let m = i128::from(if n == 0 { 12 } else { n });
                assert_eq!(
                    i128::from(r.mul(a, b)),
                    (i128::from(a) * i128::from(b)).rem_euclid(m)
                );
                assert_eq!(
                    i128::from(r.sub(a, b)),
                    (i128::from(a) - i128::from(b)).rem_euclid(m)
                );
            }
            if let Some(x) = r.inv(a) {
                let m = i128::from(if n == 0 { 12 } else { n });
                assert_eq!((i128::from(a) * i128::from(x)).rem_euclid(m), 1 % m);
            }
        }
        r.transpose(&[u32::MAX], i32::MAX);
    }
    let t = Triad::major(255);
    assert!(t.pcs()[1] < 12 && flux_algebra::PlrGroup::l(t).root < 12);
    assert!(TuningField::equal_temperament(0).frequency(3).is_nan());
    assert!(TuningField::equal_temperament(usize::MAX)
        .frequency(0)
        .is_nan());
}

#[test]
fn degrees_climb_octaves_and_nan_is_not_hidden() {
    let et = TuningField::equal_temperament(12);
    assert!((et.frequency(12) - 880.0).abs() < 1e-9);
    assert!((et.frequency(31) - 440.0 * 2f64.powf(31.0 / 12.0)).abs() < 1e-9);
    assert!(TropicalSemiring::add(f64::NAN, 5.0).is_nan());
    assert!(TropicalSemiring::eval_poly(&[f64::NAN, 1.0], 0.0).is_nan());
    assert_eq!(TropicalSemiring::pow(f64::INFINITY, 0), 0.0);
    assert_eq!(TropicalSemiring::eval_poly(&[2.0, 1.0], f64::INFINITY), 2.0);
}
