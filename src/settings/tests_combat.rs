//! Tests of the difficulty of fights.

use super::Combat;

/// The difficulty steps from Relaxed to Hard and stays on its ends; harder takes more harm, holds
/// more poise and parries in a tighter window.
#[test]
fn the_difficulty_steps_and_scales() {
    assert_eq!(Combat::Normal.moved(1), Combat::Hard);
    assert_eq!(Combat::Hard.moved(1), Combat::Hard);
    assert_eq!(Combat::Relaxed.moved(-1), Combat::Relaxed);
    let [easy, hard] = [Combat::Relaxed, Combat::Hard];
    assert!(easy.taken() < 1.0 && hard.taken() > 1.0);
    assert!(easy.poise() < hard.poise() && easy.parry() > hard.parry());
    assert_eq!(Combat::default(), Combat::Normal);
}
