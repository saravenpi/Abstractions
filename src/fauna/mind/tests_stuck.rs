//! Tests of the parts of the mind on their own: the ring never picks a closed way and does not flip
//! between two ways as good as each other, and the watch of an animal's progress detours, then gives up.

use bevy::math::Vec2;

use super::ring::{HARD, Ring, SLOTS, slot, way};
use super::stuck::Stuck;
use super::tune::{DETOUR, GIVE_UP, SOFT, TRIES, WINDOW};

/// The ring takes the wish itself when nothing is in the way, a way beside it when the wish is closed,
/// a clean way before one that only warns, and nothing at all when every way is closed.
#[test]
fn the_ring_takes_the_best_open_way() {
    let wish = Vec2::X;
    let mut ring = Ring::default();
    ring.seek(wish, 1.0);
    let open = ring.pick(Vec2::ZERO).expect("an open ring has a way");
    assert!(open.dot(wish) > 0.99, "it left its wish for {open}");
    ring.shun(wish, 0.8, HARD);
    let round = ring.pick(Vec2::ZERO).expect("the sides are open");
    assert!(ring.danger[slot(round)] < HARD, "it picked a closed way");
    assert!(round.dot(wish) > 0.0 && round.dot(wish) < 0.8, "{round}");
    ring.danger[slot(round)] = SOFT;
    let clean = ring.pick(Vec2::ZERO).expect("other ways are open");
    assert!(ring.danger[slot(clean)] < SOFT, "it took a way that warns");
    ring.danger = [HARD; SLOTS];
    assert_eq!(ring.pick(Vec2::ZERO), None);
}

/// With the wish closed and both sides as good as each other, the ring keeps the side it already goes,
/// whichever it is: it does not flip between the two from one thought to the next.
#[test]
fn the_ring_keeps_the_side_it_goes() {
    let mut ring = Ring::default();
    ring.seek(Vec2::X, 1.0);
    ring.shun(Vec2::X, 0.8, HARD);
    for side in [way(2), way(SLOTS - 2)] {
        let kept = ring.pick(side).expect("a side is open");
        assert!(kept.dot(side) > 0.8, "going {side}, it flipped to {kept}");
    }
}

/// An animal that does not move for a window detours aside, then to the other side, then straight
/// back; after [`TRIES`] detours it gives up and rests, and after its rest it wishes its goal again.
#[test]
fn a_stuck_animal_detours_then_gives_up() {
    let (wish, dt) = (Vec2::X, 0.1);
    let mut stuck = Stuck::default();
    let window = (WINDOW / dt).ceil() as usize + 1;
    let mut tried = Vec::new();
    for _ in 0..TRIES {
        let found = (0..window).any(|_| stuck.watch(Vec2::ZERO, 2.0, dt));
        assert!(found, "it did not notice it was stuck");
        tried.push(stuck.bend(wish, 1.0).expect("a detour"));
    }
    assert!(tried[0].perp_dot(wish).abs() > 0.8, "{:?}", tried[0]);
    assert!(tried[0].dot(tried[1]) < 0.0, "the same side twice");
    assert!(tried[2].dot(wish) < -0.9, "the third try does not back off");
    let _ = (0..window).any(|_| stuck.watch(Vec2::ZERO, 2.0, dt));
    assert!(stuck.resting() && stuck.bend(wish, 1.0).is_none());
    for _ in 0..(GIVE_UP / dt) as usize + 2 {
        stuck.watch(Vec2::ZERO, 2.0, dt);
    }
    assert_eq!(stuck.bend(wish, 1.0), Some(wish), "it never tried again");
}

/// An animal that moves as asked is never stuck, and a detour ends after [`DETOUR`] seconds.
#[test]
fn a_moving_animal_is_not_stuck() {
    let dt = 0.1;
    let mut stuck = Stuck::default();
    for k in 0..200 {
        let at = Vec2::X * 2.0 * dt * k as f32;
        assert!(!stuck.watch(at, 2.0, dt), "stuck while moving at step {k}");
    }
    let mut held = Stuck::default();
    let _ = (0..20).any(|_| held.watch(Vec2::ZERO, 2.0, dt));
    assert_ne!(held.bend(Vec2::X, 1.0), Some(Vec2::X));
    for k in 0..(DETOUR / dt) as usize + 1 {
        held.watch(Vec2::Y * k as f32, 2.0, dt);
    }
    assert_eq!(held.bend(Vec2::X, 1.0), Some(Vec2::X));
}
