//! The shadow settings applied to the lights: the size of the shadow maps, the number of
//! cascades, how far the shadows reach, and the biases that keep the shadows on their casters,
//! measured in texels of the maps.

use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLight, DirectionalLightShadowMap,
};
use bevy::prelude::*;

use super::tune::{
    DEPTH_TEXELS, FIRST_BOUND, NORMAL_TEXELS, NORMAL_TEXELS_LOW, OVERLAP, VIEW_SPREAD,
};
use super::{Moon, Sun};
use crate::settings::{Persistent, Settings, ShadowDetail, ShadowReach};

/// Returns the cascade setup for a shadow `reach` and `detail`: [`ShadowReach::cascades_for`]
/// cascades out to its distance, the first ending at [`FIRST_BOUND`] when there are several and
/// the others spaced by a constant ratio. The ground shader fades the last fifth of the last
/// cascade out, so the end of the reach shows no line.
pub fn cascades(reach: ShadowReach, detail: ShadowDetail) -> CascadeShadowConfig {
    let far = reach.metres();
    CascadeShadowConfigBuilder {
        num_cascades: reach.cascades_for(detail),
        minimum_distance: 0.1,
        first_cascade_far_bound: FIRST_BOUND,
        maximum_distance: far,
        overlap_proportion: OVERLAP,
    }
    .build()
}

/// Returns the size in metres of a texel of the first cascade, which ends [`FIRST_BOUND`] metres
/// out, on a shadow map of `detail`.
pub fn first_texel(detail: ShadowDetail) -> f32 {
    2.0 * FIRST_BOUND * VIEW_SPREAD / detail.map_size() as f32
}

/// Returns the depth bias in metres and the normal bias in texels of the shadow maps of `detail`:
/// [`DEPTH_TEXELS`] texels of the first cascade, so a coarser map keeps the same margin against
/// acne, and [`NORMAL_TEXELS`] on High and Ultra (`Gaussian`) or [`NORMAL_TEXELS_LOW`] on Low
/// (`Hardware2x2`), which Bevy scales by the texel of each cascade.
pub fn biases(detail: ShadowDetail) -> (f32, f32) {
    let normal = match detail {
        ShadowDetail::Low => NORMAL_TEXELS_LOW,
        ShadowDetail::High | ShadowDetail::Ultra => NORMAL_TEXELS,
    };
    (DEPTH_TEXELS * first_texel(detail), normal)
}

/// Gives `light` the biases of the shadow maps of `detail`, written only where they differ.
pub fn bias(light: &mut DirectionalLight, detail: ShadowDetail) {
    let (depth, normal) = biases(detail);
    if (light.shadow_depth_bias, light.shadow_normal_bias) != (depth, normal) {
        light.shadow_depth_bias = depth;
        light.shadow_normal_bias = normal;
    }
}

/// The shadow cascades and the lights of the sun and the moon.
type Cascaded<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut CascadeShadowConfig,
        &'static mut DirectionalLight,
    ),
    Or<(With<Sun>, With<Moon>)>,
>;

/// Gives the sun and the moon the cascades and the biases of the setting and the shadow maps its
/// size, whenever the settings change. A change of the size makes Bevy build the maps again, so it
/// is written only when it differs.
fn apply(
    settings: Res<Persistent<Settings>>,
    mut map: ResMut<DirectionalLightShadowMap>,
    mut lights: Cascaded<'_, '_>,
) {
    let own = &settings.graphics.lighting;
    let size = own.shadow_detail.map_size();
    if map.size != size {
        map.size = size;
    }
    let wanted = cascades(own.shadow_reach, own.shadow_detail);
    for (mut config, mut light) in &mut lights {
        if config.bounds != wanted.bounds {
            *config = wanted.clone();
        }
        bias(&mut light, own.shadow_detail);
    }
}

/// Registers the application of the shadow settings, which runs when they change.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        apply.run_if(resource_changed::<Persistent<Settings>>),
    );
}
