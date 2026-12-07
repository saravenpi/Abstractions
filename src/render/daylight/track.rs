//! The light of the planet under the camera, worked out once per frame for every shader that
//! lights a place of it: the ground, the sea and the ball the planet turns into from afar.

use bevy::prelude::*;

use super::ambient::with_ground;
use super::{PlaceUniform, Sky};
use crate::render::Shelter;
use crate::render::moonlight::{Moonlight, STARLIGHT};
use crate::render::sun::SunDir;
use crate::render::vantage::{LocalSystem, Vantage};
use crate::settings::{Persistent, Settings};

/// Linear grey of the ground of a place whose body is not known, a mean land albedo.
const GROUND: f32 = 0.2;

/// The uniform block of the light of the planet under the camera, all zero outside a world.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct PlaceLight(pub PlaceUniform);

/// The systems that work out [`PlaceLight`]. Whatever hands it to a shader runs after this set.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlaceLit;

/// Returns the ambient brightness the stars add to a complete night under `moon`: all of
/// [`STARLIGHT`] without a moon, less as the moon takes over.
pub fn starlight(moon: &Moonlight) -> f32 {
    STARLIGHT * (1.0 - moon.0.map_or(0.0, |glow| glow.share.min(1.0)))
}

/// Returns the sky of the body under the camera of `vantage` in the system `local`, on a night
/// lit by `moon`, or nothing outside a world.
pub fn sky_below(vantage: &Vantage, local: &LocalSystem, moon: &Moonlight) -> Option<Sky> {
    let star = local.0.as_ref()?.system.star.color;
    let air = local.air_below(vantage);
    let size = (vantage.radius, vantage.atmosphere);
    Some(Sky::of(star, &air, size, starlight(moon)))
}

/// Returns the uniform block for a camera at `vantage` that sees the star as `sun` does: the
/// planet centre in render space, the star, the air, the light the rule gives the camera, and the
/// height of the camera, worked out in 64 bits, that the shader measures every other height from.
pub fn block(sky: &Sky, vantage: &Vantage, sun: &SunDir) -> PlaceUniform {
    let observer = &vantage.observer;
    let below = observer.center - observer.eye;
    let down = (observer.to_render * below).as_vec3();
    let place = sky.uniform(
        vantage.camera + down,
        sun.dir,
        (sun.height, vantage.altitude),
    );
    let high = below.length() - f64::from(sky.radius);
    place.seen_from(vantage.camera, vantage.up, high)
}

/// Returns `place` with the glint of the sun and the moon on the sea on when `on`, off when not:
/// the w of its `eye_sun`, which the sea shader multiplies both glints by.
pub fn glinting(place: PlaceUniform, on: bool) -> PlaceUniform {
    let eye_sun = place.eye_sun.truncate().extend(f32::from(u8::from(on)));
    PlaceUniform { eye_sun, ..place }
}

/// Returns `place` telling the shaders that `share` of the ambient light of the open sky reaches the
/// camera, as [`Shelter`] dims the ambient light of the scene: the x of its `shelter`, whose y, the
/// light of the star, it keeps.
pub fn sheltered(place: PlaceUniform, share: f32) -> PlaceUniform {
    PlaceUniform {
        shelter: Vec4::new(share, place.shelter.y, 0.0, 0.0),
        ..place
    }
}

/// The moonlight, the settings and the shelter of the camera that [`place_light`] reads.
type Lit<'w> = (
    Res<'w, Moonlight>,
    Option<Res<'w, Persistent<Settings>>>,
    Option<Res<'w, Shelter>>,
);

/// Works out the light of the planet under the camera for this frame, once the camera, the star
/// and the moon are tracked, under the light of the star at the camera, with the sea glint the
/// settings ask for (on without settings) and the shelter of the camera under the ground (the open
/// sky without one). The
/// cloud over the camera takes nothing from it: the lights of the scene carry the clear light at
/// the camera, and every shader that reads the place shades its own pixels under the clouds, so a
/// cloud over the camera darkens what stands under it and nothing else.
pub fn place_light(
    place: (Res<Vantage>, Res<LocalSystem>, Res<SunDir>),
    (moon, settings, shelter): Lit,
    mut light: ResMut<PlaceLight>,
) {
    let (vantage, local, sun) = place;
    let sky = sky_below(&vantage, &local, &moon).map(|sky| Sky {
        lux: sun.lux,
        ..sky
    });
    let ground = local
        .below(&vantage)
        .map_or(Vec3::splat(GROUND), |body| body.record.class.look().land);
    let share = shelter.map_or(1.0, |shelter| shelter.0);
    let block = sky.map_or(PlaceUniform::default(), |sky| {
        sheltered(with_ground(block(&sky, &vantage, &sun), ground), share)
    });
    let on = settings.is_none_or(|settings| settings.graphics.lighting.water_glint);
    light.set_if_neq(PlaceLight(glinting(block, on)));
}
