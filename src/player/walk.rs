//! Walking, jumping and swimming, and the hand-over to the flight gear in the air.

use bevy::prelude::*;

use super::controller::Motion;
use super::crouch;
use super::dash;
use super::dive::{SwimInput, swim_velocity, swim_wish};
use super::flight::{Air, aground, carried, input, touching};
use super::ground::{Ground, RISING_SPEED, slope_velocity, walkable};
use super::intent::{Intent, approach, land_vertical};
use super::jet::jet_velocity;
use super::lead::View;
use super::slide;
use super::stand::{creased, slide_step, steep, stood};
use super::swim;
use crate::condition::Condition;
use crate::gear::{Gear, GearInput, jetting};
use crate::space::footing;

/// Walking speed in meters per second.
pub(super) const WALK_SPEED: f32 = 5.0;

/// Sprinting speed in meters per second.
const SPRINT_SPEED: f32 = 8.5;

/// Horizontal acceleration rate on the ground.
const GROUND_ACCEL: f32 = 14.0;

/// Horizontal acceleration rate in the air.
const AIR_ACCEL: f32 = 3.5;

/// Horizontal speed below which an idle body stops dead.
const REST_SPEED: f32 = 0.05;

/// Per-frame values shared by the movement steps.
pub(super) struct Step {
    /// Simulated seconds.
    pub(super) dt: f32,
    /// Seconds since startup, for the floating bob.
    pub(super) time: f32,
    /// Where the player looks, with the turn of this frame already in.
    pub(super) view: View,
    /// Altitude of the body center above sea level, which the air thins with.
    pub(super) height: f32,
    /// Height of the body center above the liquid surface, infinite on a dry world.
    pub(super) afloat: f32,
    /// Gravity at the body in meters per second squared.
    pub(super) gravity: f32,
    /// How thick the air of the planet is against the home planet, 0 without air.
    pub(super) air: f32,
    /// Share of the walking speed the load of the pack and the legs leave, 0 to 1.
    pub(super) pace: f32,
    /// The condition of the body, which its legs, wings and boots work by.
    pub(super) body: Condition,
}

/// Returns the horizontal velocity for this step, its goal speed scaled by `slope`, the factor
/// the ground under the body gives its pace, see [`footing::pace`].
fn horizontal(motion: &Motion, intent: &Intent, step: &Step, slope: f32) -> Vec3 {
    let base = if intent.sprint && !intent.crouch && motion.crouch <= 0.0 {
        SPRINT_SPEED
    } else {
        WALK_SPEED * crouch::pace(motion.crouch)
    };
    let rate = if motion.grounded {
        GROUND_ACCEL
    } else {
        AIR_ACCEL
    };
    let current = Vec3::new(motion.velocity.x, 0.0, motion.velocity.z);
    let next = approach(
        current,
        intent.wish * base * step.pace * slope * swim::wade_factor(step.afloat),
        rate,
        step.dt,
    );
    if intent.wish == Vec3::ZERO && next.length() < REST_SPEED {
        Vec3::ZERO
    } else {
        next
    }
}

/// Returns the horizontal velocity a body leaves the ground with, its walk being `flat`: a body
/// that stood on the ground, `footed`, kept its speed along it laid flat, see `controller::kept`, so it
/// leaves with the level part of that walk lifted onto the ground of unit `normal` it stood on,
/// and not with its speed along a slope; one already off it leaves with `flat` itself.
fn leaving(flat: Vec3, normal: Vec3, footed: bool) -> Vec3 {
    match footed {
        true => slope_velocity(flat, normal).with_y(0.0),
        false => flat,
    }
}

/// Returns the walking velocity for this step, glued to walkable `ground`, or sliding down the
/// `floor` under it when that is too steep to stand on. On walkable ground the dash of a dodge
/// drives it while one is under way, else a crouch slide, else the walk. A body that jumps or
/// walks off the ground leaves it at the velocity it walked at, see [`leaving`].
fn walk_step(
    motion: &mut Motion,
    intent: &Intent,
    (floor, ground): (Option<Ground>, Option<Ground>),
    step: &Step,
) -> Vec3 {
    let footed = motion.grounded;
    motion.grounded = ground.is_some();
    let slid = steep(floor, motion.velocity.y > RISING_SPEED).filter(|_| !motion.grounded);
    motion.feet.sliding = slid.is_some();
    if let Some(touched) = ground.or(slid) {
        motion.feet.normal = touched.normal;
    }
    if let Some(slid) = slid {
        (motion.feet.dash, motion.feet.slide) = (None, false);
        return slide_step(motion, slid, step);
    }
    let slope = ground.map_or(1.0, |g| footing::pace(intent.wish, g.normal));
    let flat = dash::flat(motion, ground, step.dt)
        .or_else(|| slide::flat(motion, intent, ground, (step.gravity, step.dt)))
        .unwrap_or_else(|| horizontal(motion, intent, step, slope));
    let vertical = land_vertical(motion, intent, (step.gravity, step.body.leap()), step.dt);
    match ground.filter(|_| motion.grounded) {
        Some(ground) => slope_velocity(flat, ground.normal),
        None => leaving(flat, motion.feet.normal, footed) + Vec3::Y * vertical,
    }
}

/// Returns the swimming or walking velocity for this frame, as the swim state says.
///
/// Boots that jet under a liquid replace the strokes, see [`jet_velocity`].
fn velocity_for(
    (motion, gear): (&mut Motion, &Gear),
    intent: &Intent,
    floor: Option<Ground>,
    step: &Step,
) -> Vec3 {
    if !motion.swimming {
        let ground = stood(motion, floor, step);
        return walk_step(motion, intent, (floor, ground), step);
    }
    (motion.grounded, motion.feet.sliding, motion.feet.slide) = (false, false, false);
    motion.feet.dash = None;
    if jetting(&gear.input) {
        return jet_velocity(motion.velocity, gear, step);
    }
    let input = SwimInput {
        wish: swim_wish(
            intent.forward,
            intent.right,
            motion.steer.yaw,
            step.view.pitch,
        ),
        sprint: intent.sprint,
        up: intent.jump,
    };
    swim_velocity(motion.velocity, &input, step.afloat, step.time, step.dt)
}

/// Returns what the gear is told with the air of the planet and the condition of the body worked
/// in: wings that carry less lift and pull toward the weaker one while spread, boots that push less.
fn hurt_gear(told: GearInput, spread: bool, step: &Step) -> GearInput {
    let (lift, pull) = match spread {
        true => (step.body.lift(), step.body.pull()),
        false => (1.0, 0.0),
    };
    GearInput {
        air: step.air * lift,
        roll: (told.roll + pull).clamp(-1.0, 1.0),
        boots: step.body.boots(),
        ..told
    }
}

/// Steps the flight gear and returns the velocity to move the body by: the gear's while it
/// carries the body, else the walking or swimming one.
pub(super) fn velocity(
    (motion, gear): (&mut Motion, &mut Gear),
    intent: &Intent,
    floor: Option<Ground>,
    air: &Air,
    step: &Step,
) -> Vec3 {
    let floor = creased(motion, floor);
    let gap = walkable(floor, false, true).map(|ground| ground.gap);
    let ground = walkable(floor, motion.velocity.y > RISING_SPEED, motion.grounded);
    motion.swimming = swim::next_swimming(motion.swimming, step.afloat, gap);
    let low = motion.feet.dash.is_some_and(|dash| dash.low());
    let asked = intent.crouch || step.body.crawling() || motion.feet.stooped || low;
    let down = asked && crouch::allowed(motion, gear);
    motion.crouch = crouch::settle(motion.crouch, down, step.dt);
    let (mode, speed) = (gear.state.mode, gear.state.velocity.length());
    motion.aground = aground(motion.aground, mode, ground, speed);
    let on = (touching(mode, ground, motion.aground), motion.swimming);
    let told = hurt_gear(input(motion, intent, air, on), motion.wings, step);
    gear.drive(motion.velocity, told, step.dt);
    motion.spent = intent.jump && (motion.spent || gear.state.mode.airborne());
    let Some(velocity) = carried(gear, ground, step.dt) else {
        motion.wings &= !(on.0 || on.1);
        let hop = Intent {
            jump: intent.jump && (!motion.spent || motion.swimming),
            ..*intent
        };
        return velocity_for((motion, gear), &hop, floor, step);
    };
    motion.grounded = !gear.state.mode.airborne();
    (motion.feet.sliding, motion.feet.slide, motion.feet.dash) = (false, false, None);
    velocity
}
