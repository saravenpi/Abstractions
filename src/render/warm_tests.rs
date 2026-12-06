//! Tests of the clock of the pipeline warm-up: the copies have their frames and then go, and a
//! warm-up that is cut short ends at once.
//!
//! Rewritten on purpose: the camera no longer changes its passes, so the warm-up no longer draws a
//! phase with each other set of passes. One round of [`WARM_FRAMES`] frames covers its pipelines.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{Speck, WARM_FRAMES, Warmed, clear, count};

/// Returns a world with a fresh warm-up and one copy on screen.
fn warming() -> World {
    let mut world = World::new();
    world.init_resource::<Warmed>();
    world.spawn(Speck);
    world
}

/// Returns how many copies are still on screen.
fn specks(world: &mut World) -> usize {
    world
        .query_filtered::<(), With<Speck>>()
        .iter(world)
        .count()
}

/// The copies stay [`WARM_FRAMES`] frames, the warm-up is done on the last one, the copies go
/// then, and later frames change nothing.
#[test]
fn the_copies_have_their_frames_then_go() {
    let mut world = warming();
    for frame in 1..=WARM_FRAMES * 3 {
        world.run_system_once(count).expect("the count runs");
        let warmed = *world.resource::<Warmed>();
        assert_eq!(warmed.frames, frame);
        assert_eq!(warmed.done, frame >= WARM_FRAMES, "frame {frame}");
        assert_eq!(
            specks(&mut world),
            usize::from(frame < WARM_FRAMES),
            "frame {frame}"
        );
    }
}

/// A warm-up that ends before its frames are drawn is done and takes its copies away.
#[test]
fn a_warm_up_cut_short_ends_at_once() {
    let mut world = warming();
    for _ in 0..WARM_FRAMES / 2 {
        world.run_system_once(count).expect("the count runs");
    }
    assert!(!world.resource::<Warmed>().done);
    world.run_system_once(clear).expect("the clear runs");
    assert!(world.resource::<Warmed>().done);
    assert_eq!(specks(&mut world), 0);
}
