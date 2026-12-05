//! Tests of the clock of the pipeline warm-up: each set of camera passes has its frames, every set
//! the camera can carry is drawn, and a warm-up that is cut short leaves the camera as it should be.

use std::collections::HashSet;

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{SETS, WARM_FRAMES, Warmed, clear, count};

/// The copies are drawn [`WARM_FRAMES`] frames with the passes of the camera, then as many with
/// each of the two other sets, and only then is the warm-up done.
///
/// Rewritten on purpose: the warm-up had two phases and missed the prepasses without occlusion.
#[test]
fn each_set_of_passes_has_its_frames() {
    let mut world = World::new();
    world.init_resource::<Warmed>();
    let mut others = 0;
    let last = SETS.len() as u32 * WARM_FRAMES;
    for frame in 1..=last + WARM_FRAMES {
        world.run_system_once(count).expect("the count runs");
        let warmed = *world.resource::<Warmed>();
        let later = (WARM_FRAMES..last).contains(&frame);
        assert_eq!(warmed.other, later, "frame {frame}");
        assert_eq!(warmed.done, frame >= last, "frame {frame}");
        if later {
            assert_eq!(warmed.phase, frame / WARM_FRAMES, "frame {frame}");
        }
        others += u32::from(warmed.other);
    }
    assert_eq!(others, 2 * WARM_FRAMES);
}

/// Wherever the camera stands when the warm-up starts, it draws with every set of passes it can
/// carry in play: occlusion with its prepasses, the prepasses alone, and none, or without the
/// setting the two sets with no occlusion. The prepasses alone are what a dive near water or
/// through an entry sheath gives, and they used to compile in play.
#[test]
fn the_warm_up_visits_every_set_of_passes() {
    for allowed in [true, false] {
        let possible: HashSet<(bool, bool)> =
            SETS.into_iter().filter(|set| allowed || !set.0).collect();
        for here in possible.iter().copied() {
            let mut world = World::new();
            world.init_resource::<Warmed>();
            let mut seen = HashSet::from([here]);
            while !world.resource::<Warmed>().done {
                world.run_system_once(count).expect("the count runs");
                let passes = world.resource::<Warmed>().passes(allowed, here);
                assert!(passes.1 || !passes.0, "occlusion needs its prepasses");
                assert!(allowed || !passes.0, "the setting is off");
                seen.insert(passes);
            }
            assert_eq!(seen, possible, "{allowed} from {here:?}");
            assert_eq!(world.resource::<Warmed>().passes(allowed, here), here);
        }
    }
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
