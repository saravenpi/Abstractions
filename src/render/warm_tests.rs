//! Tests of the clock of the pipeline warm-up: each set of camera passes has its frames, and a
//! warm-up that is cut short leaves the camera as it should be.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{WARM_FRAMES, Warmed, clear, count};

/// The copies are drawn [`WARM_FRAMES`] frames with the passes of the camera, then as many with
/// the other ones, and only then is the warm-up done.
#[test]
fn each_set_of_passes_has_its_frames() {
    let mut world = World::new();
    world.init_resource::<Warmed>();
    let mut others = 0;
    for frame in 1..=3 * WARM_FRAMES {
        world.run_system_once(count).expect("the count runs");
        let warmed = *world.resource::<Warmed>();
        let second = (WARM_FRAMES..2 * WARM_FRAMES).contains(&frame);
        assert_eq!(warmed.other, second, "frame {frame}");
        assert_eq!(warmed.done, frame >= 2 * WARM_FRAMES, "frame {frame}");
        others += u32::from(warmed.other);
    }
    assert_eq!(others, WARM_FRAMES);
}

/// A warm-up that ends while the camera draws with its other passes gives the camera back.
#[test]
fn a_warm_up_cut_short_gives_the_camera_back() {
    let mut world = World::new();
    world.init_resource::<Warmed>();
    for _ in 0..WARM_FRAMES + 3 {
        world.run_system_once(count).expect("the count runs");
    }
    assert!(world.resource::<Warmed>().other);
    world.run_system_once(clear).expect("the clear runs");
    let warmed = *world.resource::<Warmed>();
    assert!(!warmed.other && warmed.done);
}
