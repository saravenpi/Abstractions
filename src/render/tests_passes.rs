//! The game camera carries its passes for its whole life: the prepasses, GPU occlusion culling
//! and shadow filtering always, ambient occlusion and contact shadows as the settings were at its
//! birth. Nothing a change of the settings applies adds or removes one.
//!
//! Rewritten on purpose: the passes used to follow the height over the ground, the water and the
//! entry sheath, and every switch re-specialised every material and, on Metal, flashed stale
//! batches on screen.

use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::core_pipeline::prepass::{DepthPrepass, MotionVectorPrepass, NormalPrepass};
use bevy::light::ShadowFilteringMethod;
use bevy::pbr::{ContactShadows, ScreenSpaceAmbientOcclusion};
use bevy::prelude::*;
use bevy::render::occlusion_culling::OcclusionCulling;

use super::camera::give_passes;
use super::configure_camera;
use crate::settings::{Graphics, Lighting, ShadowDetail};

/// Pass and shadow components attached to a camera entity.
#[derive(Debug, PartialEq, Eq)]
struct Passes {
    /// Whether screen-space ambient occlusion is enabled.
    ao: bool,
    /// Whether the depth prepass is enabled.
    depth: bool,
    /// Whether the normal prepass is enabled.
    normal: bool,
    /// Whether GPU occlusion culling is enabled.
    occlusion: bool,
    /// Whether screen-space contact shadows are enabled.
    contact: bool,
    /// Whether temporal anti-aliasing is enabled.
    taa: bool,
    /// Whether the motion vector prepass that temporal anti-aliasing needs is enabled.
    motion: bool,
    /// Whether the sharpening that offsets the blur of temporal anti-aliasing is enabled.
    sharp: bool,
    /// Shadow map filtering method, if present.
    filter: Option<ShadowFilteringMethod>,
}

/// Returns which passes `camera` carries.
fn passes(world: &World, camera: Entity) -> Passes {
    let at = world.entity(camera);
    Passes {
        ao: at.contains::<ScreenSpaceAmbientOcclusion>(),
        depth: at.contains::<DepthPrepass>(),
        normal: at.contains::<NormalPrepass>(),
        occlusion: at.contains::<OcclusionCulling>(),
        contact: at.contains::<ContactShadows>(),
        taa: at.contains::<TemporalAntiAliasing>(),
        motion: at.contains::<MotionVectorPrepass>(),
        sharp: at.contains::<ContrastAdaptiveSharpening>(),
        filter: at.get::<ShadowFilteringMethod>().copied(),
    }
}

/// Returns a camera born in `world` with `occlusion`, `shadows` and `shadow_detail`.
fn born(world: &mut World, occlusion: bool, shadows: bool, shadow_detail: ShadowDetail) -> Entity {
    let camera = world.spawn_empty().id();
    let graphics = Graphics {
        ambient_occlusion: occlusion,
        shadows,
        lighting: Lighting {
            shadow_detail,
            ..default()
        },
        ..default()
    };
    give_passes(&mut world.commands(), camera, &graphics);
    world.flush();
    camera
}

/// Asserts that a camera born with `(ao, shadows, detail)` receives the expected passes.
fn check_born(
    world: &mut World,
    (ao, shadows, detail): (bool, bool, ShadowDetail),
    (contact, filter): (bool, ShadowFilteringMethod),
) {
    let camera = born(world, ao, shadows, detail);
    let want = Passes {
        ao,
        depth: true,
        normal: true,
        occlusion: true,
        contact,
        taa: contact,
        motion: contact,
        sharp: contact,
        filter: Some(filter),
    };
    assert_eq!(passes(world, camera), want);
}

/// A camera born with any setting carries both prepasses, occlusion culling and the detail's
/// shadow filter, ambient occlusion only when on, and contact shadows only when shadows and High
/// detail are on. Temporal anti-aliasing, its motion vectors and the sharpening that offsets its
/// blur come with the contact shadows.
#[test]
fn a_camera_is_born_with_its_passes() {
    let mut world = World::new();
    check_born(
        &mut world,
        (true, true, ShadowDetail::High),
        (true, ShadowFilteringMethod::Gaussian),
    );
    check_born(
        &mut world,
        (false, true, ShadowDetail::Low),
        (false, ShadowFilteringMethod::Hardware2x2),
    );
    check_born(
        &mut world,
        (true, false, ShadowDetail::High),
        (false, ShadowFilteringMethod::Gaussian),
    );
}

/// Every change of the graphics settings leaves the passes of a live camera as they were at its
/// birth.
#[test]
fn a_change_of_settings_leaves_the_passes_alone() {
    for (ao, shadows, detail) in [
        (true, true, ShadowDetail::High),
        (false, false, ShadowDetail::Low),
    ] {
        let mut world = World::new();
        let camera = born(&mut world, ao, shadows, detail);
        let first = passes(&world, camera);
        for (occlusion, bloom, flip_shadows, flip_detail) in [
            (true, true, true, ShadowDetail::High),
            (false, false, false, ShadowDetail::Low),
            (!ao, true, !shadows, ShadowDetail::Low),
            (ao, false, shadows, ShadowDetail::High),
        ] {
            let graphics = Graphics {
                ambient_occlusion: occlusion,
                bloom,
                shadows: flip_shadows,
                lighting: Lighting {
                    shadow_detail: flip_detail,
                    ..default()
                },
                ..default()
            };
            configure_camera(&mut world.commands(), camera, &graphics);
            world.flush();
            assert_eq!(passes(&world, camera), first, "{occlusion} {bloom}");
        }
    }
}
