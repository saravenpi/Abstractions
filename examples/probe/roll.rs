//! The dodge roll on the dodge key, shot frame by frame from beside the robot: forward, to the
//! side and from a stand with no key held, which dashes ahead, so its tuck, its turn, the distance
//! it covers and its rise can be judged.

use abstractions::avatar::{Anim, AvatarPose, Mode};

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "roll";

/// Frames each dodge is given: the robot is turned and still, it dodges, it stands again.
const TURN: u32 = 90;

/// Frame of a turn at which the dodge key goes down.
const PRESS: u32 = 45;

/// Frames shot from the press on, one shot a frame: the dash and the start of the rise.
const SHOTS: u32 = 40;

/// The dodges: the name, the key that turns the robot side on to the camera before the press, and
/// the key held through the press, which says where the dash goes.
const DODGES: [(&str, Pick, Option<Pick>); 3] = [
    ("forward", right, Some(right)),
    ("side", forward, Some(right)),
    ("still", right, None),
];

/// Picks a key from the settings.
type Pick = fn(&Settings) -> KeyCode;

/// The key that walks right.
fn right(s: &Settings) -> KeyCode {
    s.controls.keys.right
}

/// The key that walks forward.
fn forward(s: &Settings) -> KeyCode {
    s.controls.keys.forward
}

/// Holds and lets go the keys of `dodge` at `step` of its turn: the walk that turns the robot,
/// a still moment, then the held key and the dodge key together.
fn keys(world: &mut World, (turner, held): (Pick, Option<Pick>), step: u32) {
    let walk = bound(world, turner);
    let dodge = bound(world, |s| s.controls.keys.dodge);
    let held = held.map(|pick| bound(world, pick));
    match step {
        2 => key(world, walk, true),
        20 => key(world, walk, false),
        s if s == PRESS => {
            if let Some(held) = held {
                key(world, held, true);
            }
            key(world, dodge, true);
        }
        s if s == PRESS + 1 => key(world, dodge, false),
        s if s == PRESS + SHOTS => {
            if let Some(held) = held {
                key(world, held, false);
            }
        }
        _ => {}
    }
}

/// Logs what the body of the robot does at a shot of `name`: its mode, the weight of the roll in
/// its pose, the turn of its trunk, and how the controller moves it.
fn tell(world: &mut World, name: &str) {
    let motion = *world.query::<&Motion>().single(world).expect("one robot");
    let mut bodies = world.query::<(&AvatarPose, &Anim)>();
    for (pose, anim) in bodies.iter(world) {
        let roll = anim.weights.eased()[Mode::Roll as usize];
        let facts = format!(
            "{name} mode {:?} roll {roll:.2} turn {:.2} rolling {:.2} quick {} on {:?} v {:.1?} yaw {:.2}",
            pose.mode,
            anim.clock.turn,
            anim.clock.rolling,
            anim.clock.quick,
            (motion.grounded, motion.feet.sliding),
            motion.velocity,
            motion.yaw,
        );
        say(STAGE, &facts);
    }
}

/// Three dodges at the wake point of the base in third person, the camera fixed while the robot
/// turns side on: shots `roll-<way>-<frame>`, one a frame from the press of the dodge key. Look
/// for a dip before the roll, the arms and legs folded in, the body turning low about its own
/// middle with no part through the ground, one turn over the 4.5 m of the dash with the feet not
/// skating, the "still" dodge going ahead and not back, and the robot coming up into its stance
/// with no pop at the start or the end.
pub fn roll(world: &mut World, _: &mut Notes, frame: u32) -> Act {
    let Some(base) = world.get_resource::<Base>().copied() else {
        return Act::Fail("no home base".into());
    };
    let (index, step) = (frame / TURN, frame % TURN);
    let Some(&(way, turner, held)) = DODGES.get(index as usize) else {
        return Act::Next;
    };
    if step == 1 {
        tidy(world);
        view(world, ViewMode::Third, ViewMode::First);
        let feet = ground(world, base.wake, 0.0);
        stand(world, feet, base.pad, -0.1);
    }
    keys(world, (turner, held), step);
    if let Some(k) = step.checked_sub(PRESS).filter(|k| *k < SHOTS) {
        let name = format!("roll-{way}-{k:02}");
        tell(world, &name);
        shot(world, &name);
    }
    Act::Wait
}
