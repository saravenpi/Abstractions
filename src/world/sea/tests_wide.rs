//! Tests of the wide sea floor map and of what the water shader makes of it: over deep water the sea is
//! opaque whatever terrain mesh is drawn under it, or none.

use super::*;
use crate::world::sea::absorb::{path, through};
use crate::world::sea::blend::smooth;
use crate::world::sea::depth::{self, BLANK, encode};
use crate::world::sea::follow::HANDOVER;
use crate::world::sea::liquid::Liquid;
use crate::world::sea::mesh::lines;

/// The water shader.
const SHADER: &str = include_str!("water.wesl");

/// Depth in metres the shader caps a water column at, `DEEP` in the shader.
const DEEP: f32 = 12.0;

/// A bed that sinks one centimetre per fine texel toward +x.
struct Slope;

impl Bed for Slope {
    /// Reads a depth of one centimetre per texel of x.
    fn texel(&self, texel: IVec2) -> [u8; 4] {
        encode(texel.x as f32 * 0.01, false)
    }
}

/// Replays the opacity of the near sea seen straight down, without foam and without the sky: `sounded` is
/// the depth of the height model in metres and `measured` the depth the depth buffer gives, [`DEEP`] where
/// nothing is drawn under the water.
fn cover(sounded: f32, measured: f32) -> f32 {
    let shoal = 1.0 - smooth(10.0, 12.0, sounded);
    let column = DEEP + (measured.min(DEEP) - DEEP) * shoal;
    let clear = through(&Liquid::WATER, path(column, 1.0)).min_element();
    (1.0 - clear) * smooth(0.0, 0.08, column)
}

/// The wide map holds the bed every [`STRIDE`] fine texels around the focus, fills within the budget of
/// the fine map, and reaches past the rim of the sea mesh and past where the near sea fades out.
#[test]
fn the_wide_map_reads_the_bed_out_to_the_rim_of_the_sea() {
    let mut images = Assets::<Image>::default();
    let mut wide = WideFloor::new(&mut images);
    let at = Vec2::new(1234.0, -777.0);
    for _ in 0..40 {
        wide.follow(at, &Slope, &mut images);
    }
    assert_eq!(wide.origin(), Vec2::new(1248.0, -768.0));
    let image = images.get(&wide.image()).expect("the wide map");
    let data = image.data.as_deref().unwrap_or_default();
    for texel in [
        IVec2::new(39, -24),
        IVec2::new(-20, 30),
        IVec2::new(102, -80),
    ] {
        let slot = depth::offset(texel);
        assert_eq!(data[slot..slot + 4], Slope.texel(texel * STRIDE));
    }
    let rim = lines().last().copied().unwrap_or_default();
    assert!(HALF - TEXEL * STRIDE as f32 > rim.max(HANDOVER) + TEXEL * STRIDE as f32);
    for line in [
        "const WIDE_SPAN: f32 = 4096.0;",
        "const WIDE_TEXEL: f32 = 32.0;",
        "const WIDE_FADE_START: f32 = 1792.0;",
        "const WIDE_FADE_END: f32 = 1984.0;",
        "let o = abs(p - water.blend.zw);",
    ] {
        assert!(SHADER.contains(line), "{line}");
    }
    assert_eq!((2.0 * HALF, TEXEL * STRIDE as f32), (4096.0, 32.0));
    assert!(rim + 32.0 < 1792.0 && 1984.0 <= HALF - 32.0);
}

/// Over deep sea the water is opaque with no bed chunk loaded, with a chunk half loaded right under the
/// surface, and over the flat sea of a coarse mesh: the height model says deep, so what is drawn below is
/// not asked. A map that is not filled yet reads deep water too.
#[test]
fn deep_water_is_opaque_whatever_is_drawn_below() {
    for sounded in [12.0, 14.0, 16.0] {
        for measured in [DEEP, 1.5, 1.2, 0.4, 0.02, 0.0] {
            assert!(cover(sounded, measured) > 0.999, "{sounded} {measured}");
        }
    }
    let blank = f32::from(u16::from_be_bytes([BLANK[0], BLANK[1]])) / 65535.0 * 20.0 - 4.0;
    assert!(blank >= 12.0 && cover(blank, 0.3) > 0.999);
    let mut images = Assets::<Image>::default();
    let fresh = WideFloor::new(&mut images);
    let image = images.get(&fresh.image()).expect("the wide map");
    let data = image.data.as_deref().unwrap_or_default();
    assert!(!data.is_empty() && data.as_chunks::<4>().0.iter().all(|texel| *texel == BLANK));
}

/// Where the height model says the water is shallower than the cap, the mesh drawn below sets how clear
/// the water is: clear over a bed half a metre down, gone at the waterline, more opaque as the bed sinks,
/// and opaque where no mesh is loaded yet.
#[test]
fn shallow_water_is_clear_only_over_a_bed_that_is_drawn() {
    assert!(cover(1.0, 0.5) < 0.6 && cover(1.0, 0.5) > 0.2);
    assert_eq!(cover(0.5, 0.0), 0.0);
    assert!(cover(1.0, DEEP) > 0.999);
    assert!(cover(6.0, 0.5) < 0.6 && cover(6.0, 4.0) > cover(6.0, 2.0));
    for line in [
        "const SOUND_START: f32 = 10.0;",
        "const SOUND_END: f32 = 12.0;",
        "let shoal = 1.0 - smoothstep(SOUND_START, SOUND_END, sounding(p, bed));",
        "let column = mix(DEEP, measured, shoal);",
        "return mix(mix(MAP_RANGE - MAP_LAND, depth, known), bed.y, bed.w);",
        "let edge = offing_edge(column, min(fwidth(column), EDGE_PIXEL_CAP));",
        "col = vec4<f32>(color, max(cover, foam) * edge);",
    ] {
        assert!(SHADER.contains(line), "{line}");
    }
}
