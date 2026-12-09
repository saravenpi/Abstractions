//! Tests of the disc of the star up close: it is as bright as its surface, so the eye sees it
//! saturated at any exposure and its detail through a solar filter; its surface turns and its
//! cells age on the clock of the universe; the shader saturates at the level bloom was tuned at.

use bevy::camera::Exposure;
use bevy::math::DQuat;
use bevy::prelude::*;

use super::photosphere::{still, turning};
use crate::render::Filter;
use crate::render::sun::disc_luminance;
use crate::universe::{StarSpec, Universe, centre, limb};

/// Returns the home star of seed 57, a G star.
fn g_star() -> StarSpec {
    let universe = Universe::new(57);
    universe
        .system(universe.planet(universe.home()).id.star)
        .star
}

/// Returns the linear value a pixel of luminance `nits` gets at the EV100 `ev`, as Bevy exposes it.
fn exposed(nits: f32, ev: f32) -> f32 {
    nits * Exposure { ev100: ev }.exposure()
}

/// The centre of the disc is its mean luminance over the mean of its limb darkening, and the disc
/// is drawn in the colour of its light at a luminance of 1.
#[test]
fn the_disc_is_as_bright_as_its_surface() {
    let star = g_star();
    let disc = still(&star);
    let mean = disc.color.w / centre(limb(star.temperature)) as f32;
    assert!(
        (mean / disc_luminance(&star) - 1.0).abs() < 1.0e-4,
        "{mean}"
    );
    let rgb = disc.color.truncate();
    let luma = 0.2126 * rgb.x + 0.7152 * rgb.y + 0.0722 * rgb.z;
    assert!((luma - 1.0).abs() < 0.02, "{rgb}");
    assert!(disc.tone.z > 0.0 && disc.tone.z < 0.01, "{}", disc.tone.z);
    assert!((disc.tone.w / disc.tone.z - 30.0).abs() < 1.0e-3);
}

/// At every exposure the camera takes the disc is hundreds of times past the brightest a pixel
/// records, so it is a saturated disc; through a filter of density 5 its centre falls back into the
/// range, where its granulation and its limb show.
#[test]
fn the_disc_saturates_but_shows_through_a_filter() {
    let star = g_star();
    let nits = still(&star).color.w;
    for ev in [5.0, Exposure::EV100_BLENDER, Exposure::EV100_BLENDER + 0.5] {
        assert!(exposed(nits, ev) > 100.0 * 9.0, "{ev}");
    }
    let filtered = exposed(
        nits,
        Exposure::EV100_BLENDER + Filter { density: 5.0 }.stops(),
    );
    assert!(filtered > 0.3 && filtered < 9.0, "{filtered}");
}

/// The surface turns with the star and its cells age with the clock: the axes fixed to the star
/// stay a rotation, change with time, and the ages wrap inside the range the shader reads.
#[test]
fn the_surface_turns_and_ages() {
    let star = g_star();
    let ground = Transform::from_xyz(1.0, 2.0, 3.0).with_scale(Vec3::splat(7.0));
    let at = |seconds: f64| {
        let mut disc = still(&star);
        turning(&mut disc, &star, (DQuat::IDENTITY, seconds), &ground);
        disc
    };
    let (now, later) = (at(1.0e9), at(1.0e9 + 3.0e5));
    let fixed = Mat3::from_cols(
        now.fixed_x.truncate(),
        now.fixed_y.truncate(),
        now.fixed_z.truncate(),
    );
    assert!((fixed.determinant() - 1.0).abs() < 1.0e-4);
    assert!(
        (fixed * Vec3::Y - Vec3::Y).length() < 1.0e-4,
        "the star turns about its pole"
    );
    assert_ne!(now.fixed_x, later.fixed_x);
    assert_ne!(now.storm.x, later.storm.x);
    assert!(
        now.storm.truncate().max_element() < 4096.0 && now.storm.truncate().min_element() >= 0.0
    );
    assert_eq!(now.storm.w, still(&star).storm.w);
    assert_eq!(now.orb, Vec4::new(1.0, 2.0, 3.0, 7.0));
}

/// The shader records light up to the level the old star was drawn at, which the bloom was tuned
/// on, keeps the hue past it, then bleaches the middle of a clipped disc to white and leaves its
/// rim the colour of the star.
#[test]
fn the_shader_saturates_at_the_old_star_level() {
    let shader = include_str!("photosphere.wesl");
    assert!(shader.contains("const SATURATED: f32 = 9.0;"));
    assert!(shader.contains("return light * min(1.0, SATURATED / max(top, 1.0e-9));"));
    let bodies = include_str!("../bodies.wesl");
    assert!(bodies.contains("let seen = body.color.rgb * (body.color.w * light * view.exposure);"));
    assert!(bodies.contains("return bleached(saturated(seen), seen, light, facing);"));
    assert!(shader.contains("const WHITE_CORE: f32 = 0.8;"));
    assert!(shader.contains("return mix(kept, tone * (SATURATED * relief), over);"));
}
