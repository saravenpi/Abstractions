//! The sky dome entity: a huge sphere that follows the camera and feeds the sky shader.

use bevy::camera::visibility::{NoAutoAabb, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;

use super::SunDir;
use super::atmosphere::horizon_dip;
use super::bodies::angle;
use super::celestial::smoothstep;
use super::clouds::CloudCrossing;
use super::eclipse;
use super::exposure::Field;
use super::galaxy_light::GalaxyLight;
use super::glare;
use super::murk::Waterline;
use super::palette::Palette;
use super::sky::{SkyLook, SkyMaterial, SkyUniform};
use super::skylight;
use super::vantage::{LocalSystem, Vantage};
use super::warp::Lens;
use crate::screens::Screen;

/// Radius of the dome in metres. Its shader writes the far depth, so the dome lies behind the
/// stars and every body at any radius, and the radius only has to hold the camera.
pub const DOME_RADIUS: f32 = 4.0e6;

/// Brightness of the horizon rim against the horizon color at the ground.
const RIM_GAIN: f32 = 0.9;

/// Marks the sky dome.
#[derive(Component, Debug, Clone, Copy)]
pub struct SkyDome;

/// Spawns the dome when the world starts loading.
fn spawn_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    commands.spawn((
        SkyDome,
        Mesh3d(meshes.add(super::shell(false))),
        MeshMaterial3d(materials.add(SkyMaterial {
            sky: SkyUniform::default(),
            map: None,
        })),
        Transform::from_scale(Vec3::splat(DOME_RADIUS)),
        NotShadowCaster,
        NotShadowReceiver,
        NoFrustumCulling,
        NoAutoAabb,
        DespawnOnEnter(Screen::Title),
    ));
}

/// Everything the sky shader values are computed from.
#[derive(SystemParam)]
struct SkyInputs<'w> {
    palette: Res<'w, Palette>,
    local: Res<'w, LocalSystem>,
    vantage: Res<'w, Vantage>,
    sun: Res<'w, SunDir>,
    crossing: Res<'w, CloudCrossing>,
    lens: Res<'w, Lens>,
    light: Res<'w, GalaxyLight>,
    field: Field<'w>,
    waterline: Option<Res<'w, Waterline>>,
}

impl SkyInputs<'_> {
    /// Returns the lit underwater colour when submerged in liquid, smoothed from 0 to -1.5 m.
    fn murk(&self) -> Option<Vec3> {
        let vantage = &*self.vantage;
        let base = super::murk::under(&self.local, vantage).filter(|_| self.wet())?;
        let glowing = base != super::fog::UNDERWATER;
        let tinted = super::murk::lit(base, &self.palette, glowing);
        Some(if glowing {
            tinted
        } else {
            self.palette
                .horizon
                .lerp(tinted, super::murk::deep_share(vantage.altitude))
        })
    }

    /// Returns what the camera's place adds to the palette.
    ///
    /// The rim along the horizon shows once the sky above has thinned by height, as bright as
    /// the air of the planet makes it, and hands over to the halo shell of the planet above the air.
    fn look(&self) -> SkyLook {
        let vantage = &*self.vantage;
        let to_render = vantage.observer.to_render;
        let leaving = smoothstep(1.0, 1.8, vantage.altitude / vantage.atmosphere.max(1.0));
        let share = self.local.air_below(vantage).share();
        let rim = Palette::under(&self.sun, vantage, &self.local).0.horizon * RIM_GAIN;
        SkyLook {
            up: vantage.up,
            dip: horizon_dip(vantage.altitude, vantage.radius),
            sun_height: self.sun.height,
            halo: glare::strength(self.sun.share(), vantage.air, self.field.gain()),
            air: vantage.air,
            whiteout: self.crossing.depth,
            rim: rim * (share - vantage.air) * (1.0 - leaving),
            to_galaxy: Mat3::from_quat(to_render.inverse().as_quat()),
            mapped: self.light.map().is_some(),
            murk: self.murk(),
            heading: self.lens.heading,
            beta: self.lens.beta,
        }
    }
}

impl SkyInputs<'_> {
    /// Returns whether the water surface under the camera holds water there: a camera below sea
    /// level in a hole dug on land is not under the sea.
    fn wet(&self) -> bool {
        self.waterline.as_ref().is_none_or(|line| line.sea)
    }

    /// Returns the angular radius in radians of the star of the system, 0 outside a world, and
    /// the exposure gain the corona is drawn at, 0 below the surface of a sea.
    fn corona(&self, look: &SkyLook) -> (f32, f32) {
        let star = self.local.0.as_ref().map(|near| near.system.star.radius);
        let size = star.map_or(0.0, |radius| {
            angle(radius, self.vantage.observer.eye.length())
        });
        let gain = match look.murk {
            Some(_) => 0.0,
            None => self.field.gain(),
        };
        (size, gain)
    }
}

/// Centers the dome on the camera and refreshes the shader values. An eclipse dims the glow of
/// the star in the air and shows its corona.
fn update_dome(
    inputs: SkyInputs,
    mut domes: Query<
        (
            &mut Transform,
            &mut GlobalTransform,
            &MeshMaterial3d<SkyMaterial>,
        ),
        With<SkyDome>,
    >,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let look = inputs.look();
    let mut sky = SkyUniform::new(&inputs.palette, &look);
    eclipse::shade(&mut sky, inputs.sun.covered, inputs.corona(&look));
    let veil = skylight::veil(inputs.field.luminance(), inputs.vantage.air);
    sky.galaxy.x *= skylight::band(veil);
    let pose =
        Transform::from_translation(inputs.vantage.camera).with_scale(Vec3::splat(DOME_RADIUS));
    for (mut transform, mut global, handle) in &mut domes {
        super::pin(pose, &mut transform, &mut global);
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.sky = sky;
            material.map = inputs.light.map();
        }
    }
}

/// Registers the dome systems; the update runs once the camera is tracked and the clouds are known.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Loading), spawn_dome)
        .add_systems(
            PostUpdate,
            update_dome
                .after(super::clouds::drift)
                .after(super::warp::run),
        );
}
