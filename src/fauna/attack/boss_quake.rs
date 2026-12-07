//! The quake of the largest animal of a planet, a body over [`QUAKE_KG`]. It rears higher than for a
//! stomp and drops both forefeet: they strike what is under them as they come down, a ring of dust
//! runs out from where they land, and [`QUAKE_RINGS`] seconds later a second ring runs out from the
//! same place, already a share of its reach out, so it passes over the robot sooner than the first.
//! The second ring is a wall of dust [`QUAKE_WALL`] times as high as the robot jumps: no jump clears
//! it. A robot gets inside the ring where it starts, close under the body, or out of its reach.

use super::boss::{BossCtx, Scene};
use super::boss_acts::{land, tread, treads};
use super::boss_mind::BossMind;
use super::fight::moves::Move;
use super::fight::moves::beat::fall;
use super::fight::moves::tune::{QUAKE, QUAKE_RINGS};
use super::fight::tune::BIG_WIND;
use super::kinds::Kind;
use super::kit::apex;
use super::kit::tune::QUAKE_WALL;
use super::ring::heard;
use super::tune::{FALL, WAVE_HIGH, WAVE_SPEED};
use crate::fauna::beast::Beast;
use crate::life::Species;

/// Returns the wind-up, the strike and the rest in seconds of a quake by a body `length` metres long
/// under `gravity`, from the wind-up `base` and the rest `open` of its size: it winds up at least as
/// long as its forequarters take to rise as high as a rear lifts them, and strikes as they fall back
/// and until the second ring.
pub fn spans((length, gravity): (f32, f32), (base, open): (f32, f32)) -> (f32, f32, f32) {
    let drop = fall(Move::Rear.rise(length, gravity), gravity);
    let wind = (QUAKE.0 * base).max(drop).min(BIG_WIND);
    (
        wind,
        drop.clamp(FALL.0, FALL.1) + QUAKE_RINGS.0,
        QUAKE.1 * open,
    )
}

/// Runs one frame of a [`super::boss_mind::BossSpecial::Quake`]: while the forefeet come down they
/// strike the robot they touch, once; when they land the ground answers with its first ring, and the
/// second follows.
pub(super) fn step_quake(
    ctx: &mut BossCtx,
    (beast, mind): (&Beast, &mut BossMind),
    species: &Species,
    scene: &Scene,
) {
    let (t, beat) = (mind.timer, mind.beat);
    let down = beat.wind + beat.strike - QUAKE_RINGS.0;
    let falling = t >= beat.wind && t < down;
    let under = || {
        treads(
            &beast.motion,
            &species.body,
            beast.wits.broken,
            scene.robot_local,
        )
    };
    if falling && !mind.landed && under() {
        mind.landed = true;
        let blow = tread(ctx, beast, species, scene);
        ctx.sounds.write(heard(Kind::Trample, species, &blow));
        ctx.blows.write(blow);
    }
    let (made, low) = ((beast, species), (0.0, WAVE_SPEED, WAVE_HIGH));
    if t >= down && !mind.sent {
        mind.sent = true;
        land(ctx, made, (scene.gravity, mind.landed), low);
    }
    let second = beat.wind + beat.strike;
    if t >= second && t - scene.dt < second {
        let wall = QUAKE_WALL * apex(scene.gravity);
        let ring = (QUAKE_RINGS.1, WAVE_SPEED, wall);
        land(ctx, made, (scene.gravity, mind.landed), ring);
    }
}
