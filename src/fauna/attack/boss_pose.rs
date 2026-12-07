//! The gestures of the attacks of the largest animal that are more than the gesture of their kind:
//! the scrape and the lowered head of a charge and the tail it swings round as it skids, the second
//! forefoot a stomp slams down, the rise and the sit of a crush, the buck of a kick. Each attack has
//! its own start-up pose, so a player tells them apart from the first frames, as the animators of
//! Monster Hunter read theirs (https://news.capcomusa.com/2023/04/07/animating-the-monsters-of-sunbreak),
//! and no two attacks that ask for different answers share a read
//! (https://gamedeveloper.com/design/opinion-boss-design---tips-from-a-combat-designer).

use std::f32::consts::{PI, TAU};

use super::boss_special::Beat;
use super::brace::shaped;
use super::kinds::Kind;
use super::kit::tune::{BUCK, ECHO_LIFT, SIT, TAIL_SWING};
use super::tune::{HEAD_DOWN, LASH, SCRAPE};
use crate::fauna::motion::brace::Brace;

/// Returns how high one forefoot is lifted and how far ahead it is, as shares of the leg, `t` seconds
/// into a wind-up of `wind` seconds: it reaches ahead, comes down and drags back [`SCRAPE`] times.
fn scrape(t: f32, wind: f32) -> (f32, f32) {
    let turn = ((t / wind.max(1e-3)).clamp(0.0, 1.0) * SCRAPE.2).fract();
    let lift = (PI * turn).sin();
    (SCRAPE.0 * lift * lift, 0.5 * SCRAPE.1 * (TAU * turn).sin())
}

/// Returns how far the tail of a body that ran its charge is swung, from -1 to 1, `t` seconds into
/// `beat`: from one side to the other through [`TAIL_SWING`] seconds after the run, as it skids round.
pub fn swung(beat: &Beat, t: f32) -> Option<f32> {
    let since = t - beat.wind - beat.strike;
    (0.0..TAIL_SWING.0)
        .contains(&since)
        .then(|| (PI * (since / TAIL_SWING.0 - 0.5)).sin())
}

/// Returns the brace of a charge `t` seconds into `beat`, wound up and thrown as `spans`, by a body
/// `length` metres long: the head goes down and one forefoot scrapes in the wind-up, the head stays
/// down for the whole run, and the tail swings round as it skids to a stop.
pub fn charging(beat: &Beat, t: f32, spans: (f32, f32), length: f32) -> Brace {
    let ducked = shaped(Kind::Charge, spans, length);
    let (lift, claw) = if t < beat.wind {
        scrape(t, beat.wind)
    } else {
        (0.0, 0.0)
    };
    let neck = if beat.striking(t) {
        -HEAD_DOWN
    } else {
        ducked.neck
    };
    Brace {
        lift,
        claw,
        only: i8::from(lift > 0.0 || claw != 0.0),
        neck,
        lash: swung(beat, t).map_or(ducked.lash, |s| LASH * s),
        ..ducked
    }
}

/// Returns the brace of a stomp `t` seconds into `beat` by a body `length` metres long: it rears and
/// slams both forefeet as its first ring goes out, then lifts its right forefoot alone and slams it
/// again [`Beat::echo`] seconds later for the second ring.
pub fn stomping(beat: &Beat, t: f32, length: f32) -> Brace {
    let first = (beat.wind, beat.strike - beat.echo, beat.rest);
    let drawn = shaped(Kind::Trample, super::brace::spans(t, first), length);
    let since = t - beat.wind - first.1;
    if beat.echo <= 0.0 || !(0.0..beat.echo).contains(&since) {
        return drawn;
    }
    Brace {
        lift: ECHO_LIFT * (PI * since / beat.echo).sin(),
        only: 1,
        ..drawn
    }
}

/// Returns the brace of a crush `load` wound up and `thrown` out by a body `length` metres long: it
/// rises tall on its legs, then sits down hard on its belly, squashed, and stays low as it recovers.
pub fn crushing((load, thrown): (f32, f32), length: f32) -> Brace {
    let drawn = shaped(Kind::Trample, (0.0, thrown), length);
    Brace {
        rise: SIT.0 * load,
        drop: SIT.1 * thrown,
        squash: SIT.2 * thrown,
        pitch: 0.0,
        ..drawn
    }
}

/// Returns the brace of a kick `load` wound up and `thrown` out: the weight shifts forward off the
/// hind legs, they cock up, then buck out behind and to the sides as the head end drops.
pub fn kicking((load, thrown): (f32, f32)) -> Brace {
    Brace {
        hind: BUCK.0 * load + BUCK.1 * thrown,
        pitch: -BUCK.2 * thrown,
        drop: BUCK.3 * load,
        ..Brace::default()
    }
}
