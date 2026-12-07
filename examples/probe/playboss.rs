//! A fight with the largest animal of the planet: the robot strafes before it, then stands behind it,
//! then stands in front and dodges early in each wind-up. A shot every 0.25 s, `b000` on, and a log
//! line with its combo, its rage and the hold of its move, so the turn toward a strafing robot, a
//! delayed swing and the punish of a robot behind show.
//!
//! The robot is not protected. The stage ends early when its head or torso falls under 30 percent.

use abstractions::condition::{Condition, Part};
use abstractions::fauna::BossMind;

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "boss";

/// Frames between two shots: 0.25 s at a step of a thirtieth of a second.
const EVERY: u32 = 8;

/// Frames each part of the fight lasts: about two combos.
const PART: u32 = 160;

/// Metres past the nose of the animal the robot stands.
const GAP: f64 = 4.0;

/// Returns the length of species index `species`, in metres.
fn length_of(world: &World, species: u16) -> f64 {
    let life = world.resource::<Terrain>().globe().life();
    let found = life.and_then(|life| life.species.get(usize::from(species)));
    found.map_or(4.0, |s| f64::from(s.body.length))
}

/// Stands the robot `ahead` metres along the way the animal `a` faces and `side` metres to its
/// right, on the ground, looking at its middle.
fn place_by(world: &mut World, a: &Animal, (ahead, side): (f64, f64)) {
    let up = a.at.normalize();
    let right = a.facing.cross(up).normalize_or(a.facing);
    let feet = ground(world, a.at + a.facing * ahead + right * side, 0.0);
    let aim = a.at + up * 0.3 * length_of(world, a.species);
    stand(world, feet, aim, pitch_to(feet, aim));
}

/// The first steps: the herd of the largest animal reached, and the animal drawn.
fn find_boss(world: &mut World, play: &mut Play, frame: u32) -> Option<Act> {
    let held = play.held(frame);
    match play.step {
        0 if held == 2 => {
            noon(world);
            let Some(herd) = pick_herd(world, 0, |s| u32::from(s.boss)) else {
                return Some(gave_up(
                    world,
                    STAGE,
                    "no largest animal within 3 km of the robot",
                ));
            };
            (play.species, play.name) = (herd.species, species_name(world, herd.species));
            say(STAGE, &format!("using {}", go_to_herd(world, &herd, 60.0)));
            play.next(frame);
        }
        1 if held >= 40 && !living(world, play.species).is_empty() => {
            play.beast = living(world, play.species).first().map(|found| found.0);
            play.next(frame);
        }
        1 if held > 300 => {
            return Some(gave_up(world, STAGE, "the largest animal was never drawn"));
        }
        _ => {}
    }
    None
}

/// Moves the robot for part `part` of the fight, `held` frames in: strafing 4 m each way in front,
/// standing behind, or standing in front and dodging early in each wind-up of the animal `a`.
fn move_robot(world: &mut World, a: &Animal, (part, held): (u32, u32)) {
    let half = 0.5 * length_of(world, a.species);
    let dodge = world.resource::<Persistent<Settings>>().controls.keys.dodge;
    match part {
        0 if held.is_multiple_of(EVERY) => {
            let side = 4.0 * (f64::from(held) / 30.0).sin();
            place_by(world, a, (half + GAP, side));
        }
        1 if held.is_multiple_of(4 * EVERY) => place_by(world, a, (-half - 3.0, 0.0)),
        2 if held == 1 => place_by(world, a, (half + GAP, 0.0)),
        2 => {
            let early = a
                .attack
                .is_some_and(|k| k.t > 0.25 * k.wind && k.t < 0.45 * k.wind);
            key(world, dodge, early);
        }
        _ => {}
    }
}

/// Logs what the animal `entity` is doing: its special and its timer, the steps of its combo still to
/// come, where the robot is around it, its rage, and the
/// move it makes with its hold and whether it is a feint.
fn tell(world: &World, entity: Entity, a: &Animal, name: &str) -> String {
    let mind = world.get::<BossMind>(entity);
    let combo = mind.map(|m| {
        (
            m.active,
            m.timer,
            m.plan.chain,
            m.plan.zone,
            m.plan.rage.mood,
        )
    });
    let attack = a.attack.map(|k| (k.mv, k.t, k.wind, k.hold, k.feint));
    format!(
        "{name}: (special, timer, chain, zone, rage) {combo:?}; (move, t, wind, hold, feint) {attack:?}; \
         health {:.0} %",
        a.health * 100.0
    )
}

/// One frame of the fight. Returns why it is over, once it is.
fn fight(world: &mut World, play: &mut Play, frame: u32) -> Option<String> {
    let Some((entity, a)) = play.beast.and_then(|e| Some((e, animal(world, e)?))) else {
        return Some("the animal is gone".to_string());
    };
    let condition = *world.resource::<Condition>();
    if a.dead || condition.of(Part::Head) < 0.3 || condition.of(Part::Torso) < 0.3 {
        return Some(format!("dead {}, robot {}", a.dead, frame_words(world)));
    }
    let held = play.held(frame);
    let part = held / PART;
    if part > 2 {
        return Some("the three parts are done".to_string());
    }
    move_robot(world, &a, (part, held % PART));
    if held.is_multiple_of(EVERY) {
        let words = ["strafe", "behind", "dodge"][part as usize];
        say(
            STAGE,
            &format!(
                "b{:03} {words}: {}",
                held / EVERY,
                tell(world, entity, &a, &play.name)
            ),
        );
        shot(world, &format!("b{:03}-boss-{words}", held / EVERY));
    }
    None
}

/// A fight with the largest animal of the planet: strafing, standing behind and dodging early, a
/// shot every 0.25 s, `b000` to `b059`.
pub fn play_boss(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        notes.play.start(frame);
    }
    if frame > 2400 {
        return gave_up(world, STAGE, "the fight did not end in 2400 frames");
    }
    let play = &mut notes.play;
    if play.step < 2 {
        return find_boss(world, play, frame).unwrap_or(Act::Wait);
    }
    let Some(why) = fight(world, play, frame) else {
        return Act::Wait;
    };
    say(
        STAGE,
        &format!("the fight with {} is over: {why}", play.name),
    );
    let dodge = world.resource::<Persistent<Settings>>().controls.keys.dodge;
    key(world, dodge, false);
    tidy(world);
    Act::Next
}
