//! Where a group lives: its home on the ground, on the water or, in a cave, by the camera, and
//! the slope of the ground there.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::cells::Want;
use super::habit::Habit;
use crate::effects::ground::Ground;
use crate::space::up;
use crate::world::{Surface, Terrain};

/// Returns the height above sea level a group of `habit` rests at over ground `floor` of `surface`,
/// with the sea at `sea`, or nothing where it cannot live: skaters on the shallows and rivers only,
/// walkers on dry land only, flyers over anything above the sea.
fn perch(habit: Habit, (surface, floor): (Surface, f32), sea: f32) -> Option<f32> {
    let wet = matches!(
        surface,
        Surface::Water | Surface::Shallows | Surface::Reef | Surface::Pond | Surface::River
    );
    match habit {
        Habit::Skate if surface == Surface::Shallows => Some(sea),
        Habit::Skate if surface == Surface::River => Some(floor + 0.03),
        Habit::Skate => None,
        Habit::Crawl if wet => None,
        _ => (floor >= sea).then_some(floor),
    }
}

/// Returns the home of the group of `want` in the frame of the planet and the slope of the ground
/// there, or nothing where its habit cannot live. In a cave only glows live, by the camera.
pub fn settle(
    ground: &Ground,
    terrain: &Terrain,
    want: &Want,
    under: bool,
) -> Option<(DVec3, Vec2)> {
    let anchor = ground.anchor;
    let at = anchor.to_render(want.dir * terrain.globe().radius());
    let chart = ground.chart(at);
    let floor = ground.height(at);
    let level = match under {
        true => (want.habit == Habit::Glow).then_some(ground.eye.altitude - 1.0)?,
        false => perch(
            want.habit,
            (terrain.surface(chart.x, chart.z), floor),
            ground.sea_level(),
        )?,
    };
    let home = ground.raised(at, level);
    let tilt = Quat::from_rotation_arc(Vec3::Y, up(anchor, home));
    let rise = |way: Vec3| ground.height(home + tilt * way) - floor;
    let slope = match want.habit {
        Habit::Skate => Vec2::ZERO,
        _ => Vec2::new(rise(Vec3::X), rise(Vec3::Z)),
    };
    Some((anchor.to_frame(home), slope))
}
