//! Tests that the props of the surface rest on the ground drawn under them: the feet of each solid prop
//! on dry land, on slopes too, stand within 2 cm of the finest mesh, read at every foot point of its mesh.
//! Only a prop already sunk as deep as a standing prop may sink is let hang, at the brink of a drop.

use super::relief::Relief;
use super::tune::SINK;
use super::zones::tiles;
use super::*;
use crate::world::propmesh::{BIG, PARTS, feet};

/// Metres a foot may hang over the ground under it.
const FLOAT: f32 = 0.02;

/// Metres over the lowest point of a mesh, at unit scale, a point still counts as a foot.
const LOW: f32 = 0.02;

/// Returns how far the foot of `p` that hangs the most stands over the ground of `relief`, or nothing
/// for a small prop drawn without a mesh of its own or one whose feet leave the chunk.
fn hang(relief: &Relief, coord: IVec2, p: &Placement) -> Option<f32> {
    let kind = p.plant as usize;
    if kind >= BIG && !PARTS.contains(&kind) {
        return None;
    }
    let (origin, turn) = Rig::PLAIN.pose(p);
    let centre = chunk_center(coord);
    let points: Vec<Vec3> = feet(kind, p.variant, LOW)
        .into_iter()
        .map(|f| origin + turn * (f * p.scale))
        .collect();
    if !points.iter().all(|at| relief.holds(centre + at.xz())) {
        return None;
    }
    let gap = |at: &Vec3| at.y - relief.at(centre + at.xz()).0;
    points.iter().map(gap).reduce(f32::max)
}

/// On a 3,000 m and a 40,000 m globe no foot of a solid prop on dry land hangs more than [`FLOAT`] over
/// the finest ground mesh, unless the prop already sinks the most a standing prop may: [`SINK`] times its
/// scale up to 1, on ground that falls away faster than that under its feet.
#[test]
fn props_rest_on_the_ground() {
    let mut seen = 0;
    for (_, tile) in tiles(15, 3) {
        let heights = chunk_heights(&tile.terrain, tile.coord, 1);
        let relief = Relief::new(tile.coord, &heights);
        let props = scatter_over(&tile.terrain, tile.coord, &heights).props;
        for p in props.iter().filter(|p| p.pos.y > 0.0) {
            let Some(most) = hang(&relief, tile.coord, p) else {
                continue;
            };
            let floor = relief.at(chunk_center(tile.coord) + p.pos.xz()).0;
            let held = p.pos.y <= floor - SINK * p.scale.min(1.0) + 1e-3;
            assert!(
                most <= FLOAT || held,
                "{:?} at {} hangs {most} m",
                p.plant,
                p.pos
            );
            seen += 1;
        }
    }
    assert!(seen > 100, "only {seen} props checked");
}
