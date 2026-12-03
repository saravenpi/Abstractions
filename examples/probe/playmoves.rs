//! The new moves of the animals: the herd whose body makes the most of the slam, the rear, the spin,
//! the leap, the toss, the rush and the dive is found, the robot stands in front of the nearest of
//! them, and each move its body makes is forced on it in turn: shots `m01` onward, two per move, at
//! the peak of the wind-up and at contact.

use abstractions::fauna::{Attacking, Broken, Move};
use abstractions::life::Species;

use super::*;

/// The name of the stage in the log.
const STAGE: &str = "moves";

/// The moves the stage forces, in the order it shoots them.
const NEW: [Move; 7] = [
    Move::Slam,
    Move::Rear,
    Move::Spin,
    Move::Leap,
    Move::Toss,
    Move::Rush,
    Move::Dive,
];

/// Returns the moves of [`NEW`] the body of `s` makes.
fn makes(s: &Species) -> Vec<Move> {
    NEW.into_iter()
        .filter(|mv| mv.can(s, Broken::default()))
        .collect()
}

/// Returns how well a species suits the stage: how many of the new moves its body makes.
fn mover(s: &Species) -> u32 {
    makes(s).len() as u32
}

/// Returns the species index `species` of the home planet.
fn species_of(world: &World, species: u16) -> Option<Species> {
    let globe = world.resource::<Terrain>().globe().clone();
    globe
        .life()
        .and_then(|life| life.species.get(usize::from(species)).cloned())
}

/// Finds the herd and stands the robot by it; then picks its nearest animal.
fn find(world: &mut World, play: &mut Play, frame: u32) -> Option<Act> {
    let held = play.held(frame);
    match play.step {
        0 if held == 2 => {
            noon(world);
            let Some(herd) = pick_herd(world, 0, mover) else {
                return Some(gave_up(
                    world,
                    STAGE,
                    "no herd within 3 km makes a new move",
                ));
            };
            play.species = herd.species;
            play.name = species_name(world, herd.species);
            say(STAGE, &format!("using {}", go_to_herd(world, &herd, 30.0)));
            play.next(frame);
        }
        1 if held >= 40 => {
            play.beast = living(world, play.species).first().map(|found| found.0);
            if play.beast.is_none() && held > 300 {
                return Some(gave_up(world, STAGE, "no animal of the herd was drawn"));
            }
            if play.beast.is_some() {
                play.next(frame);
            }
        }
        _ => {}
    }
    None
}

/// Starts move `mv` on `entity`, with the robot 1.5 m past its nose.
fn force(world: &mut World, entity: Entity, (mv, s): (Move, &Species)) {
    face_animal(world, entity, 1.5);
    let gravity = world.resource::<Terrain>().globe().gravity() as f32;
    let attack = Attacking::of(mv, (s.body.length, s.boss), (gravity, 1.0));
    world.entity_mut(entity).insert(attack);
    say(STAGE, &format!("{mv:?}: {attack:?}"));
}

/// Forces each move the animal makes in turn and shoots the peak of its wind-up and its contact.
fn forced(world: &mut World, play: &mut Play, frame: u32) -> Option<Act> {
    let (Some(entity), Some(s)) = (play.beast, species_of(world, play.species)) else {
        return Some(gave_up(world, STAGE, "the animal is gone"));
    };
    let moves = makes(&s);
    let Some(&mv) = moves.get(play.count as usize) else {
        return Some(Act::Next);
    };
    let held = play.held(frame);
    if held == 2 {
        force(world, entity, (mv, &s));
        play.marks = [0; 4];
    }
    let attack = world.get::<Attacking>(entity).copied();
    let (first, name) = (2 * play.count, format!("{mv:?}").to_lowercase());
    match attack {
        Some(a) if play.marks[0] == 0 && a.t >= a.thrown() => {
            shot(world, &format!("m{:02}-{name}-windup", first + 1));
            play.marks[0] = 1;
        }
        Some(a) if play.marks[1] == 0 && a.striking() && a.t >= a.thrown() + 0.5 * a.active => {
            shot(world, &format!("m{:02}-{name}-contact", first + 2));
            play.marks[1] = 1;
        }
        None if held > 10 => {
            play.count += 1;
            play.goto(play.step, frame);
        }
        _ if held > 900 => {
            say(STAGE, &format!("{mv:?} did not end in 900 frames"));
            play.count += 1;
            play.goto(play.step, frame);
        }
        _ => {}
    }
    None
}

/// Runs the stage: the herd, then every move its body makes, forced in turn.
pub fn play_moves(world: &mut World, notes: &mut Notes, frame: u32) -> Act {
    if frame == 1 {
        notes.play.start(frame);
    }
    if frame > 9000 {
        return gave_up(world, STAGE, "the moves did not end in 9000 frames");
    }
    let play = &mut notes.play;
    let ended = match play.step {
        0 | 1 => find(world, play, frame),
        _ => forced(world, play, frame),
    };
    ended.unwrap_or(Act::Wait)
}
