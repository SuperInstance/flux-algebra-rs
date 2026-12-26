//! Harmonic ring: Z/nZ ring structure for pitch classes.

use serde::{Deserialize, Serialize};

/// A ring over Z/nZ, representing pitch-class space.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarmonicRing {
    pub n: u32,
}

impl HarmonicRing {
    pub fn new(n: u32) -> Self {
        Self {
            n: if n == 0 { 12 } else { n },
        }
    }
    pub fn chromatic() -> Self {
        Self::new(12)
    }

    /// The modulus; 0 (possible through the field or deserialisation) means 12.
    fn modulus(&self) -> u32 {
        if self.n == 0 {
            12
        } else {
            self.n
        }
    }
    fn reduce(&self, x: i64) -> u32 {
        x.rem_euclid(i64::from(self.modulus())) as u32
    }
    /// Addition mod n (transposition).
    pub fn add(&self, a: i32, b: i32) -> u32 {
        self.reduce(i64::from(a) + i64::from(b))
    }
    /// Multiplication mod n.
    pub fn mul(&self, a: i32, b: i32) -> u32 {
        self.reduce(i64::from(a) * i64::from(b))
    }
    /// Additive inverse.
    pub fn neg(&self, a: i32) -> u32 {
        self.reduce(-i64::from(a))
    }
    /// Subtraction mod n.
    pub fn sub(&self, a: i32, b: i32) -> u32 {
        self.reduce(i64::from(a) - i64::from(b))
    }
    /// Check if element is a unit (has multiplicative inverse).
    pub fn is_unit(&self, a: i32) -> bool {
        gcd(self.reduce(i64::from(a)), self.modulus()) == 1
    }
    /// Multiplicative inverse if it exists.
    pub fn inv(&self, a: i32) -> Option<u32> {
        // extended Euclid: s * a = r (mod n) throughout
        let (mut r0, mut r1) = (i64::from(self.modulus()), i64::from(self.reduce(a.into())));
        let (mut s0, mut s1) = (0i64, 1i64);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (s0, s1) = (s1, s0 - q * s1);
        }
        (r0 == 1).then(|| self.reduce(s0))
    }
    /// Transpose a pitch class sequence.
    pub fn transpose(&self, notes: &[u32], interval: i32) -> Vec<u32> {
        notes
            .iter()
            .map(|&n| self.reduce(i64::from(n) + i64::from(interval)))
            .collect()
    }
    /// Invert a pitch class sequence around axis.
    pub fn invert(&self, notes: &[u32], axis: i32) -> Vec<u32> {
        notes
            .iter()
            .map(|&n| self.reduce(i64::from(axis) - i64::from(n)))
            .collect()
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_chromatic() {
        let r = HarmonicRing::chromatic();
        assert_eq!(r.add(7, 5), 0);
        assert_eq!(r.mul(7, 7), 1);
    }
    #[test]
    fn test_inv() {
        let r = HarmonicRing::chromatic();
        assert_eq!(r.inv(7), Some(7));
        assert_eq!(r.inv(2), None);
    }
    #[test]
    fn test_transpose() {
        let r = HarmonicRing::chromatic();
        assert_eq!(r.transpose(&[0, 4, 7], 5), vec![5, 9, 0]);
    }
}
