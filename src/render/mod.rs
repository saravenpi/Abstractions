//! Native-resolution game view, color banding, day cycle, sky, lighting, fog and camera effects.
//!
//! The sky is a real place: the sun stands where the star is, the air thins with height, and the
//! clouds, the stars and the other bodies of the system are drawn around the camera.

mod aerial;
mod air;
mod atmosphere;
mod belt;
mod bodies;
mod camera;
mod celestial;
mod clock;
mod clouds;
mod cloudshade;
mod compiling;
mod daylight;
mod dome;
mod eclipse;
mod entry;
mod exposure;
mod fog;
mod fresh;
mod galaxy_light;
mod glare;
mod glow;
mod heat;
#[cfg(feature = "dev")]
mod hollow;
mod layers;
mod lighting;
mod lowres;
mod moonlight;
mod moons;
mod murk;
mod nearby;
mod observer;
mod outline;
mod palette;
mod pixelate;
mod prepass;
pub mod ranges;
mod scatter;
mod scene_target;
mod season;
mod seasons;
#[cfg(test)]
mod shade;
mod shelter;
mod sky;
mod skylight;
mod starfield;
mod sun;
mod tune;
mod vantage;
mod warm;
mod warp;
mod weather;

#[cfg(test)]
mod schedule_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_air;
#[cfg(test)]
mod tests_bloom;
#[cfg(test)]
mod tests_climb;
#[cfg(test)]
mod tests_dither;
#[cfg(test)]
mod tests_eclipse;
#[cfg(test)]
mod tests_flight;
#[cfg(test)]
mod tests_fog;
#[cfg(test)]
mod tests_fresnel;
#[cfg(test)]
mod tests_glare;
#[cfg(test)]
mod tests_glare_band;
#[cfg(test)]
mod tests_lens;
#[cfg(test)]
mod tests_lod;
#[cfg(test)]
mod tests_lowres;
#[cfg(test)]
mod tests_moonday;
#[cfg(test)]
mod tests_moons;
#[cfg(test)]
mod tests_murk;
#[cfg(test)]
mod tests_palette;
#[cfg(test)]
mod tests_passes;
#[cfg(test)]
mod tests_pixelate;
#[cfg(test)]
mod tests_prepass;
#[cfg(test)]
mod tests_rings;
#[cfg(test)]
mod tests_scene_target;
#[cfg(test)]
mod tests_season;
#[cfg(test)]
mod tests_seasons;
#[cfg(test)]
mod tests_shelter;
#[cfg(test)]
mod tests_sky;
#[cfg(test)]
mod tests_skylight;
#[cfg(test)]
mod tests_sunset;
#[cfg(test)]
mod tests_weather;
#[cfg(test)]
mod tests_wesl;

pub use aerial::{Haze, sight};
pub use air::Air;
pub use camera::{configure_camera, set_fov};
pub use celestial::{daylight, smoothstep, sun_direction};
pub use clock::{DayClock, START_PHASE, catch_up};
pub use clouds::{CloudCover, CloudCrossing, CloudMaterial, CloudShell};
pub use cloudshade::CloudShade;
pub use compiling::Compiling;
pub use daylight::{PlaceLight, PlaceLit, PlaceUniform, place_light, shader_libraries};
pub use dome::SkyDome;
pub use entry::FlightFx;
pub use exposure::{DARKEST_EV, Filter, Metered, scene_lux};
pub use fog::Clearance;
pub use heat::{
    Craft, Gas, Glow, Heat, HeatSet, MIN_SPEED, SheathMaterial, SheathUniform, cool_speed, entry,
    glowing, incandescence, kelvin_of, temperature,
};
pub use layers::{REFLECTED, mirror_only, reflected, seen_only};
pub use lighting::{Moon, Sun, reach};
pub use lowres::{Fit, LowRes, window_changed};
pub use murk::{Murk, Swell, Waterline, murk};
pub use observer::Observer;
pub use outline::{Outlined, Silhouette};
pub use palette::Palette;
pub use pixelate::Pixelate;
pub use prepass::own_shading;
pub use scene_target::SceneTarget;
pub use seasons::{SeasonLight, SeasonLit, SeasonUniform};
pub use shelter::Shelter;
pub use starfield::Starfield;
pub use sun::SunDir;
pub use tune::FRESH_FRAMES;
pub use vantage::{LocalSystem, Vantage};
pub use warm::{HALFWAY, WARM_FRAMES, Warm, Warmed, warm_material, warm_skinned};
pub use warp::{Drive, Lens, Phase, Sequence};
pub use weather::{LocalWeather, WeatherLook};

use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetBytesPerFrame;

/// Marker for the player's first-person 3D camera.
///
/// The render module adds post-processing, fog, field of view and effects to any entity with it.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct GameCamera;

/// A shake asked of the game camera of this machine: blows, quakes and anything else that shakes
/// the view ask through this one message, and the "Screen shake" setting scales all of it. The
/// player camera reads it; it lives here so that every area under the player can write it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct CameraShake {
    /// Trauma to add, 0 to 1: the shake grows with its square.
    pub amount: f32,
    /// Seconds until it has died down.
    pub seconds: f32,
}

/// Returns a unit sphere, turned inside out when it is only ever seen from within.
fn shell(inside: bool) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().uv(48, 24);
    if inside && let Err(error) = mesh.invert_winding() {
        warn!("could not turn a sky shell inside out: {error}");
    }
    mesh
}

/// Writes a pose into both transforms of an entity without a parent.
///
/// The sky follows the camera after transform propagation, so the global transform is set by hand.
fn pin(pose: Transform, transform: &mut Transform, global: &mut GlobalTransform) {
    *transform = pose;
    *global = pose.into();
}

/// Registers the sky and the camera effects, which need neither a game view nor a GPU: the day
/// clock, the sun, the lights, the clouds, the stars, the bodies and the flight effects.
pub(super) fn sky(app: &mut App) {
    app.add_plugins((
        clock::plugin,
        sun::plugin,
        palette::plugin,
        lighting::plugin,
        sky::plugin,
        dome::plugin,
        camera::plugin,
        fog::plugin,
        warp::plugin,
        murk::gauge,
    ))
    .add_plugins((
        atmosphere::plugin,
        clouds::plugin,
        starfield::plugin,
        bodies::plugin,
        belt::plugin,
        moonlight::plugin,
        entry::plugin,
        warm::plugin,
        seasons::plugin,
    ));
    warm_material::<clouds::CloudMaterial>(app);
    warm_material::<sky::SkyMaterial>(app);
    warm_material::<atmosphere::HaloMaterial>(app);
    warm_material::<entry::FxMaterial>(app);
    warm_material::<starfield::StarMaterial>(app);
    warm_material::<bodies::BodyMaterial>(app);
    warm_material::<bodies::RingMaterial>(app);
}

/// Registers the render plugins.
pub(super) fn plugin(app: &mut App) {
    app.insert_resource(RenderAssetBytesPerFrame::new(tune::UPLOAD_BYTES))
        .add_plugins((
            fresh::plugin,
            compiling::plugin,
            pixelate::plugin,
            outline::plugin,
            murk::pass,
            lowres::plugin,
            scene_target::plugin,
            ranges::plugin,
            sky,
        ));
    #[cfg(feature = "dev")]
    app.add_plugins(hollow::plugin);
}
