//! Tests of the depth of the near sea: over the flat sea of the coarse planet mesh it reads deep water at
//! every distance, so the straight cells of the mesh draw no rings, and over a real bed its colour and its
//! opacity follow the depth smoothly, in no bands.

use super::absorb::{path, through};
use super::liquid::Liquid;
use super::mesh::lines;

/// The shader source, to pin the formulas mirrored here.
const SHADER: &str = include_str!("water.wesl");

/// The coarse mesh source, to pin how far below sea level it draws its flat sea.
const COARSE: &str = include_str!("../mesh/style.rs");

/// Metres below sea level of the flat sea of the coarse mesh, as `SEA_DROP` in `style.rs`.
const SEA_DROP: f32 = 12.0;

/// Depth in metres the shader caps a water column at, as `DEEP`.
const DEEP: f32 = 12.0;

/// Mirrors the opacity of the near sea seen straight down, without foam and without the sky: one less the
/// least share of the light of the bed that crosses a column `measured` metres deep under a fragment lying
/// `sag` metres under the sea level sphere on the straight cell of its mesh.
fn opacity(measured: f32, sag: f32) -> f32 {
    let column = (measured + sag.max(0.0)).min(DEEP);
    1.0 - through(&Liquid::WATER, path(column, 1.0)).min_element()
}

/// Returns how far the middle of a straight edge `width` metres long between two points of the
/// sea level sphere of `radius` metres lies under that sphere.
fn chord_sag(width: f64, radius: f64) -> f32 {
    (radius * (1.0 - (0.5 * width / radius).cos())) as f32
}

/// Over the coarse flat sea every cell of the near sea mesh is deep water, on the smallest and the largest
/// planet, although its straight cells sag below the sea level sphere.
#[test]
fn the_coarse_sea_reads_deep_under_every_cell() {
    let edges = lines();
    for radius in [3000.0, 6000.0, 40_000.0] {
        for pair in edges.windows(2) {
            let sag = chord_sag(f64::from(pair[1] - pair[0]), radius);
            let seen = opacity(SEA_DROP - sag, sag);
            assert!(seen > 0.999, "{radius} {pair:?}: {seen}");
        }
    }
    for line in [
        "let sag = max(-sea_height(world), 0.0);",
        "let measured = min(column_depth(in.position, max(rise, 0.0) * dist) + sag, DEEP);",
        "let column = mix(DEEP, measured, shoal);",
        "const DEEP: f32 = 12.0;",
    ] {
        assert!(SHADER.contains(line), "{line}");
    }
    assert!(COARSE.contains("const SEA_DROP: f32 = 12.0;"));
}

/// The water gets more opaque as it deepens, by less than one percent a centimetre, from clear at the
/// waterline to all but opaque at the cap: no shelf and no bands of shade, the steps that drew the shallows
/// as pixel art.
#[test]
fn the_water_deepens_without_bands() {
    let seen: Vec<f32> = (0..=1200)
        .map(|cm| opacity(cm as f32 * 0.01, 0.0))
        .collect();
    assert_eq!(seen[0], 0.0);
    assert!(seen[1200] > 0.999);
    for pair in seen.windows(2) {
        assert!(pair[1] >= pair[0] && pair[1] - pair[0] < 0.01, "{pair:?}");
    }
    for gone in [
        "shelved",
        "SHELF_START",
        "* 6.0 + 0.5) / 6.0",
        "let spot = (cell",
    ] {
        assert!(!SHADER.contains(gone), "{gone}");
    }
}
