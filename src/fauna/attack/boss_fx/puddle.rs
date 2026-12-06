//! The puddle a glob of spit leaves where it lands on the ground: as wide as the wet mark is first laid
//! (see `super::tune::MARK`), it burns a robot whose soles stand in it every [`PUDDLE_TICK`] seconds
//! for [`PUDDLE_LIFE`] seconds, while the mark is drawn. A spit then denies the ground it lands on:
//! the robot steps round its puddles, or out of them.

use bevy::math::Vec3Swizzles;
use bevy::prelude::*;

use super::BossProjectile;
use super::meet::Met;
use crate::avatar::blow::Blow;
use crate::fauna::attack::kit::tune::{PUDDLE, PUDDLE_BURN, PUDDLE_DEEP, PUDDLE_LIFE, PUDDLE_TICK};
use crate::fauna::place::Spot;
use crate::fauna::shelter::Struck;
use crate::fauna::tune::MAX_STEP;
use crate::player::{BODY_LENGTH, BODY_RADIUS, Player};
use crate::screens::Screen;
use crate::space::Anchor;

/// Least unit up of a surface a glob leaves a puddle on: ground no steeper than about 45 degrees.
const FLAT: f32 = 0.7;

/// A puddle of spit lying on the ground.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Puddle {
    /// The flat frame it lies in, the frame of the animal that spat.
    pub spot: Spot,
    /// Its middle on the ground, in that frame.
    pub at: Vec3,
    /// Its radius in metres.
    pub radius: f32,
    /// Seconds since it was left.
    pub age: f32,
    /// Seconds until it may burn again.
    pub tick: f32,
}

/// Returns true when a robot whose middle is at `robot` in the frame of `puddle` stands in it: its
/// soles over the puddle, within [`PUDDLE_DEEP`] of it.
pub fn wets(puddle: &Puddle, robot: Vec3) -> bool {
    let soles = robot.y - 0.5 * BODY_LENGTH - BODY_RADIUS;
    let over = robot.xz().distance(puddle.at.xz()) <= puddle.radius;
    over && (soles - puddle.at.y).abs() <= PUDDLE_DEEP
}

/// Leaves the puddle of `glob` where it met `met`, when that is ground flat enough to hold it and not
/// the robot it `hit`.
pub fn pool(commands: &mut Commands, glob: &BossProjectile, (met, hit): (Met, bool)) {
    if hit || met.normal.y < FLAT {
        return;
    }
    let puddle = Puddle {
        spot: glob.spot,
        at: met.at,
        radius: PUDDLE * glob.radius,
        age: 0.0,
        tick: 0.0,
    };
    commands.spawn((
        Name::new("Puddle of spit"),
        puddle,
        DespawnOnEnter(Screen::Title),
    ));
}

/// Ages every puddle, burns the robot of this machine standing in one each [`PUDDLE_TICK`] seconds, and
/// takes away a puddle once dry.
pub fn soak(
    mut commands: Commands,
    (time, anchor): (Res<Time>, Res<Anchor>),
    robot: Query<&Transform, With<Player>>,
    mut puddles: Query<(Entity, &mut Puddle)>,
    mut blows: Struck,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    let robot = robot.single().ok().map(|t| t.translation);
    for (entity, mut puddle) in &mut puddles {
        puddle.age += dt;
        puddle.tick -= dt;
        if puddle.age >= PUDDLE_LIFE {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(robot) = robot.filter(|r| wets(&puddle, puddle.spot.local(anchor.to_frame(*r))))
        else {
            continue;
        };
        if puddle.tick <= 0.0 {
            puddle.tick = PUDDLE_TICK;
            blows.write(burn(
                robot,
                anchor.rotation_to_render(puddle.spot.rot) * Vec3::Y,
            ));
        }
    }
}

/// Returns the burn of a puddle on the robot at `robot`, whose up is `up`, in render space: a little
/// harm and no push.
fn burn(robot: Vec3, up: Vec3) -> Blow {
    Blow {
        at: robot,
        joules: PUDDLE_BURN,
        cut: false,
        dir: up,
        momentum: 0.0,
        by: None,
        kind: crate::combat::Blow::Spit,
        parryable: false,
    }
}
