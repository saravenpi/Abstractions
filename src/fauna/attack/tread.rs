//! The ground under heavy feet: the footfall of an animal that loads a foot with a tonne or more
//! raises dust in the colour of the ground there, and the stomp of the largest animal shakes the
//! ground where its ring of dust starts, on the floor of its chamber when it lives in a cave. Each is
//! sent as a [`Quake`], with the ground it happened on, for the marks of a fight to draw and for a
//! camera to shake by.

use bevy::prelude::*;

use super::boss_dust::ground_colour;
use super::boss_fx::{BossProjectile, CAVE_DUST, chamber, plane, tick_projectiles, walls};
use super::tune::{FOOT_REACH, PUFF_KG};
use super::wave::Wave;
use crate::audio::Footfall as Thud;
use crate::effects::{Quake, Shock};
use crate::fauna::beast::Beast;
use crate::fauna::cave::floor_or;
use crate::fauna::motion::Footfall;
use crate::player::Player;
use crate::render::CameraShake;
use crate::screens::playing;
use crate::space::{Anchor, up};
use crate::world::Terrain;

/// Marks a ring of dust whose stomp was already sent.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Felt;

/// Returns the reach in metres of the dust of a footfall that loads a foot with `kg`: [`FOOT_REACH`]
/// at [`PUFF_KG`], growing as the cube root of the load.
pub fn reach(kg: f32) -> f32 {
    FOOT_REACH * (kg.max(0.0) / PUFF_KG).cbrt()
}

/// Sends the thud of every footfall to be heard, and the dust of those of [`PUFF_KG`] or more.
pub fn footfalls(
    mut steps: MessageReader<Footfall>,
    (anchor, terrain): (Res<Anchor>, Res<Terrain>),
    (mut quakes, mut thuds): (MessageWriter<Quake>, MessageWriter<Thud>),
) {
    for step in steps.read() {
        thuds.write(Thud {
            at: step.at,
            weight_kg: step.weight_kg,
        });
        if step.weight_kg < PUFF_KG {
            continue;
        }
        let way = up(&anchor, step.at);
        quakes.write(Quake {
            at: step.at,
            up: way,
            size: reach(step.weight_kg),
            colour: ground_colour(&terrain, anchor.to_frame(step.at)),
            shock: Shock::Step,
            ground: Some((step.at, way)),
        });
    }
}

/// Sends the shock of every stomp, once, from where its ring of dust starts on its ground, as far as
/// the ring runs. In a cave the ground is the floor of the chamber of the animal, tilted as it is, and
/// its dust is rock.
pub fn stomps(
    mut commands: Commands,
    waves: Query<(Entity, &Wave), Without<Felt>>,
    (anchor, terrain): (Res<Anchor>, Res<Terrain>),
    mut quakes: MessageWriter<Quake>,
    beasts: Query<&Beast>,
) {
    for (entity, wave) in &waves {
        commands.entity(entity).insert(Felt);
        let cave = chamber(beasts.iter(), &wave.spot);
        let foot = floor_or(cave.as_ref(), wave.centre, |at| {
            wave.spot.ground(&terrain, at)
        });
        let pos = wave
            .spot
            .planet(Vec3::new(wave.centre.x, foot, wave.centre.y));
        let lean = cave.as_ref().map_or(Vec3::Y, |cave| plane(cave).1);
        let (at, up) = (
            anchor.to_render(pos),
            anchor.rotation_to_render(wave.spot.rot) * lean,
        );
        quakes.write(Quake {
            at,
            up,
            size: wave.reach,
            colour: cave.map_or_else(|| ground_colour(&terrain, pos), |_| CAVE_DUST),
            shock: Shock::Stomp,
            ground: Some((at, up)),
        });
    }
}

/// Seconds the camera shakes after a shock of the ground.
const SHAKEN: f32 = 0.6;

/// Shakes the camera by every shock of the ground, as hard as the shock is near the robot.
pub fn shaken(
    mut quakes: MessageReader<Quake>,
    robot: Query<&Transform, With<Player>>,
    mut shakes: MessageWriter<CameraShake>,
) {
    let Ok(robot) = robot.single() else {
        return;
    };
    for quake in quakes.read() {
        let amount = quake.shake(quake.at.distance(robot.translation));
        if amount > 0.0 {
            shakes.write(CameraShake {
                amount,
                seconds: SHAKEN,
            });
        }
    }
}

/// Registers the dust of the footfalls, the shocks of the stomps and the look ahead of the globs of
/// spit for the solids in their way.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<Thud>()
        .add_message::<CameraShake>()
        .add_systems(
            Update,
            (
                footfalls
                    .run_if(on_message::<Footfall>)
                    .run_if(resource_exists::<Anchor>)
                    .run_if(resource_exists::<Terrain>),
                stomps
                    .run_if(any_match_filter::<(With<Wave>, Without<Felt>)>)
                    .run_if(resource_exists::<Anchor>)
                    .run_if(resource_exists::<Terrain>),
                walls
                    .before(tick_projectiles)
                    .run_if(any_with_component::<BossProjectile>)
                    .run_if(resource_exists::<avian3d::collider_tree::ColliderTrees>),
                shaken.run_if(on_message::<Quake>),
            )
                .run_if(playing),
        );
}
