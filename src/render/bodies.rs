//! The star, the planets and the moons of the current system, drawn as spheres in their true
//! directions with the detail their size on the screen needs, with the clouds and the rings of
//! the planets that have them. The planet under the camera is handed over to the ground of the
//! world through its veil, see [`veil`].

mod bake;
mod class;
mod dot;
mod light;
mod lod;
mod material;
mod photosphere;
mod rings;
mod spawn;
mod sphere;
mod surface;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_app;
#[cfg(test)]
mod tests_bake;
#[cfg(test)]
mod tests_dot;
#[cfg(test)]
mod tests_giant;
#[cfg(test)]
mod tests_light;
#[cfg(test)]
mod tests_lod;
#[cfg(test)]
mod tests_photosphere;
#[cfg(test)]
mod tests_sphere;
#[cfg(test)]
mod tests_star;
#[cfg(test)]
mod tests_surface;
#[cfg(test)]
mod tests_veil;
mod tune;
mod veil;

use bevy::asset::embedded_asset;
use bevy::math::{DQuat, DVec3};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;

pub use material::BodyMaterial;
pub use rings::RingMaterial;

use self::tune::VEIL_REACH;
use self::veil::Veil;

use super::vantage::{LocalSystem, Scene, Vantage};
use super::{air::Air, atmosphere::halo_scale, warp::Lens};
use crate::universe::{BodyId, PlanetSpec, system_reach};
use crate::world::{Link, globe::far::sky_from};

/// Angular radius in radians under which the disc of the star is not drawn: a ball under two pixels
/// across is not steady, and the point the star field draws for it is far wider and brighter.
pub const STAR_POINT: f32 = 0.0009;

/// Radii of a star that its warp bubble reaches. A star has no Hill sphere and does not move, so
/// this stands for it: its bubble is carried between the shares of it that planets use.
const STAR_REACH: f64 = 200.0;

/// A body of the current system drawn by the sky.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    /// The star.
    Star,
    /// A planet or a moon.
    Planet(BodyId),
    /// The halo of air around a planet or a moon.
    Halo(BodyId),
    /// The cloud shell around a solid planet or moon with clouds.
    Clouds(BodyId),
    /// The veil of a planet or moon: its ball blended over the ground of the world while it
    /// is the one under the camera, see [`veil`].
    Veil(BodyId),
    /// The rings of a planet.
    Rings(BodyId),
}

/// A body placed at its true distance and size; the camera has no far plane.
struct Orb {
    pos: DVec3,
    turn: DQuat,
    radius: f64,
    carried: f64,
    least_angle: f32,
    shown: bool,
}

/// Returns the angular radius in radians of a ball of `radius` metres seen from `distance`
/// metres: the radius over the distance, the size the star is drawn with at any distance.
pub fn angle(radius: f64, distance: f64) -> f32 {
    (radius / distance.max(1.0e-9)) as f32
}

/// Returns the star of the current system ready to be placed: a disc of its true angular size,
/// which shrinks as the camera leaves it but never under a steady dot of [`STAR_POINT`] while the
/// camera is inside the system, so the sun stays in the sky of every planet and of the space
/// between them, at any speed. Past the reach of the system the star field draws it.
fn star(scene: &Scene) -> Option<Orb> {
    let star = &scene.local.0.as_ref()?.system.star;
    let distance = scene.vantage.observer.eye.length();
    Some(Orb {
        pos: DVec3::ZERO,
        turn: DQuat::IDENTITY,
        radius: star.radius,
        carried: star.radius * STAR_REACH,
        least_angle: STAR_POINT,
        shown: distance <= system_reach(star) || angle(star.radius, distance) >= STAR_POINT,
    })
}

impl Body {
    /// Returns where this body is in the star system, its size and whether the sky draws it now.
    fn orb(self, scene: &Scene) -> Option<Orb> {
        let id = match self {
            Body::Star => return star(scene),
            Body::Planet(id) | Body::Halo(id) | Body::Clouds(id) | Body::Veil(id) => id,
            Body::Rings(id) => id,
        };
        let (planet, pos) = scene.body(id)?;
        let size = angle(planet.radius, pos.distance(scene.vantage.observer.eye));
        let (radius, grow) = self.reach(planet, size)?;
        let reach = system_reach(&scene.local.0.as_ref()?.system.star);
        let turn = match self {
            Body::Planet(_) | Body::Veil(_) => Link::orbiting(planet, scene.clock.seconds).turn,
            _ => DQuat::IDENTITY,
        };
        Some(Orb {
            pos,
            turn,
            radius,
            carried: planet.hill_radius(),
            least_angle: dot::least(grow, pos, scene.vantage.observer.eye),
            shown: self.shown(planet, pos, &scene.vantage, reach),
        })
    }

    /// Returns the radius in metres of what this body draws around `planet`, whose radius covers
    /// `size` radians, and that radius over the radius of the planet, or nothing for the rings of
    /// a planet without rings.
    fn reach(self, planet: &PlanetSpec, size: f32) -> Option<(f64, f32)> {
        match self {
            Body::Halo(_) => Some(halo_scale(planet, size)).map(|k| (planet.radius * k as f64, k)),
            Body::Rings(_) => planet
                .rings
                .map(|rings| (rings.outer, (rings.outer / planet.radius) as f32)),
            Body::Clouds(_) => {
                bake::shell_radius(planet).map(|shell| (shell, (shell / planet.radius) as f32))
            }
            _ => Some((planet.radius, 1.0)),
        }
    }

    /// Returns whether the sky draws this body of `planet` at `pos` for `vantage` inside `reach`.
    /// The planet under the camera is drawn as its veil up to [`VEIL_REACH`] radii and opaque past
    /// it, where its veil is whole, and its cloud shell from the foot of the hand-over on.
    fn shown(self, planet: &PlanetSpec, pos: DVec3, vantage: &Vantage, reach: f64) -> bool {
        let below = vantage.is(planet.id);
        if vantage.observer.eye.length() > reach {
            return false;
        }
        let away = pos.distance(vantage.observer.eye);
        match self {
            Body::Halo(_) => {
                let airy = planet.atmosphere_height > 0.0 && Air::of(&planet.record).share() > 0.0;
                airy && (!below || vantage.air <= 0.0)
            }
            Body::Rings(_) => true,
            Body::Clouds(_) => !below || away > sky_from(planet.radius),
            Body::Veil(_) => below && away <= VEIL_REACH * planet.radius,
            _ => !below || away > VEIL_REACH * planet.radius,
        }
    }
}

/// The parts of a body [`follow`] places and shows: where it is drawn, whether it is, and the share
/// of a veil.
type Placed<'a> = (
    &'a Body,
    &'a mut Transform,
    &'a mut GlobalTransform,
    &'a mut Visibility,
    Option<&'a Veil>,
);

/// Places every body where the camera sees it (or through the warp lens) and shows or hides it: a
/// veil only while some of it is drawn.
pub(super) fn follow(scene: Scene, lens: Res<Lens>, mut bodies: Query<Placed>) {
    let vantage = &scene.vantage;
    let observer = &vantage.observer;
    for (body, mut transform, mut global, mut visibility, veil) in &mut bodies {
        let Some(orb) = body.orb(&scene) else {
            continue;
        };
        let seen = lens.body(observer.to_render * (orb.pos - observer.eye), orb.carried);
        let at = seen.offset.as_vec3();
        let size = (orb.radius as f32 * seen.scale).max(orb.least_angle * at.length());
        let turn = match body {
            Body::Rings(_) | Body::Planet(_) | Body::Veil(_) => observer.to_render * orb.turn,
            _ => DQuat::IDENTITY,
        };
        let pose = Transform::from_translation(vantage.camera + at).with_rotation(turn.as_quat());
        super::pin(
            pose.with_scale(Vec3::splat(size)),
            &mut transform,
            &mut global,
        );
        let drawn = orb.shown && veil.is_none_or(|veil| veil.share > 0.0);
        visibility.set_if_neq(match drawn {
            true => Visibility::Visible,
            false => Visibility::Hidden,
        });
    }
}

/// Embeds the shaders, registers the materials and runs the bodies once the camera is tracked.
pub(super) fn plugin(app: &mut App) {
    embedded_asset!(app, "bodies.wesl");
    embedded_asset!(app, "rings.wesl");
    photosphere::plugin(app);
    app.add_plugins((
        MaterialPlugin::<BodyMaterial>::default(),
        MaterialPlugin::<RingMaterial>::default(),
    ))
    .init_resource::<sphere::Spheres>()
    .add_systems(
        PostUpdate,
        (
            spawn::populate.run_if(resource_changed::<LocalSystem>),
            (bake::finish.before(light::planets), sphere::finish),
            veil::fade.before(follow),
            follow.after(super::warp::run),
            photosphere::shine
                .after(follow)
                .run_if(any_with_component::<Body>),
            (lod::shape, lod::sharpen).after(follow),
            light::planets.after(follow).after(super::PlaceLit),
            (veil::dress, veil::dress_clouds).after(light::planets),
            light::rings,
        )
            .after(super::sun::track),
    );
}
