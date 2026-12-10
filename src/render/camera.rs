//! The game camera look: render target, graphics options and projection.

use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::fxaa::Fxaa;
use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::camera::{Hdr, RenderTarget, ShadowLodOrigin};
use bevy::core_pipeline::prepass::{DepthPrepass, NormalPrepass};
use bevy::ecs::system::SystemParam;
use bevy::light::ShadowFilteringMethod;
use bevy::pbr::{ContactShadows, ScreenSpaceAmbientOcclusion};
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::prelude::*;
use bevy::render::occlusion_culling::OcclusionCulling;
use bevy::render::view::{Msaa, Tonemapping};

use super::GameCamera;
use super::fog::{FogKey, fog_for};
use super::lowres::LowRes;
use super::murk::Murk;
use super::palette::Palette;
use super::pixelate::Pixelate;
use crate::settings::{AntiAliasing, Graphics, Persistent, Settings, ShadowDetail};

/// Strength of the bloom glow.
const BLOOM_INTENSITY: f32 = 0.14;

/// Low-frequency boost applied to wide bloom scattering.
const BLOOM_LOW_BOOST: f32 = 0.55;

/// Curvature of the low-frequency bloom blend curve.
const BLOOM_LOW_CURVATURE: f32 = 0.75;

/// High-pass frequency tightening how widely bloom scatters.
const BLOOM_HIGH_PASS: f32 = 1.0;

/// Brightness in scene light, after the exposure, below which nothing glows.
const BLOOM_THRESHOLD: f32 = 1.8;

/// Share of [`BLOOM_THRESHOLD`] over which the glow fades in around it, so no edge shows.
const BLOOM_SOFTNESS: f32 = 0.45;

/// Ray-march samples taken per pixel for screen-space contact shadows on High. Unit: steps.
const CONTACT_STEPS: u32 = 12;

/// Ray-march samples taken per pixel for screen-space contact shadows on Ultra. Unit: steps.
const CONTACT_STEPS_ULTRA: u32 = 16;

/// Assumed depth thickness of screen-space surfaces when marching contact shadows. Unit: metres.
const CONTACT_THICKNESS: f32 = 0.12;

/// World-space length of each screen-space contact shadow ray. Unit: metres.
const CONTACT_LENGTH: f32 = 0.35;

/// Strength of the sharpening that wins back the detail temporal anti-aliasing blurs, from 0 to 1.
/// A share of 1.
const SHARPEN_STRENGTH: f32 = 0.8;

/// Sets the vertical field of view in degrees on a perspective projection.
pub fn set_fov(projection: &mut Projection, fov: u32) {
    if let Projection::Perspective(perspective) = projection {
        perspective.fov = (fov as f32).to_radians();
    }
}

/// Applies the configured anti-aliasing method to `entity`.
fn configure_aa(entity: &mut EntityCommands, graphics: &Graphics) {
    match graphics.anti_aliasing {
        AntiAliasing::Off => {
            entity.remove::<Fxaa>().remove::<Smaa>();
        }
        AntiAliasing::Fxaa => {
            entity.remove::<Smaa>().insert(Fxaa::default());
        }
        AntiAliasing::Smaa => {
            let preset = match graphics.lighting.shadow_detail {
                ShadowDetail::Ultra => SmaaPreset::Ultra,
                _ => SmaaPreset::High,
            };
            entity.remove::<Fxaa>().insert(Smaa { preset });
        }
    }
}

/// Adds or removes the camera effects that the graphics settings ask for. The camera stays HDR
/// with bloom on or off: taking `Hdr` away changes the pipeline of every material, which
/// macOS then compiles in play, one hitch per new mesh. The prepasses and ambient occlusion are
/// left alone: [`give_passes`] sets them once, when the camera is born.
pub fn configure_camera(commands: &mut Commands, camera: Entity, graphics: &Graphics) {
    let mut entity = commands.entity(camera);
    entity.insert((
        Pixelate::default(),
        Tonemapping::TonyMcMapface,
        Msaa::Off,
        Hdr,
    ));
    match graphics.bloom {
        true => entity.insert(Bloom {
            intensity: BLOOM_INTENSITY,
            low_frequency_boost: BLOOM_LOW_BOOST,
            low_frequency_boost_curvature: BLOOM_LOW_CURVATURE,
            high_pass_frequency: BLOOM_HIGH_PASS,
            prefilter: BloomPrefilter {
                threshold: BLOOM_THRESHOLD,
                threshold_softness: BLOOM_SOFTNESS,
            },
            composite_mode: BloomCompositeMode::EnergyConserving,
            ..Bloom::NATURAL
        }),
        false => entity.remove::<Bloom>(),
    };
    configure_aa(&mut entity, graphics);
}

/// Whether the contact shadows run: shadows on and a detail above Low.
fn contact_shadows_on(graphics: &Graphics) -> bool {
    graphics.shadows && graphics.lighting.shadow_detail != ShadowDetail::Low
}

/// Gives a new game camera its passes for its whole life: the depth and normal prepasses,
/// GPU occlusion culling and shadow filtering always, and ambient occlusion and contact shadows
/// when the settings ask for them now. Where the contact shadows run, the camera also gets
/// temporal anti-aliasing, which averages their per-frame noise and that of ambient occlusion,
/// and sharpening, which keeps the pixels crisp where that averaging blurs them.
/// A change of the settings applies to the next camera, at the next world load. Adding or
/// removing a pass on a live camera re-specialises every material, and on Metal a view that loses
/// a binned phase drew stale batches: lines and shapes flashed and meshes flickered. The murk
/// under water and the entry sheath read the depth prepass.
pub(super) fn give_passes(commands: &mut Commands, camera: Entity, graphics: &Graphics) {
    let filter = match graphics.lighting.shadow_detail {
        ShadowDetail::Low => ShadowFilteringMethod::Hardware2x2,
        ShadowDetail::High | ShadowDetail::Ultra => ShadowFilteringMethod::Gaussian,
    };
    let mut entity = commands.entity(camera);
    entity.insert((DepthPrepass, NormalPrepass, OcclusionCulling, filter));
    if graphics.ambient_occlusion {
        entity.insert(ScreenSpaceAmbientOcclusion::default());
    }
    let steps = match graphics.lighting.shadow_detail {
        ShadowDetail::Ultra => CONTACT_STEPS_ULTRA,
        _ => CONTACT_STEPS,
    };
    if contact_shadows_on(graphics) {
        entity.insert((
            ContactShadows {
                linear_steps: steps,
                thickness: CONTACT_THICKNESS,
                length: CONTACT_LENGTH,
            },
            TemporalAntiAliasing::default(),
            ContrastAdaptiveSharpening {
                sharpening_strength: SHARPEN_STRENGTH,
                ..default()
            },
        ));
    }
}

/// What a new game camera is configured from.
#[derive(SystemParam)]
struct Look<'w> {
    settings: Res<'w, Persistent<Settings>>,
    palette: Res<'w, Palette>,
    target: Option<Res<'w, LowRes>>,
}

/// Gives the first-person camera its post-process, passes, fog, field of view and effects. Without the
/// low-resolution game view, as in a run without a window, the camera keeps its own target.
///
/// The camera is the [`ShadowLodOrigin`]: Bevy picks the level of detail a mesh casts its shadow
/// with from that origin, and without one it takes the camera that draws to the window, the one
/// that shows the low-resolution picture, far from the world. The robot, the companion and the
/// ship then cast with no level at all: the camera kept their near mesh on the CPU and the GPU
/// culled it for being far from that other camera, so they had no shadow.
fn setup_camera(
    add: On<Add<GameCamera>>,
    mut commands: Commands,
    look: Look,
    mut projections: Query<&mut Projection>,
) {
    let graphics = &look.settings.graphics;
    configure_camera(&mut commands, add.entity, graphics);
    give_passes(&mut commands, add.entity, graphics);
    if let Some(target) = look.target {
        commands
            .entity(add.entity)
            .insert(RenderTarget::from(target.0.clone()));
    }
    if let Ok(mut projection) = projections.get_mut(add.entity) {
        set_fov(&mut projection, graphics.fov);
    }
    let key = FogKey::home(look.palette.horizon);
    commands
        .entity(add.entity)
        .insert((fog_for(key), Murk::default(), ShadowLodOrigin));
}

/// Registers the camera setup.
pub(super) fn plugin(app: &mut App) {
    app.add_observer(setup_camera);
}
