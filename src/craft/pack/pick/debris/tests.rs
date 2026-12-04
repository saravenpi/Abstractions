//! Tests of the pile of debris: a break throws at most eight chunks, the pile never holds more than
//! sixty-four and gives up the oldest first, and a chunk goes once it has lain twenty seconds.

use bevy::prelude::*;

use super::super::tune::{DEBRIS, DEBRIS_LIFE};
use super::Pile;

/// Twenty breaks that each want a dozen chunks throw eight each, and the pile stays at sixty-four,
/// the chunks of the first breaks given up first.
#[test]
fn pool_capped() {
    let mut world = World::new();
    let mut pile = Pile::default();
    let mut gone = Vec::new();
    let mut first = None;
    for blow in 0..20 {
        let throw = pile.admit(12, &mut gone);
        assert_eq!(throw, DEBRIS.0);
        for _ in 0..throw {
            let chunk = world.spawn_empty().id();
            first.get_or_insert(chunk);
            pile.push(chunk, blow as f32);
        }
        assert!(pile.live.len() <= DEBRIS.1, "{}", pile.live.len());
    }
    assert_eq!(pile.live.len(), DEBRIS.1);
    assert_eq!(gone.len(), 20 * DEBRIS.0 - DEBRIS.1);
    assert_eq!(gone.first().copied(), first);
}

/// A chunk goes once it has lain its life, and not a moment before.
#[test]
fn chunks_go_after_their_life() {
    let mut world = World::new();
    let mut pile = Pile::default();
    let (early, late) = (world.spawn_empty().id(), world.spawn_empty().id());
    pile.push(early, 0.0);
    pile.push(late, 5.0);
    let mut gone = Vec::new();
    pile.expire(DEBRIS_LIFE - 0.1, &mut gone);
    assert!(gone.is_empty());
    pile.expire(DEBRIS_LIFE + 1.0, &mut gone);
    assert_eq!(gone, vec![early]);
    assert_eq!(pile.live.len(), 1);
}
