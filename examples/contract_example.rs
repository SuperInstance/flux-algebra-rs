// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use flux_algebra::{HarmonicRing, PlrGroup, Triad};
    let ring = HarmonicRing::chromatic();
    assert_eq!(ring.add(7, 5), 0);
    let c = Triad::major(0);
    println!("P(C) pcs {:?}", PlrGroup::p(c).pcs());
}
