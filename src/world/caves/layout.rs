//! The layout of one cave from its portal: the first ring past the mouth, the walkable tunnel with its
//! rooms, the chamber and the side alcoves in the [`Shape`] of its kind, all kept under the ground that
//! is really over them and above the sea.

use bevy::prelude::*;

use super::alcove::alcoves;
use super::kind::Mouth;
use super::plan::{CavePlan, CavePortal, SpineNode};
use super::shape::Shape;
use super::tune::DRY;
use crate::universe::hash::{Rng, child};
use crate::world::{SEA_LEVEL, Terrain};

/// Tangent of the maximum walkable tunnel slope (25 degrees, strictly under 26 degrees).
const MAX_SLOPE_TAN: f32 = 0.4663;

/// Minimum clearance in metres between cave ceiling and surface past the first ring.
const CEILING_CLEARANCE: f32 = 2.6;

/// Metres of rock kept between the roof of the first ring of a tunnel and the ground over it.
const BROW: f32 = 0.6;

/// Smallest half-height in metres of a tunnel ring: under it the robot no longer stands up inside.
const LOW_ROOF: f32 = 1.8;

/// Depth of the walkable floor under the centre of a ring, as a share of its half-height.
pub(super) const FLOOR: f32 = 0.42;

/// Tangent of the slope of the ramp from the back of the hole down to the first ring (about 24 degrees).
const MOUTH_SLOPE: f32 = 0.45;

/// Picks the yaw of the tunnel of `portal` that keeps the most ground over it: into the hill for a
/// mouth in a slope, a cliff or an arch, among the way up and the two eighths of a turn beside it; any
/// of eight ways for a sinkhole in flat ground. An arch heading across or down its slope laid its first
/// ring under the low ground ahead, far under the rim behind, and its ramp fell steeper than one in one.
pub(super) fn best_yaw(view: &Terrain, portal: &CavePortal) -> f32 {
    let entry = portal.entry_xz;
    let (base, ways) = match portal.mouth {
        Mouth::Cliff | Mouth::Arch => (portal.uphill - std::f32::consts::FRAC_PI_4, 3),
        Mouth::Sinkhole => (
            Rng::new(child(portal.seed, 0xD12)).unit() as f32 * std::f32::consts::TAU,
            8,
        ),
    };
    let mut best = (f32::NEG_INFINITY, base);
    for k in 0..ways {
        let yaw = base + k as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(yaw.cos(), yaw.sin());
        let min_h = [16.0_f32, 34.0, 54.0, 76.0]
            .into_iter()
            .map(|d| view.height(entry.x + dir.x * d, entry.y + dir.y * d))
            .fold(f32::INFINITY, f32::min);
        if min_h > best.0 {
            best = (min_h, yaw);
        }
    }
    best.1
}

/// Returns the first ring of the tunnel of `portal`, just past the hole along `yaw`: its roof stays
/// [`BROW`] metres under the lowest ground over it, and its floor is as deep as a ramp of
/// [`MOUTH_SLOPE`] from the back of the hole reaches.
pub(super) fn first_node(view: &Terrain, portal: &CavePortal, yaw: f32) -> SpineNode {
    let (hole, dir) = (portal.hole(), Vec2::new(yaw.cos(), yaw.sin()));
    let (ahead, rx) = (hole + 0.6, portal.entry_radius * 0.9);
    let ry = ((MOUTH_SLOPE * (2.0 * hole - 0.6) - 0.2) / 1.68).clamp(2.4, 3.4);
    let surf = [-0.4, 0.2, 0.8]
        .into_iter()
        .flat_map(|along| [-1.0, 0.0, 1.0].map(|side| (along, side)))
        .map(|(along, side)| {
            let at = portal.entry_xz + dir * (ahead + along * ry) + dir.perp() * (side * rx);
            view.height(at.x, at.y)
        })
        .fold(f32::INFINITY, f32::min);
    SpineNode {
        pos: Vec3::new(dir.x * ahead, surf - BROW - 1.25 * ry, dir.y * ahead),
        rx,
        ry,
    }
}

/// Metres past the side of a ring at which the ground over it is read too, so a wall never breaks out of a
/// hillside beside the tunnel.
const FLANK: f32 = 1.0;

/// Ways round a ring at which the ground over it is read, at its half-width and [`FLANK`] past it.
const AROUND: usize = 8;

/// Returns the lowest ground of `view` over a ring of half-width `rx` centred at `at` in the cave frame of
/// the mouth at `entry`: under its middle and round it, whichever way the tunnel turns there.
fn ground_over(view: &Terrain, entry: Vec2, at: Vec2, rx: f32) -> f32 {
    let ways =
        (0..AROUND).map(|k| Vec2::from_angle(std::f32::consts::TAU * k as f32 / AROUND as f32));
    let offs = ways.flat_map(|way| [way * rx, way * (rx + FLANK)]);
    std::iter::once(Vec2::ZERO)
        .chain(offs)
        .map(|off| view.height(entry.x + at.x + off.x, entry.y + at.y + off.y))
        .fold(f32::INFINITY, f32::min)
}

/// Advances one walkable spine node with slope clamped under 25 degrees and ceiling under surface.
pub(super) fn step_node(
    view: &Terrain,
    prev: SpineNode,
    entry: Vec2,
    (yaw, horiz, rx, ry): (f32, f32, f32, f32),
    drop_tan: f32,
) -> SpineNode {
    let (nx, nz) = (
        prev.pos.x + yaw.cos() * horiz,
        prev.pos.z + yaw.sin() * horiz,
    );
    let max_drop = horiz * MAX_SLOPE_TAN;
    let surf = ground_over(view, entry, Vec2::new(nx, nz), rx);
    let desired = prev.pos.y - horiz * drop_tan;
    let ny = desired
        .min(surf - CEILING_CLEARANCE - ry)
        .clamp(prev.pos.y - max_drop, prev.pos.y + max_drop * 0.25)
        .max(SEA_LEVEL + DRY + FLOOR * ry);
    SpineNode {
        pos: Vec3::new(nx, ny, nz),
        rx,
        ry: ry.min((surf - CEILING_CLEARANCE - ny).max(0.8)),
    }
}

/// Extends `spine` from the mouth through the tunnel of `shape`, turning `yaw` as it goes, until the
/// ground over it grows too thin, from the first ring after the mouth on: a ring squashed under thin
/// ground is never kept. Returns the last yaw.
pub(super) fn tunnel(
    view: &Terrain,
    portal: &CavePortal,
    shape: &Shape,
    spine: &mut Vec<SpineNode>,
) -> f32 {
    let mut rng = Rng::new(child(portal.seed, 0x51A));
    let mut yaw = best_yaw(view, portal);
    spine.push(first_node(view, portal, yaw));
    for k in 1..=shape.steps {
        yaw += (k as f32 * 0.7 + rng.unit() as f32).sin() * shape.wiggle;
        let (wide, tall) = shape.room_at(k);
        let rx = portal.entry_radius * shape.wide * (0.88 + rng.unit() as f32 * 0.24);
        let ry = (rx * shape.tall).clamp(shape.height.0, shape.height.1) * tall;
        let rx = rx * wide;
        let slope = if k <= 3 {
            shape.drop + 0.08
        } else {
            shape.drop
        };
        let next = step_node(
            view,
            spine[k - 1],
            portal.entry_xz,
            (yaw, shape.stride, rx, ry),
            slope,
        );
        if thin(view, portal, next) {
            break;
        }
        spine.push(next);
    }
    yaw
}

/// Returns true when the ground over `node` is too thin for it: its roof had to come down under
/// [`LOW_ROOF`], or still breaks into the ceiling clearance under the ground over its width.
pub(super) fn thin(view: &Terrain, portal: &CavePortal, node: SpineNode) -> bool {
    let at = Vec2::new(node.pos.x, node.pos.z);
    let surf = ground_over(view, portal.entry_xz, at, node.rx);
    node.ry < LOW_ROOF || node.pos.y + node.ry > surf - CEILING_CLEARANCE + 0.05
}

/// Extends `spine` with the chamber of `shape`, swelling and closing again along `yaw`, and returns
/// the half-width it was meant to reach: a chamber cut short under thin ground never reaches it.
pub(super) fn chamber(
    view: &Terrain,
    portal: &CavePortal,
    shape: &Shape,
    (yaw, spine): (f32, &mut Vec<SpineNode>),
) -> f32 {
    let mut rng = Rng::new(child(portal.seed, 0xC4A));
    let ch_rx = shape.chamber.0 + rng.unit() as f32 * shape.chamber.1;
    let ch_ry = shape.vault.0 + rng.unit() as f32 * shape.vault.1;
    for k in 1..=6 {
        let swell = (k as f32 / 6.0 * std::f32::consts::PI).sin().max(0.28);
        let size = (
            (ch_rx * swell).max(shape.chamber.0.min(3.2)),
            (ch_ry * swell).max(2.6),
        );
        let prev = *spine.last().expect("a spine starts at the mouth");
        let next = step_node(
            view,
            prev,
            portal.entry_xz,
            (yaw, 5.2, size.0, size.1),
            0.08,
        );
        if thin(view, portal, next) {
            break;
        }
        spine.push(next);
    }
    ch_rx
}

/// Builds the full walkable tunnel, chamber and alcoves for `portal`, in the shape of its kind.
///
/// The cave is laid out in the metric view around its entrance, whose offsets are the metres of the
/// cave frame, so the ground it keeps clear of is the ground really over it anywhere on a cube face.
/// The chamber centres on the third node from the end, never on the first ring: the ramp from the
/// hole climbs behind that ring, so a short cave had half its chamber on the slope under the hole.
pub fn build_plan(terrain: &Terrain, portal: CavePortal) -> CavePlan {
    let terrain = &terrain.around(portal.entry_xz.x, portal.entry_xz.y);
    let shape = Shape::of(portal.kind);
    let mut spine = Vec::with_capacity(shape.steps + 7);
    let yaw = tunnel(terrain, &portal, &shape, &mut spine);
    let ch_rx = chamber(terrain, &portal, &shape, (yaw, &mut spine));
    let last = spine.len() - 1;
    let mid = spine[last.saturating_sub(2).max(last.min(1))];
    let alcoves = alcoves(terrain, &portal, &shape, &spine);
    CavePlan {
        id: portal.id,
        seed: portal.seed,
        biome: portal.biome,
        kind: portal.kind,
        mouth: portal.mouth,
        entry_xz: portal.entry_xz,
        entry_y: portal.entry_y,
        entry_radius: portal.entry_radius,
        main_spine: spine,
        alcoves,
        chamber_center: mid.pos,
        chamber_floor_y: mid.pos.y - mid.ry * FLOOR,
        chamber_ceiling_y: mid.pos.y + mid.ry * 0.92,
        chamber_radius: (ch_rx * 0.85).min(mid.rx),
    }
}
