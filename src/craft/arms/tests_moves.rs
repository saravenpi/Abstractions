//! Timing table tests: every move is told, connects and recovers, heavier families are slower,
//! and every move has its own wire id.

use super::{MOVESETS, move_id, moveset};

/// Shortest windup a hand weapon may have, so a player can read the blow, in seconds.
const TOLD: f32 = 0.1;

/// Every move has a windup, an active window and a recovery; hand moves are told and end in
/// under two seconds.
#[test]
fn every_move_has_three_phases() {
    for set in &MOVESETS {
        for step in set.moves {
            assert!(step.windup > 0.0, "{} {}", set.id, step.name);
            assert!(
                step.active > 0.0 && step.recover > 0.0,
                "{} {}",
                set.id,
                step.name
            );
            if set.id < 20 {
                assert!(step.windup >= TOLD, "{} {}", set.id, step.name);
                assert!(step.windup + step.active + step.recover < 2.0);
            }
        }
    }
}

/// The knife is the quickest, the maul the slowest, and every heavy is slower than its first light.
#[test]
fn heavier_families_swing_slower() {
    let total = |id: u16, at: usize| {
        let step = moveset(id).expect("the moveset").moves[at];
        step.windup + step.active + step.recover
    };
    for set in MOVESETS.iter().filter(|set| set.id < 20) {
        assert!(total(1, 0) <= total(set.id, 0));
        assert!(total(9, 0) >= total(set.id, 0));
        assert!(total(set.id, 3) > total(set.id, 0), "{}", set.id);
        assert!(set.moves[3].heavy && !set.moves[0].heavy);
    }
}

/// Move ids never collide across movesets.
#[test]
fn move_ids_are_unique() {
    let mut seen = Vec::new();
    for set in &MOVESETS {
        assert!(set.moves.len() < 16);
        for at in 0..set.moves.len() {
            let id = move_id(set.id, at);
            assert!(!seen.contains(&id), "{id}");
            seen.push(id);
        }
    }
}
