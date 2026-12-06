//! Craftable mineral firearms, the kinds of round they load, ballistics, ADS zoom, and firing
//! state.

pub mod ads;
pub mod ballistics;
mod blast;
mod boom;
mod casing;
pub mod charge;
pub mod fire;
mod fireball;
mod flash;
mod forge;
pub mod impact;
pub mod kinds;
pub mod legacy;
pub mod load;
pub mod mesh;
pub mod next;
pub mod range;
pub mod reload;
mod robots;
pub mod shoot;
pub mod sight;
pub mod spec;
pub mod state;
pub mod trigger;
pub mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_legacy;
#[cfg(test)]
mod tests_range;
#[cfg(test)]
mod tests_reload;
#[cfg(test)]
mod tests_sight;
#[cfg(test)]
mod tests_trigger;

use bevy::prelude::*;
use bevy::transform::TransformSystems;

pub use kinds::{Ammo, GunKind, KINDS};
pub use load::{LOADS, Load, fits};
pub use spec::{Gun, GunStats};
pub use state::{BulletTracer, GunState, MuzzleFlash, RobotStruck, ShotFired};

use crate::screens::{in_control, playing};
use crate::view::ViewSet;

/// Returns the firing system: while the player has control, once the colliders the crosshair ray
/// meets are built, after the view of this frame is placed.
fn firing() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    fire::fire
        .run_if(in_control)
        .run_if(resource_exists::<avian3d::collider_tree::ColliderTrees>)
        .after(ViewSet::Rig)
}

/// Returns the system that builds the pool of casings once the meshes and the materials exist.
fn muzzle_looks() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    casing::spawn
        .run_if(resource_exists::<Assets<Mesh>>)
        .run_if(resource_exists::<Assets<StandardMaterial>>)
}

/// Returns the systems that follow a shot: the flash fades by the frame, the casings are thrown and
/// fly while any lies, the shots of the other players included.
fn after_shot() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    (
        flash::fade.run_if(any_with_component::<MuzzleFlash>),
        casing::eject
            .run_if(on_message::<ShotFired>)
            .run_if(resource_exists::<casing::Casings>),
        casing::roll.run_if(casing::lying).run_if(landed),
    )
        .chain()
        .after(fire::fire)
}

/// Returns the flight of the rounds: once the transforms of this frame are placed, while a round
/// flies and the colliders it meets are built.
fn tracing() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    ballistics::step_tracers
        .after(TransformSystems::Propagate)
        .run_if(playing)
        .run_if(any_with_component::<BulletTracer>)
        .run_if(resource_exists::<avian3d::collider_tree::ColliderTrees>)
}

/// Run condition: the anchor and the ground a casing falls on exist.
fn landed(
    anchor: Option<Res<crate::space::Anchor>>,
    terrain: Option<Res<crate::world::Terrain>>,
) -> bool {
    anchor.is_some() && terrain.is_some()
}

/// Registers firearm state, shot events, ADS zoom, firing, the flash, the casings, bullet
/// ballistics and the blasting charges.
pub fn plugin(app: &mut App) {
    charge::plugin(app);
    app.init_resource::<GunState>()
        .add_message::<ShotFired>()
        .add_message::<RobotStruck>()
        .add_message::<crate::audio::Gunshot>()
        .add_message::<crate::effects::Fling>()
        .add_message::<crate::effects::Puff>()
        .add_message::<crate::avatar::strike::Hit>()
        .add_message::<crate::avatar::blow::Blow>()
        .add_message::<crate::effects::Quake>()
        .add_message::<crate::render::CameraShake>()
        .add_systems(OnEnter(crate::screens::Screen::Gameplay), muzzle_looks())
        .add_systems(
            Update,
            (
                firing(),
                after_shot(),
                ads::decay.run_if(playing),
                ads::ads_fov.after(ViewSet::Rig).run_if(playing),
                shoot::spawn_tracers
                    .after(fire::fire)
                    .run_if(on_message::<ShotFired>)
                    .run_if(resource_exists::<Assets<Mesh>>)
                    .run_if(resource_exists::<Assets<StandardMaterial>>),
            ),
        )
        .add_systems(PostUpdate, tracing());
}
