//! The home base at night: the clock moved to deep night, the base seen from 30 m, from the pad
//! and from the porch, so its lights can be judged where the player meets them.

use super::*;

/// Simulated seconds per frame while the eye adapts to the night.
const ADAPT: f64 = 1.0;

/// Frames each view is given: the eye adapts, then a shot.
const VIEW: u32 = 100;

/// Frame of a view at which the eye has adapted and the pace goes back to play.
const SETTLED: u32 = 90;

/// Names of the shots, one per view.
const NAMES: [&str; 3] = ["n01-base", "n02-pad", "n03-door"];

/// Frames past the last view the stage waits for its last shot to reach the disk.
const SAVE_WAIT: u32 = 300;

/// Returns where the robot stands and where it looks for view `index` of `base`: from 30 m off
/// the corner, from the far side of the pad and from 6 m before the door, or nothing past the last.
fn spot(base: &Base, index: u32) -> Option<(DVec3, DVec3)> {
    match index {
        0 => Some((
            base.centre + (base.east * 0.6 - base.north) * 30.0,
            base.centre,
        )),
        1 => Some((
            base.pad + (base.pad - base.centre).normalize() * 14.0,
            base.centre,
        )),
        2 => Some((
            base.door + (base.door - base.centre).normalize() * 6.0,
            base.door,
        )),
        _ => None,
    }
}

/// The base at deep night from three places, the star 0.5 under the horizon: shots
/// `n01-base`, `n02-pad` and `n03-door`. Run it with `SMOKE_SEED=57`, a home that turns. Look
/// for the path posts, the pad corners and the beacon reading as lights from afar without
/// burning out, the lit ground under the posts and the door, the windows warm, and nothing so
/// bright that the robot is lost against it. The clock is set back to day once the last shot is
/// on disk. It places the robot itself: run it alone with `PROBE_STAGES=basenight`.
pub fn base_night(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let (index, step) = (frame / VIEW, frame % VIEW);
    let Some((from, at)) = spot(&base, index) else {
        if !saved(NAMES[2]) && step + VIEW * (index - 3) < SAVE_WAIT {
            return Act::Wait;
        }
        pace(world, WALK);
        clock_at(world, 0.5, true);
        return Act::Next;
    };
    if step == 1 {
        let feet = ground(world, from, 0.0);
        stand(world, feet, at, -0.05);
        if index == 0 {
            view(world, ViewMode::Third, ViewMode::First);
            clock_at(world, -0.5, false);
        }
        pace(world, ADAPT);
    }
    if step == SETTLED {
        pace(world, WALK);
    }
    if step == SETTLED + 4 {
        shot(world, NAMES[index as usize]);
    }
    Act::Wait
}
