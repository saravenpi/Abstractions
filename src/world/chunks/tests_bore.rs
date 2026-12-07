//! Tests of what is drawn in the bore of a cave: a ray cast from the middle of a tunnel meets no drawn
//! cave or ground triangle before it meets a collider, so no wall shows that the robot walks through.

use avian3d::prelude::*;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::build::ground;
use super::work::built_level;
use crate::world::caves::plan::portal_in_cell;
use crate::world::caves::{CavePlan, SpineNode, build_cave};
use crate::world::mesh::{Frame, Lod, chunk_heights, chunk_mesh};
use crate::world::{CHUNK_SIZE, Terrain};

/// The worlds the test reads, by seed.
const SEEDS: [u64; 3] = [42, 7, 1234];

/// Caves read on each world.
const CAVES: usize = 3;

/// Metres a drawn triangle may lie before the first collider along a ray.
const TOLERANCE: f32 = 0.01;

/// Metres a ray is cast: past the next ring of a tunnel, short of the chunks around the one of the
/// mouth, whose coarser ground a ray out of the hole would meet before the finer collider.
const LOOK: f32 = 8.0;

/// Rings from the robot each level of the ground is drawn at, see
/// [`Rings::DEFAULT`](crate::world::mesh::Rings::DEFAULT).
const LEVELS: [(Lod, i32); 3] = [(Lod::Near, 0), (Lod::Mid, 2), (Lod::Far, 4)];

/// A shape in the frame of the cave: a collider, or a drawn mesh made one, and where it lies.
type Placed = (Collider, Vec3, Quat);

/// Returns the triangles of `mesh` as a collider, for its rays.
fn solid(mesh: &Mesh) -> Collider {
    let Some(VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("missing positions");
    };
    let order: Vec<u32> = match mesh.indices() {
        Some(indices) => indices.iter().map(|k| k as u32).collect(),
        None => (0..pos.len() as u32).collect(),
    };
    let tris = order.as_chunks::<3>().0.to_vec();
    Collider::trimesh(pos.iter().map(|p| Vec3::from(*p)).collect(), tris)
}

/// Returns where the frame of chunk `coord` of `terrain` lies in `cave`, the frame of a cave.
fn pose(terrain: &Terrain, coord: IVec2, cave: &Frame) -> (Vec3, Quat) {
    let chunk = Frame::at(terrain, (coord.as_vec2() + Vec2::splat(0.5)) * CHUNK_SIZE);
    (
        cave.local(chunk.origin),
        (cave.rot.inverse() * chunk.rot).as_quat(),
    )
}

/// Returns the chunks of `terrain` the cave of `plan`, in `cave`, lies under.
fn under(terrain: &Terrain, plan: &CavePlan, cave: &Frame) -> Vec<IVec2> {
    let mut out: Vec<IVec2> = spines(plan)
        .iter()
        .flatten()
        .map(|node| terrain.locate(cave.origin + cave.rot * node.pos.as_dvec3()))
        .map(|p| (Vec2::new(p.x, p.z) / CHUNK_SIZE).floor().as_ivec2())
        .flat_map(|c| (-1..=1).flat_map(move |x| (-1..=1).map(move |z| c + IVec2::new(x, z))))
        .collect();
    out.sort_by_key(|c| (c.x, c.y));
    out.dedup();
    out
}

/// Returns the spines of `plan`: its main tube and each alcove.
fn spines(plan: &CavePlan) -> Vec<Vec<SpineNode>> {
    let alcoves = plan.alcoves.iter().map(|alcove| alcove.spine.clone());
    std::iter::once(plan.main_spine.clone())
        .chain(alcoves)
        .collect()
}

/// Returns the rays cast from the middle of the tubes of `plan`: from every node and halfway to the
/// next, along the tube both ways, up, up to either side and to either side.
fn rays(plan: &CavePlan) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    for spine in spines(plan) {
        for pair in spine.windows(2) {
            let (a, b) = (pair[0].pos, pair[1].pos);
            let along = (b - a).normalize_or_zero();
            let side = along.cross(Vec3::Y).normalize_or_zero();
            let ways = [
                along,
                -along,
                Vec3::Y,
                Vec3::Y + side,
                Vec3::Y - side,
                side,
                -side,
            ];
            for from in [a, (a + b) * 0.5] {
                out.extend(ways.map(|way| (from, way.normalize_or_zero())));
            }
        }
    }
    out.retain(|(_, way)| *way != Vec3::ZERO);
    out
}

/// Returns the metres along the ray `(from, way)` to the first of `shapes` it meets, if any within
/// [`LOOK`].
fn first(shapes: &[Placed], (from, way): (Vec3, Vec3)) -> Option<f32> {
    let hit = |(shape, at, turn): &Placed| shape.cast_ray(*at, *turn, from, way, LOOK, false);
    shapes
        .iter()
        .filter_map(hit)
        .map(|(toi, _)| toi)
        .reduce(f32::min)
}

/// Asserts that no ray from the middle of a tube of the cave of `plan` in `terrain` meets a drawn
/// triangle of its shell, or of the ground of the chunks over it drawn at `lod` as from `rank` rings
/// away, before a collider.
fn clear(terrain: &Terrain, plan: &CavePlan, (lod, rank): (Lod, i32), built: &[Placed]) {
    let cave = Frame::at(terrain, plan.entry_xz);
    let (mut drawn, mut solids) = (built[..1].to_vec(), built[1..].to_vec());
    for coord in under(terrain, plan, &cave) {
        let (at, turn) = pose(terrain, coord, &cave);
        let level = built_level(terrain, coord, (lod, rank));
        let mesh = chunk_mesh(
            terrain,
            coord,
            &chunk_heights(terrain, coord, level.stride()),
            level,
        );
        drawn.push((solid(&mesh), at, turn));
        solids.push((
            ground(terrain, coord, &chunk_heights(terrain, coord, 1), 0),
            at,
            turn,
        ));
    }
    for ray in rays(plan) {
        let (seen, felt) = (first(&drawn, ray), first(&solids, ray));
        let wall = seen.is_some_and(|d| felt.is_none_or(|c| d < c - TOLERANCE));
        assert!(
            !wall,
            "{lod:?} drawn at {seen:?} m, collider at {felt:?} m, ray {ray:?} of {:?}",
            plan.id
        );
    }
}

/// No drawn cave or ground triangle stands in the bore of a cave with no collider on it: along rays
/// from the middle of every tube, at every level the ground over it is drawn at, the first drawn
/// triangle is never nearer than the first collider, on every world tried.
#[test]
fn nothing_drawn_in_a_bore_lacks_a_collider() {
    for seed in SEEDS {
        let terrain = Terrain::new(seed);
        let cells = (-8..=8).flat_map(|x| (-8..=8).map(move |z| IVec2::new(x, z)));
        let portals = cells
            .filter_map(|cell| portal_in_cell(&terrain, cell))
            .take(CAVES);
        for portal in portals {
            let built = build_cave(&terrain, portal);
            let pieces = [
                (solid(&built.shell), Vec3::ZERO, Quat::IDENTITY),
                (built.collider.clone(), Vec3::ZERO, Quat::IDENTITY),
            ];
            for level in LEVELS {
                clear(&terrain, &built.plan, level, &pieces);
            }
        }
    }
}
