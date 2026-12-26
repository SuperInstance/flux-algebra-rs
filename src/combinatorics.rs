//! Voice-leading combinatorics: minimal voice leading via smoothness.
//!
//! Notes are pitches and motion is counted on a line: from 11 to 0 is 11 steps,
//! not 1. Nothing here wraps at the octave.

/// Sum of the absolute motion of each voice. `u32::MAX` if the two chords have
/// different numbers of voices.
pub fn voice_leading_distance(from: &[u8], to: &[u8]) -> u32 {
    if from.len() != to.len() {
        return u32::MAX;
    }
    from.iter()
        .zip(to)
        .fold(0, |d, (&a, &b)| d.saturating_add(u32::from(a.abs_diff(b))))
}

/// The arrangement of `to` that moves the voices least, and that distance.
///
/// Exact for any number of voices: the lowest voice goes to the lowest note,
/// the next to the next, and so on. Chords of different sizes give an empty
/// arrangement and `u32::MAX`.
pub fn minimal_voice_leading(from: &[u8], to: &[u8]) -> (Vec<u8>, u32) {
    if from.len() != to.len() {
        return (Vec::new(), u32::MAX);
    }
    let mut voices: Vec<usize> = (0..from.len()).collect();
    voices.sort_by_key(|&i| from[i]);
    let mut notes = to.to_vec();
    notes.sort_unstable();
    let mut arranged = vec![0; to.len()];
    for (voice, note) in voices.into_iter().zip(notes) {
        arranged[voice] = note;
    }
    let distance = voice_leading_distance(from, &arranged);
    (arranged, distance)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_vl_distance() {
        assert_eq!(voice_leading_distance(&[0, 4, 7], &[0, 3, 7]), 1);
    }
    #[test]
    fn test_minimal() {
        let (perm, d) = minimal_voice_leading(&[0, 4, 7], &[5, 9, 0]);
        // Result must be a genuine permutation of the target.
        let mut sorted_perm = perm.clone();
        sorted_perm.sort_unstable();
        let mut sorted_to = vec![5, 9, 0];
        sorted_to.sort_unstable();
        assert_eq!(sorted_perm, sorted_to);
        // Reported distance must match an independent recomputation.
        assert_eq!(d, voice_leading_distance(&[0, 4, 7], &perm));
        assert!(d <= 20);
    }
    #[test]
    fn test_minimal_heuristic_large() {
        // 8 voices: this previously hit a silent stub that returned the
        // *unpermuted* target together with a fabricated distance (u32::MAX)
        // and never actually searched. Now it must return a real permutation
        // of `to` whose distance matches an independent recomputation, and
        // the distance must be an ordinary small number rather than u32::MAX.
        // (`to` is `from` shifted up one semitone, so the voices genuinely
        // move — the minimal distance is 1 per voice, 8 total.)
        let from = vec![0, 2, 4, 5, 7, 9, 11, 12];
        let to = vec![1, 3, 5, 6, 8, 10, 12, 13];
        let (perm, d) = minimal_voice_leading(&from, &to);
        assert_eq!(perm.len(), to.len());
        // perm must be a true permutation of `to`.
        let mut a = perm.clone();
        a.sort_unstable();
        let mut b = to.clone();
        b.sort_unstable();
        assert_eq!(a, b);
        // Reported distance must equal a fresh recomputation against the
        // returned permutation — i.e. the distance is honest, not fabricated.
        assert_eq!(d, voice_leading_distance(&from, &perm));
        // Must not be the stub's fabricated sentinel.
        assert_ne!(d, u32::MAX);
        // Each voice moves one semitone -> total distance is 8.
        assert_eq!(d, 8);
    }
}
