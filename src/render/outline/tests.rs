//! Tests of the outline: its width follows the distance and the rows, a grown box sticks out by
//! that width on every side, whatever its size and its scale, and the copies of each mesh draw in
//! the order that leaves only the outer border: covers, then halos, then lines.

use bevy::pbr::Material;
use bevy::prelude::*;

use super::cover::CoverMaterial;
use super::rim::{RimMaterial, SHADE};
use super::{HALO_PX, Layer, grown, width};

/// A pixel at 540 rows and 60 degrees covers about 2.1 mm at one metre; twice as far it covers
/// twice as much, and on twice the rows half as much.
#[test]
fn the_halo_keeps_its_width_in_pixels() {
    let fov = 60f32.to_radians();
    let near = width(1.0, 1.0, fov, 540.0);
    assert!((near - 2.138e-3).abs() < 1e-5, "{near}");
    assert!((width(1.0, 2.0, fov, 540.0) - 2.0 * near).abs() < 1e-7);
    assert!((width(1.0, 1.0, fov, 1080.0) - 0.5 * near).abs() < 1e-7);
    assert!((width(2.0, 1.0, fov, 540.0) - 2.0 * near).abs() < 1e-7);
}

/// A long, flat bench and a cube, at their own size and scaled, grow by the same width on every
/// side: the hull is never thicker along the long side of a thing.
#[test]
fn a_grown_box_sticks_out_by_the_width_on_every_side() {
    let things = [
        (Vec3::new(1.5, 0.5, 0.4), Vec3::ONE),
        (Vec3::splat(0.25), Vec3::ONE),
        (Vec3::splat(0.5), Vec3::new(2.0, 0.5, 1.0)),
    ];
    for (half, scale) in things {
        let side = half * scale;
        let out = side * grown(half, scale, 0.004) - side;
        assert!(
            (out - Vec3::splat(0.004)).abs().max_element() < 1e-6,
            "{out}"
        );
    }
    let flat = grown(Vec3::new(1.0, 0.0, 1.0), Vec3::ONE, 0.004);
    assert!(flat.is_finite() && flat.y > 1.0);
}

/// The cover keeps the size of its mesh, the line sticks out by the width the setting asks and
/// the halo one game pixel more.
#[test]
fn the_halo_sticks_out_one_pixel_past_the_line() {
    for px in [1.25, 2.25] {
        assert_eq!(Layer::Cover.pixels(px), 0.0);
        assert_eq!(Layer::Line.pixels(px), px);
        assert_eq!(Layer::Halo.pixels(px), px + HALO_PX);
    }
    assert_eq!(grown(Vec3::splat(0.3), Vec3::ONE, 0.0), Vec3::ONE);
}

/// The covers draw after every transparent thing of the world, the halos after the covers and
/// the lines last, so no rim shows inside the thing and the line lies over the halo.
#[test]
fn covers_draw_before_halos_and_lines_last() {
    assert_eq!(Layer::ALL, [Layer::Cover, Layer::Halo, Layer::Line]);
    let cover = CoverMaterial {}.depth_bias();
    let (halo, line) = (RimMaterial::halo(0.5), RimMaterial::line(0.5));
    assert!(cover >= 1.0e4, "{cover}");
    assert!(cover < halo.depth_bias() && halo.depth_bias() < line.depth_bias());
}

/// The line is near white at the opacity the setting asks; the halo is black and fainter, a share
/// of the line, so the line reads on snow without the halo reading as a border.
#[test]
fn the_line_is_light_and_the_halo_dark_and_faint() {
    let (line, halo) = (RimMaterial::line(0.85), RimMaterial::halo(0.85));
    assert!(line.color.red >= 1.0 && line.color.green >= 1.0 && line.color.blue >= 1.0);
    assert_eq!(line.color.alpha, 0.85);
    assert_eq!(
        (halo.color.red, halo.color.green, halo.color.blue),
        (0.0, 0.0, 0.0)
    );
    assert!((halo.color.alpha - 0.85 * SHADE).abs() < 1e-6);
    assert!(halo.color.alpha < 0.5 * line.color.alpha);
}
