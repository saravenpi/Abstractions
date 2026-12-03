//! Craftable mineral firearms, the kinds of round they load, ballistics, ADS zoom, and firing
//! state.

pub mod ads;
pub mod ballistics;
mod blast;
mod boom;
pub mod fire;
mod forge;
mod forge_parts;
pub mod impact;
pub mod kinds;
pub mod legacy;
pub mod load;
pub mod mesh;
pub mod next;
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

/// Registers firearm state, shot events, ADS zoom, firing, and bullet ballistics.
pub fn plugin(app: &mut App) {
    app.init_resource::<GunState>()
        .add_message::<ShotFired>()
        .add_message::<RobotStruck>()
        .add_message::<crate::audio::Gunshot>()
        .add_message::<crate::effects::Fling>()
        .add_message::<crate::avatar::strike::Hit>()
        .add_message::<crate::avatar::blow::Blow>()
        .add_message::<crate::effects::Quake>()
        .add_systems(
            Update,
            (
                firing(),
                ads::decay.run_if(playing),
                ads::ads_fov.after(ViewSet::Rig).run_if(playing),
                shoot::spawn_tracers
                    .after(fire::fire)
                    .run_if(on_message::<ShotFired>)
                    .run_if(resource_exists::<Assets<Mesh>>)
                    .run_if(resource_exists::<Assets<StandardMaterial>>),
            ),
        )
        .add_systems(
            PostUpdate,
            ballistics::step_tracers
                .after(TransformSystems::Propagate)
                .run_if(playing)
                .run_if(any_with_component::<BulletTracer>)
                .run_if(resource_exists::<avian3d::collider_tree::ColliderTrees>),
        );
}
