//! Tests of the ground materials: the arrays, their mipmaps, the table of mean colours against the files,
//! the sources of the files and the frame the shader lays them in.

use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::files::{load, read};
use super::frame::texels;
use super::layers::{array, build, decode};
use super::mips::{chain, levels, linear_table};
use super::tune::PERIOD;
use crate::space::{Anchor, Frame};
use crate::universe::Universe;
use crate::world::lands::KINDS;

/// Both arrays hold one layer per material, of the same size, with every mipmap level down to one texel.
#[test]
fn the_arrays_match() {
    let arrays = build().expect("the ground files read");
    for image in [&arrays.albedo, &arrays.pack] {
        let size = image.texture_descriptor.size;
        let side = size.width;
        let texels: u32 = (0..levels(side)).map(|level| (side >> level).pow(2)).sum();
        assert!(side.is_power_of_two() && side >= 1024);
        assert_eq!(size.height, side);
        assert_eq!(size.depth_or_array_layers as usize, KINDS.len());
        assert_eq!(image.texture_descriptor.mip_level_count, levels(side));
        let bytes = image.data.as_ref().map_or(0, Vec::len);
        assert_eq!(bytes, KINDS.len() * texels as usize * 4);
    }
}

/// Missing ground files and invalid or empty layer inputs return nothing instead of failing loudly.
#[test]
fn missing_or_invalid_files_return_none() {
    assert!(read("missing-kind", "albedo").is_none());
    assert!(decode(b"not a png", true).is_none());
    assert!(array(&[], true).is_none());
}

/// The mean colour of each material in the table is the mean of its albedo file, in linear values, so the
/// detail drawn over the colour of a place keeps that colour on average.
#[test]
fn the_table_holds_the_means_of_the_files() {
    let table = linear_table();
    let files = load("albedo").expect("the albedo files read");
    for (kind, file) in KINDS.iter().zip(&files) {
        let (texels, side) = decode(file, true).expect("an albedo file of the right size");
        assert!(side.is_power_of_two() && side >= 1024);
        let mut sum = [0.0_f64; 3];
        for texel in texels.as_chunks::<4>().0 {
            for (c, total) in sum.iter_mut().enumerate() {
                *total += f64::from(table[usize::from(texel[c])]);
            }
        }
        let count = (texels.len() / 4) as f64;
        for (c, total) in sum.iter().enumerate() {
            let mean = (total / count) as f32;
            assert!(
                (mean - kind.mean[c]).abs() < 0.002,
                "{} channel {c}: {mean}",
                kind.name
            );
        }
    }
}

/// A mipmap averages colour as light: two black and two white texels give the sRGB level of half the
/// light, not half the level, and the last level of a chain is the mean of the first.
#[test]
fn mipmaps_average_light() {
    let black_white = [
        0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0,
    ]
    .to_vec();
    let all = chain(black_white.clone(), 2, true);
    assert_eq!(all.len(), 16 + 4);
    assert_eq!(&all[16..], &[188, 188, 188, 128]);
    let plain = chain(black_white, 2, false);
    assert_eq!(&plain[16..], &[128, 128, 128, 128]);
}

/// Every file under `assets/ground` has a row in `SOURCES.md` with its CC0 licence, and every row names a
/// file that is there.
#[test]
fn every_file_has_its_source() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ground");
    let sources = std::fs::read_to_string(folder.join("SOURCES.md")).expect("the sources");
    let rows: Vec<&str> = sources
        .lines()
        .filter(|line| line.starts_with("| `"))
        .collect();
    let entries = std::fs::read_dir(&folder).expect("the folder");
    let mut files: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name != "SOURCES.md")
        .collect();
    files.sort();
    assert_eq!(files.len(), 2 * KINDS.len());
    for file in &files {
        let cell = format!("| `{file}` |");
        assert!(
            rows.iter().any(|row| row.starts_with(&cell)),
            "{file} has no source"
        );
    }
    for row in &rows {
        assert!(row.contains("| CC0 1.0 |"), "not CC0: {row}");
        assert!(
            files
                .iter()
                .any(|file| row.starts_with(&format!("| `{file}` |"))),
            "no file: {row}"
        );
    }
}

/// Returns where the shader lays the frame point `point` drawn under `anchor`: the render position turned
/// to frame axes, plus the wrapped origin, as the texels hand them over.
fn laid(anchor: &Anchor, point: DVec3) -> Vec3 {
    let [x, y, z, origin] = texels(anchor);
    let render = anchor.to_render(point);
    Mat3::from_cols(x.truncate(), y.truncate(), z.truncate()) * render + origin.truncate()
}

/// Returns three anchors around `point`, each with its own origin and turn of the render axes, on the frame
/// of a planet.
fn anchors(point: DVec3) -> [Anchor; 3] {
    let frame = Frame::Surface(Universe::new(4).home());
    let anchor = |origin, rotation| Anchor {
        frame,
        origin,
        rotation,
        flat: false,
    };
    [
        anchor(point + DVec3::new(-67.25, 21.5, -78.75), DQuat::IDENTITY),
        anchor(
            point + DVec3::new(42.75, 41.5, 21.25),
            DQuat::from_rotation_x(0.7),
        ),
        anchor(
            point + DVec3::new(40.0, 3.0, -25.0),
            DQuat::from_euler(EulerRot::YXZ, 1.1, -0.4, 2.0),
        ),
    ]
}

/// The frame of the shader keeps a place of the ground at the same place of its maps across a rebase and a
/// turn of the render axes, modulo the period of the maps, to two millimetres far from the planet centre.
#[test]
fn the_frame_holds_across_a_rebase() {
    let point = DVec3::new(1_234_567.25, -6_000_321.5, 2_345_678.75);
    let half = Vec3::splat(PERIOD as f32 / 2.0);
    let wrapped = point.rem_euclid(DVec3::splat(PERIOD)).as_vec3();
    for anchor in anchors(point) {
        let off = (laid(&anchor, point) - wrapped + half).rem_euclid(2.0 * half);
        let gap = off - half;
        assert!(gap.abs().max_element() < 2e-3, "{gap} under {anchor:?}");
        assert_eq!(texels(&anchor)[3].w, 1.0);
    }
}
