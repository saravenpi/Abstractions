//! Tests of knockback: it follows mass, grows with the blow and never pushes a part out of its socket.

use super::knock::knock;
use super::tune::FLINCH_PUSH;

/// Masses in kilograms and lengths in metres of a small, a middle and two large animals.
const BODIES: [(f32, f32); 4] = [(0.4, 0.15), (5.0, 0.4), (60.0, 1.5), (600.0, 3.0)];

/// The same blow pushes a heavier animal no further in body lengths, and a horse less far than a deer
/// in metres too; the lighter ones may reach the cap, which grows with their length.
#[test]
fn the_same_blow_pushes_a_heavier_animal_less() {
    for joules in [20.0, 100.0, 400.0] {
        let pushes = BODIES.map(|(mass, length)| knock(joules, mass, length));
        let shares = BODIES.map(|(mass, length)| knock(joules, mass, length) / length);
        assert!(
            shares.windows(2).all(|w| w[0] >= w[1]) && shares[1] > shares[3],
            "{joules} J: {shares:?} body lengths"
        );
        assert!(pushes[3] < pushes[2], "{joules} J: {pushes:?} m");
    }
}

/// A harder blow pushes further until the push reaches its cap, which it never passes.
#[test]
fn a_harder_blow_pushes_further_up_to_the_cap() {
    for (mass, length) in BODIES {
        let pushes = [1.0, 10.0, 100.0, 1.0e4, 1.0e6].map(|j| knock(j, mass, length));
        assert!(
            pushes.windows(2).all(|w| w[0] <= w[1]),
            "{mass} kg: {pushes:?}"
        );
        let cap = FLINCH_PUSH * length;
        assert!(
            pushes.iter().all(|&p| p <= cap + 1e-6),
            "{mass} kg: {pushes:?}"
        );
        assert!((pushes[4] - cap).abs() < 1e-6, "{mass} kg: {pushes:?}");
    }
}
