//! Relief tests: each texel of a map carries the normal of the height function at its middle, read
//! from the corners the world draws its vertices on, so the ball the sky draws catches the light on
//! its slopes as the ground does, a hollow sees less of the sky, and the flat sea leans nowhere.

use std::sync::Arc;

use bevy::math::DVec3;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::relief::{grain, normal};
use super::tune::{HOLLOW_GAIN, READ_CELLS, READ_LEVEL, SEA_DROP};
use super::{Map, NODE_CELLS, SIDES, face};
use crate::universe::{PlanetClass, PlanetRecord};
use crate::world::SEA_LEVEL;
use crate::world::Terrain;
use crate::world::globe::Grain;
use crate::world::globe::{ChunkId, Face, Globe};
use crate::world::mesh::{Frame, fill_node};
use crate::world::sea::Liquid;
use crate::world::shapes::FlatMesh;

/// Returns a 6 km globe of `class` whose sea covers the `ocean` share of it.
fn globe(class: PlanetClass, ocean: f64) -> Arc<Globe> {
    let record = PlanetRecord {
        class,
        ocean,
        ..PlanetRecord::TEMPERATE
    };
    Arc::new(Globe::new(7, 6000.0, 9.8).with_record(record))
}

/// Returns the mean lean of the facets of the coarse node `id` the world draws, each counted by
/// its footprint, its area seen from straight above: its normal less the direction up at its middle,
/// none for a facet whose middle lies under sea level, which the world draws under the level sea.
/// A texel of the map is an even footprint of the ground, so a steep facet counts for no more ground
/// than it covers.
fn node_tilt(globe: &Arc<Globe>, id: ChunkId) -> Vec3 {
    let terrain = Terrain::on(globe.clone(), globe.face_chart(id.face));
    let mut mesh = FlatMesh::default();
    fill_node(&mut mesh, &terrain, (id, NODE_CELLS), &Frame::PLANET, false);
    let mesh = mesh.into_mesh();
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec3::ZERO;
    };
    let sea = Liquid::of(globe).shown;
    let radius = globe.radius() as f32;
    let (mut sum, mut total) = (Vec3::ZERO, 0.0);
    for corners in points.as_chunks::<3>().0 {
        let [a, b, c] = corners.map(Vec3::from);
        let (normal, up) = ((b - a).cross(c - a), (a + b + c).normalize());
        let footprint = normal.dot(up).max(0.0);
        let drowned = sea && ((a + b + c) / 3.0).length() < radius;
        let lean = [normal.normalize_or_zero() - up, Vec3::ZERO][usize::from(drowned)];
        sum += lean * footprint;
        total += footprint;
    }
    sum / total
}

/// Returns the mean tilt of the block of `map` that node `(x, y)` of `nodes` a side covers.
fn block_tilt(map: &Map, nodes: usize, (x, y): (usize, usize)) -> Vec3 {
    let cells = map.side / nodes;
    let rows = (y * cells..(y + 1) * cells)
        .flat_map(|j| (x * cells..(x + 1) * cells).map(move |i| (i, j)));
    let sum: Vec3 = rows
        .map(|(i, j)| map.tilts[j * map.side + i].truncate())
        .sum();
    sum / (cells * cells) as f32
}

/// Each block of the map leans as the coarse node of the world it stands for, whose vertices stand
/// on the same corners over the same flat sea, to within 0.01, on every solid class.
#[test]
fn the_map_leans_as_the_near_nodes() {
    let drop = format!("const SEA_DROP: f32 = {SEA_DROP:?};");
    assert!(
        include_str!("../../mesh/style.rs").contains(&drop),
        "{drop}"
    );
    for read in [
        format!("pub const READ_LEVEL: u8 = {READ_LEVEL};"),
        format!("pub const READ_CELLS: usize = {READ_CELLS};"),
    ] {
        assert!(include_str!("../../mesh/tune.rs").contains(&read), "{read}");
    }
    let solid = |class: &PlanetClass| *class != PlanetClass::GasGiant;
    for class in PlanetClass::ALL.into_iter().filter(solid) {
        let globe = globe(class, 0.5);
        let map = face(&globe, Face::PosZ, SIDES[1]);
        let nodes = SIDES[1] / NODE_CELLS;
        for (x, y) in [(0, 0), (3, 0), (0, 3), (1, 2), (3, 3)] {
            let id = ChunkId {
                face: Face::PosZ,
                level: 2,
                x: x as u32,
                y: y as u32,
            };
            let (near, far) = (node_tilt(&globe, id), block_tilt(&map, nodes, (x, y)));
            let off = (near - far).abs().max_element();
            assert!(off < 0.01, "{class:?} node {x} {y}: off by {off}");
        }
    }
}

/// On a world of land and sea some land texels lean by more than a degree, every texel that is all
/// sea lies level and sees all the sky, some land sits in a hollow, and no tilt is larger than a
/// unit vector.
#[test]
fn the_land_leans_and_the_sea_lies_level() {
    let globe = globe(PlanetClass::Island, 0.6);
    let map = face(&globe, Face::PosY, SIDES[1]);
    let pairs = map.texels.iter().zip(&map.tilts);
    let (mut wet, mut steep, mut hollow) = (0, 0, 0);
    for (texel, tilt) in pairs {
        let lean = tilt.truncate().length();
        let open = (1.0 - HOLLOW_GAIN..=1.0).contains(&tilt.w);
        assert!(
            lean.is_finite() && lean < std::f32::consts::SQRT_2 && open,
            "{tilt}"
        );
        if texel.w >= 1.0 {
            wet += 1;
            assert!(
                lean < 5.0e-3 && tilt.w == 1.0,
                "a sea texel leans by {lean}: {tilt}"
            );
        }
        steep += usize::from(texel.w <= 0.0 && lean > 0.0175);
        hollow += usize::from(tilt.w < 1.0);
    }
    assert!(
        wet > 0 && steep > 0 && hollow > 0,
        "{wet} sea, {steep} steep, {hollow} hollow"
    );
}

/// Returns the point of the ground of `globe` at face coordinates `(u, v)` of `at`, read at `grain`,
/// no lower than the flat sea of the coarse nodes.
fn ground(globe: &Globe, at: Face, (u, v): (f64, f64), grain: Grain) -> DVec3 {
    let dir = at.dir(u, v);
    let height = globe.height_seen(dir, grain);
    dir * (globe.radius() + f64::from(height.max(SEA_LEVEL - SEA_DROP)))
}

/// The tilt of a texel is the normal of the height function at its middle less the way up there: the
/// cross product of the two diagonals of the ground at its corners, worked out here on its own, times
/// the land share of the texel, since the sea over its sea share lies level.
#[test]
fn a_texel_leans_as_the_height_function_at_its_middle() {
    let globe = globe(PlanetClass::Island, 0.3);
    let side = SIDES[0];
    let map = face(&globe, Face::NegX, side);
    let read = grain(&globe, side);
    let at = |k: usize| 2.0 * k as f64 / side as f64 - 1.0;
    for (i, j) in [(0, 0), (5, 9), (31, 32), (40, 7), (63, 63), (12, 50)] {
        let corner = |a: usize, b: usize| ground(&globe, Face::NegX, (at(i + a), at(j + b)), read);
        let across = (corner(0, 1) - corner(1, 0)).cross(corner(1, 1) - corner(0, 0));
        let middle = |k: usize| (2.0 * k as f64 + 1.0) / side as f64 - 1.0;
        let up = Face::NegX.dir(middle(i), middle(j));
        let land = 1.0 - f64::from(map.texels[j * side + i].w.clamp(0.0, 1.0));
        let baked = map.tilts[j * side + i].truncate().as_dvec3();
        let off = (baked - (across.normalize() - up) * land).length();
        assert!(off < 1.0e-5, "texel {i} {j}: off by {off}");
    }
}

/// The normal of a flat cell is the normal of its plane, turned away from the centre, whatever the
/// cell is skewed by, and a cell bent along one diagonal takes the mean of its two halves.
#[test]
fn a_plane_gives_its_own_normal() {
    let low = DVec3::new(0.0, 10.0, 0.0);
    let (u, v) = (DVec3::new(2.0, 0.5, 0.0), DVec3::new(0.3, -0.2, 3.0));
    let flat = normal([low, low + u, low + v, low + u + v]);
    assert!((flat - v.cross(u).normalize()).length() < 1.0e-12, "{flat}");
    assert!(flat.y > 0.0, "{flat}");
    let level = normal([DVec3::ZERO, DVec3::X, DVec3::Z, DVec3::new(1.0, 0.0, 1.0)]);
    assert!((level - DVec3::Y).length() < 1.0e-12, "{level}");
    let bent = normal([DVec3::ZERO, DVec3::X, DVec3::Z, DVec3::new(1.0, 0.4, 1.0)]);
    assert!(bent.y > 0.9 && bent.x < 0.0 && bent.z < 0.0, "{bent}");
    assert!((bent.x - bent.z).abs() < 1.0e-12, "{bent}");
}
