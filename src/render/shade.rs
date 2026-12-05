//! Shading that depends on how far and how high the camera is: the ambient occlusion pass is
//! taken off the camera when it is too high above the ground to darken anything near.
//!
//! The ground shader does the rest, in `relit` of `daylight.wesl`: it fades the shadows out over
//! the last fifth of the last shadow cascade and the occlusion out with the distance, so no
//! line shows where the shadow maps end and no halo shows at the seams of far chunks.

mod tune;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_flap;
#[cfg(test)]
mod tests_high;
#[cfg(test)]
mod tests_warm;

use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::prelude::*;

use self::tune::{OCCLUSION_CEILING, OCCLUSION_MARGIN};
use super::GameCamera;
use super::fog::Clearance;
use super::heat::Heat;
use super::murk::Waterline;
use super::warm::Warmed;
use crate::settings::{Persistent, Settings};

/// Metres above the water surface within which the depth prepass stays ready for [`super::murk`].
const WATER_DEPTH_MARGIN: f32 = 2.0;

/// Active prepass markers on the game camera.
type Passes = (Has<ScreenSpaceAmbientOcclusion>, Has<DepthPrepass>);

/// Returns whether the camera carries the ambient occlusion pass at `clearance` metres above the
/// ground, when the setting allows it and the camera `has` it now. A camera that has it keeps it
/// [`OCCLUSION_MARGIN`] metres higher than one that does not takes it on.
fn occluding(allowed: bool, clearance: f32, has: bool) -> bool {
    let ceiling = match has {
        true => OCCLUSION_CEILING + OCCLUSION_MARGIN,
        false => OCCLUSION_CEILING,
    };
    allowed && clearance < ceiling
}

/// Returns the other passes a camera can carry when it would carry `passes` now, ambient occlusion
/// then the prepasses: none where it has the occlusion, both where it has none, and with the
/// setting off, which leaves only the prepasses of a camera near water, those or none.
///
/// The warm-up draws the world with them once, see [`Warmed::other`]: each set of passes selects
/// its own variant of every pipeline, and the one a camera first needs a hundred metres up would
/// otherwise compile there, in the middle of a climb.
fn other(allowed: bool, (occluded, depth): (bool, bool)) -> (bool, bool) {
    match allowed {
        true => (!occluded, !occluded),
        false => (false, !depth),
    }
}

/// Keeps ambient occlusion and paired depth/normal prepasses synchronized on `camera`.
fn sync(commands: &mut Commands, camera: Entity, have: (bool, bool), want: (bool, bool)) {
    let mut entity = commands.entity(camera);
    if !want.0 && have.0 {
        entity.remove::<ScreenSpaceAmbientOcclusion>();
    }
    if want.1 != have.1 {
        if want.1 {
            entity.insert((DepthPrepass, NormalPrepass));
        } else {
            entity.remove::<(DepthPrepass, NormalPrepass)>();
        }
    }
    if want.0 && !have.0 {
        entity.insert(ScreenSpaceAmbientOcclusion::default());
    }
}

/// Returns true while the sheath of an entry glows: its shader stops each view ray at the depth of the
/// prepass, and without one it draws the glow behind the hull over the hull.
fn sheathed(heat: Option<&Heat>) -> bool {
    heat.is_some_and(|heat| heat.glow.heat > 0.0 || heat.glow.shine > 0.0)
}

/// Gives the camera ambient occlusion near the ground and paired depth/normal prepasses only when
/// needed near liquid surfaces, for occlusion or for the sheath of an entry, avoiding un-dithered
/// depth prepass artifacts. For half of the warm-up behind the boot screen it carries the [`other`]
/// passes.
fn occlusion(
    mut commands: Commands,
    (aloft, warmed, heat): (Res<Clearance>, Option<Res<Warmed>>, Option<Res<Heat>>),
    settings: Res<Persistent<Settings>>,
    waterline: Option<Res<Waterline>>,
    cameras: Query<(Entity, Passes), With<GameCamera>>,
) {
    let warming = warmed.is_some_and(|warmed| warmed.other);
    let allowed = settings.graphics.ambient_occlusion;
    let water = waterline
        .as_deref()
        .is_some_and(|w| w.sea && w.height < WATER_DEPTH_MARGIN)
        || sheathed(heat.as_deref());
    for (camera, (has_ao, has_depth)) in &cameras {
        let want_ao = occluding(allowed, aloft.0, has_ao && !warming);
        let here = (want_ao, want_ao || water);
        let want = match warming {
            true => other(allowed, here),
            false => here,
        };
        if want != (has_ao, has_depth) {
            info!(
                "camera passes: occlusion {}, prepass {} at {:.0} m clearance",
                want.0, want.1, aloft.0
            );
            crate::debug::bump(&mut commands, |counters| counters.passes += 1);
        }
        sync(&mut commands, camera, (has_ao, has_depth), want);
    }
}

/// Registers the prepass control, which runs when camera clearance, waterline, or settings change,
/// and on every frame of the warm-up, which counts in [`Warmed`].
pub(super) fn plugin(app: &mut App) {
    let water = resource_exists::<Waterline>.and_then(resource_changed::<Waterline>);
    let warm = resource_exists::<Warmed>.and_then(resource_changed::<Warmed>);
    let glow = resource_exists::<Heat>.and_then(resource_changed::<Heat>);
    let changed = resource_changed::<Clearance>
        .or_else(resource_changed::<Persistent<Settings>>)
        .or_else(glow)
        .or_else(water)
        .or_else(warm);
    app.add_systems(Update, occlusion.run_if(changed));
}
