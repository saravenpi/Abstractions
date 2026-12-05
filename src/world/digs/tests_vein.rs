//! Tests of the vein a crater lays bare: a dug triangle over a vein takes the tint of its mineral once
//! the crater reaches the rock, and every other triangle keeps the colour it had.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::{DigStamp, Digs, crater, veined};
use crate::universe::{PlanetClass, PlanetRecord, Universe};
use crate::world::colormap;
use crate::world::globe::Face;
use crate::world::mesh::{Frame, GRID_POINTS, Lod, Span, chunk_heights, chunk_mesh};
use crate::world::rocks::Vein;
use crate::world::rocks::tune::SOIL_DEPTH;
use crate::world::shapes::srgb;
use crate::world::{Globe, Terrain};

/// Returns the vein field of the home planet of seed 42, and that of a planet of the same seed with no
/// vein at all.
fn fields() -> (Vein, Vein) {
    let terrain = Terrain::new(42);
    let globe = terrain.globe();
    let gas = PlanetRecord {
        class: PlanetClass::GasGiant,
        ..PlanetRecord::TEMPERATE
    };
    (
        Vein::new(globe.record(), globe.seed()),
        Vein::new(&gas, globe.seed()),
    )
}

/// Returns the first point of a line 200 m long through the planet of `vein` where `wanted` holds of
/// its closeness to a vein.
fn found(vein: &Vein, wanted: impl Fn(f32) -> bool) -> DVec3 {
    let start = DVec3::new(18_000.0, 6_390_000.0, 3_600.0);
    let way = DVec3::new(0.62, 0.55, 0.56);
    (0..4000)
        .map(|k| start + way * (f64::from(k) * 0.05))
        .find(|p| wanted(vein.closeness(*p)))
        .expect("the line crosses veins and the rock between them")
}

/// Returns two ground colours far apart, so that no mineral is close to both.
fn grounds() -> [[f32; 2]; 2] {
    [srgb(1.0, 0.0, 1.0), srgb(0.1, 0.9, 0.1)].map(colormap::uv)
}

/// A crater a metre deep over the middle of a vein takes the mix the dug walls take: the share of the
/// vein there of the colour of its mineral, laid over the soil shade of the crater.
#[test]
fn a_crater_over_a_vein_takes_its_tint() {
    let (vein, barren) = fields();
    let heart = found(&vein, |near| near >= 0.75);
    let (mineral, share) = vein.tint(heart, 1.0).expect("a vein under the soil");
    let mut differs = false;
    for ground in grounds() {
        let shade = crater(ground, 1.0, &barren, || heart);
        let got = crater(ground, 1.0, &vein, || heart);
        let wanted = veined(colormap::colour(shade), mineral.linear(), share);
        assert_eq!(got, wanted);
        assert_ne!(shade, ground, "the crater has no soil shade");
        differs |= got != shade;
    }
    assert!(differs, "the vein does not show on the crater floor");
}

/// A crater that stays in the soil, or one over the rock between the veins, keeps the soil shade, and
/// ground no crater touched keeps its colour without the vein field being read.
#[test]
fn a_crater_off_a_vein_or_in_the_soil_keeps_the_ground_colour() {
    let (vein, barren) = fields();
    let heart = found(&vein, |near| near >= 0.75);
    let rock = found(&vein, |near| near <= 0.0);
    for ground in grounds() {
        let shallow = SOIL_DEPTH - 0.01;
        assert_eq!(
            crater(ground, shallow, &vein, || heart),
            crater(ground, shallow, &barren, || heart)
        );
        assert_eq!(
            crater(ground, 2.0, &vein, || rock),
            crater(ground, 2.0, &barren, || rock)
        );
        assert_eq!(crater(ground, 0.0, &vein, || unreachable!()), ground);
    }
}

/// Returns the position and the colour lookup of every corner of `mesh`.
fn corners(mesh: &Mesh) -> (Vec<[f32; 3]>, Vec<[f32; 2]>) {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    let uvs = mesh.attribute(Mesh::ATTRIBUTE_UV_0);
    match (at, uvs) {
        (
            Some(VertexAttributeValues::Float32x3(at)),
            Some(VertexAttributeValues::Float32x2(uvs)),
        ) => (at.clone(), uvs.clone()),
        _ => (Vec::new(), Vec::new()),
    }
}

/// Returns how many triangles of `shown`, the tinted copy of the dug mesh `plain`, show a vein and how
/// many no crater touched, given the depth `dug` at a corner. Checks that an untouched triangle keeps
/// its colour and that a vein shows only where the crater went through the soil.
fn tally(plain: &Mesh, shown: &Mesh, dug: &dyn Fn(&[f32; 3]) -> f32) -> (usize, usize) {
    let (_, barren) = fields();
    let ((places, before), (_, after)) = (corners(plain), corners(shown));
    let (mut veins, mut kept) = (0, 0);
    for (k, at) in places.chunks(3).enumerate() {
        let (was, is) = (&before[k * 3..k * 3 + 3], &after[k * 3..k * 3 + 3]);
        let peak = at.iter().map(dug).fold(0.0, f32::max);
        if peak <= 0.04 {
            assert_eq!(is, was, "an undug triangle changed colour");
            kept += 1;
        } else if is[0] != crater(was[0], peak, &barren, || DVec3::ZERO) {
            assert!(peak >= SOIL_DEPTH, "a vein shows in the soil");
            veins += 1;
        }
    }
    (veins, kept)
}

/// A wide crater two metres deep pressed into a chunk shows the veins under it on its floor, none on
/// its shallow rim, and leaves the ground around it as it was.
#[test]
fn a_dug_chunk_shows_the_veins_under_its_crater() {
    let universe = Universe::new(19);
    let planet = universe.home();
    let globe = Arc::new(Globe::of(&universe.planet(planet)));
    let terrain = Terrain::on(globe.clone(), globe.face_chart(Face::PosY));
    let span = Span::leaf(&terrain, IVec2::ZERO, GRID_POINTS - 1);
    let mut digs = Digs::default();
    digs.push(DigStamp {
        planet,
        dir: span.dir(16, 16).to_array(),
        radius: 20.0,
        depth: 2.0,
    });
    let mut heights = chunk_heights(&terrain, IVec2::ZERO, 1);
    assert!(digs.apply_to_grid(&terrain, IVec2::ZERO, planet, &mut heights));
    let plain = chunk_mesh(&terrain, IVec2::ZERO, &heights, Lod::Near);
    let mut shown = plain.clone();
    let frame = Frame::at(&terrain, span.center());
    digs.tint_mesh(&mut shown, planet, &frame, &globe);
    let dug = |p: &[f32; 3]| {
        let world = frame.origin + frame.rot * Vec3::from(*p).as_dvec3();
        digs.depth_at(planet, world.normalize(), globe.radius())
    };
    let (veins, kept) = tally(&plain, &shown, &dug);
    assert!(veins > 0, "no vein shows on the crater floor");
    assert!(kept > 0, "the crater covers the whole chunk");
}
