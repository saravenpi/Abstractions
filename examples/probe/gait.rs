//! The robot on foot seen from its side: a walk, a sprint and a crouched walk across the view,
//! then a stop, a shot every other frame through one stride of each.

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "gait";

/// The first frame of each pace and the key held with the side key from then on: the walk, the
/// sprint, the crouched walk.
const PACES: [(u32, &str); 3] = [(10, "walk"), (55, "sprint"), (100, "crouch")];

/// Frames after the start of a pace before its shots: it has reached its speed.
const SETTLE: u32 = 30;

/// Shots of each pace, one every other frame: one stride or a little more at 30 frames a second.
const SHOTS: u32 = 7;

/// The frame the side key is let go, and the frames after it the stop is shot.
const STOP: (u32, [u32; 3]) = (145, [2, 5, 10]);

/// Holds or lets go the keys of the pace that starts at `frame`, if one does.
fn keys(world: &mut World, frame: u32) {
    let side = bound(world, |s| s.controls.keys.right);
    let sprint = bound(world, |s| s.controls.keys.sprint);
    let crouch = bound(world, |s| s.controls.keys.crouch);
    match frame {
        10 => key(world, side, true),
        55 => key(world, sprint, true),
        100 => {
            key(world, sprint, false);
            key(world, crouch, true);
        }
        f if f == STOP.0 => {
            key(world, crouch, false);
            key(world, side, false);
        }
        _ => {}
    }
}

/// Brings the third person camera in to the closest zoom and stops it drifting behind the robot
/// while `near`, so the legs fill the shots; puts both back as they were by default otherwise.
pub fn close(world: &mut World, near: bool) {
    let mut prefs = world.resource_mut::<ViewPrefs>();
    (prefs.zoom, prefs.auto_follow) = if near { (0.5, false) } else { (1.0, true) };
}

/// Returns the name of the shot at `frame`, if one is taken then.
fn name(frame: u32) -> Option<String> {
    let paced = PACES.iter().find_map(|(start, pace)| {
        let k = frame.checked_sub(start + SETTLE)?;
        (k.is_multiple_of(2) && k / 2 < SHOTS).then(|| format!("gait-{pace}-{}", k / 2))
    });
    let stop = frame.checked_sub(STOP.0).filter(|k| STOP.1.contains(k));
    paced.or_else(|| stop.map(|k| format!("gait-stop-{k}")))
}

/// The robot walks, sprints and walks crouched to its right across a view that does not turn,
/// so the camera sees its left side, then stops: shots `gait-<pace>-<n>` and `gait-stop-<frames>`.
/// Look for a planted foot that stays on the ground and does not slide, the swinging foot clear
/// of it, the knees bent under the weight, the arms swinging against the legs, the lean into the
/// sprint, the low hips of the crouch and the lean back into the stop.
pub fn gait(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    if frame == 1 {
        view(world, ViewMode::Third, ViewMode::First);
        close(world, true);
        let feet = ground(world, base.wake, 0.0);
        stand(world, feet, base.pad, -0.1);
    }
    keys(world, frame);
    if let Some(name) = name(frame) {
        say(STAGE, &name);
        shot(world, &name);
    }
    if frame > STOP.0 + 12 {
        close(world, false);
        return Act::Next;
    }
    Act::Wait
}
