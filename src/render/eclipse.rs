//! Eclipses: how much of the disc of the star a planet or a moon covers, seen from a point of
//! the system, and what that takes from the light.
//!
//! The star and the body are two discs on the sky. Their angular radii and the angle between
//! their centres give the share of the disc of the star the body hides, [`overlap`]. That share
//! is taken from the direct light, the glare and the glow of the star, and by day from the
//! light of the sky, which is that same light scattered by the air. Once the disc is all but
//! covered the corona shows: the thin outer gas of the star, always there and outshone by the
//! disc a million times over. `sky.wesl` draws it by [`CORONA_PEAK`] and the cube of the distance.

use std::f64::consts::PI;

use bevy::math::DVec3;

use super::celestial::smoothstep;
use super::sky::SkyUniform;
use super::sun::SunDir;

/// Share of the light of the day sky left under a total eclipse: the air around the shadow of
/// the moon still scatters light into it, about as much as a night sky gets, 40 of 650. A share of 1.
pub const TOTALITY_SKY: f32 = 0.06;

/// Covered share of the disc of the star from which the corona starts to show. It is whole once
/// the disc is all covered. A share of 1.
pub const CORONA_FROM: f32 = 0.97;

/// Luminance in linear light of the corona at the rim of the star, at the reference exposure.
/// Unit: linear light.
#[cfg(test)]
pub const CORONA_PEAK: f32 = 3.0;

/// Returns the share of a disc of the angular radius `star` that a disc of the angular radius
/// `body` covers when their centres stand `apart` from each other, all three in radians: 0 when
/// they do not touch, 1 when the star is all behind the body, the ratio of their areas when the
/// body is all in front of a larger star, and the area of the lens they share in between.
pub fn overlap(star: f64, body: f64, apart: f64) -> f64 {
    if star <= 0.0 || body <= 0.0 || apart >= star + body {
        return 0.0;
    }
    if apart <= (body - star).abs() {
        return (body / star).min(1.0).powi(2);
    }
    let (a, b, d) = (star, body, apart);
    let near = ((d * d + a * a - b * b) / (2.0 * d * a))
        .clamp(-1.0, 1.0)
        .acos();
    let far = ((d * d + b * b - a * a) / (2.0 * d * b))
        .clamp(-1.0, 1.0)
        .acos();
    let kite = ((a + b - d) * (d + a - b) * (d - a + b) * (d + a + b))
        .max(0.0)
        .sqrt();
    ((a * a * near + b * b * far - 0.5 * kite) / (PI * a * a)).clamp(0.0, 1.0)
}

/// Returns the angular radius in radians of a ball of `radius` metres whose centre is `distance`
/// metres away: the angle its rim stands at, a quarter turn from its surface and inside it.
fn disc(radius: f64, distance: f64) -> f64 {
    (radius / distance.max(1.0e-9)).min(1.0).asin()
}

/// Returns the share of the disc of a star of `star` metres of radius, which stands at the
/// origin, that the ball `body`, its centre in metres from the star and its radius in metres,
/// covers for a point `at` metres from the star. A body farther than the star covers nothing,
/// and a point inside the body sees no star.
pub fn covered(at: DVec3, star: f64, body: (DVec3, f64)) -> f32 {
    let (centre, radius) = body;
    let (to_star, to_body) = (-at, centre - at);
    let (far, near) = (to_star.length(), to_body.length());
    if near >= far {
        return 0.0;
    }
    if near <= radius {
        return 1.0;
    }
    let apart = to_star.angle_between(to_body);
    overlap(disc(star, far), disc(radius, near), apart) as f32
}

/// Returns `sun` as the camera sees it past the planets and moons that leave the share `open`
/// of the light of the star: the share they hide, taken from the light that reaches the camera.
pub fn dimmed(sun: SunDir, open: f32) -> SunDir {
    SunDir {
        lit: sun.lit * open,
        covered: 1.0 - open,
        ..sun
    }
}

/// Returns the share of its light the sky keeps while the share `covered` of the disc of the
/// star is hidden, where the share `day` of that light is the light of the star scattered by
/// the air: all of it at night and under no air, [`TOTALITY_SKY`] of it by day at totality.
pub fn skylight(covered: f32, day: f32) -> f32 {
    1.0 - (1.0 - TOTALITY_SKY) * covered.clamp(0.0, 1.0) * day.clamp(0.0, 1.0)
}

/// Returns how far the corona shows while the share `covered` of the disc of the star is
/// hidden: nothing under [`CORONA_FROM`], all of it at totality.
pub fn corona(covered: f32) -> f32 {
    smoothstep(CORONA_FROM, 1.0, covered)
}

/// Writes an eclipse that hides the share `covered` of the disc of the star into the values of
/// the dome: the glow of the star in the air keeps the share left, and the corona shows around
/// a star whose radius covers `angle` radians, at the exposure gain `gain`.
pub fn shade(sky: &mut SkyUniform, covered: f32, (angle, gain): (f32, f32)) {
    sky.sun.w *= 1.0 - covered.clamp(0.0, 1.0);
    sky.galaxy.w = corona(covered) * gain.max(0.0);
    sky.to_galaxy_x.w = angle.max(0.0);
}
