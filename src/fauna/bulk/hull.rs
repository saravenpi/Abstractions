//! The shape of the body of a giant as it is drawn: for each part, the points of the drawn body it
//! carries, in its own frame, and the convex pieces that wrap them along the part, which are the
//! collider the robot meets. The box
//! of a part's plain shape it replaced stood out of the hide at its corners and missed the hide
//! where the hide swells over a joint.

use avian3d::prelude::*;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

/// Adds each point of the skinned hide `mesh`, grown in the body frame at rest, to the points of
/// the part it follows most, turned into the frame of that part by its inverse bind pose of
/// `binds`. A mesh with no joints adds nothing.
pub fn skinned(points: &mut [Vec<Vec3>], mesh: &Mesh, binds: &[Mat4]) {
    let (Some(VertexAttributeValues::Float32x3(at)), Some(VertexAttributeValues::Uint16x4(joints))) = (
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
    ) else {
        return;
    };
    for (point, joint) in at.iter().zip(joints) {
        let part = usize::from(joint[0]);
        if let (Some(bind), Some(kept)) = (binds.get(part), points.get_mut(part)) {
            kept.push(bind.transform_point3(Vec3::from_array(*point)));
        }
    }
}

/// Adds the points of the rigid `mesh` of a part, drawn in the frame of that part, to `points`.
pub fn rigid(points: &mut Vec<Vec3>, mesh: &Mesh) {
    if let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        points.extend(at.iter().map(|point| Vec3::from_array(*point)));
    }
}

/// Metres along its longest side one convex piece of the collider of a part spans at most: a body
/// that sags between its shoulders and its hips, or swells over the roots of its legs, is cut into
/// pieces this long, so no single hull bridges the dip over a metre of air.
const PIECE: f32 = 1.0;

/// Most convex pieces the collider of one part is cut into.
const PIECES: usize = 8;

/// Returns the collider of a part whose drawn body has `points` in its frame: the convex hulls of
/// runs of them along its longest side, each at most about [`PIECE`] long, so the collider follows
/// a body that is not convex. Nothing for fewer than four points or points that span no volume.
pub fn hull(points: &[Vec3]) -> Option<Collider> {
    if points.len() < 4 {
        return None;
    }
    let (low, high) = points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(low, high), point| {
            (low.min(*point), high.max(*point))
        });
    let span = high - low;
    let axis = match (span.x >= span.y.max(span.z), span.y >= span.z) {
        (true, _) => Vec3::X,
        (false, true) => Vec3::Y,
        (false, false) => Vec3::Z,
    };
    let pieces = ((span.max_element() / PIECE).ceil() as usize).clamp(1, PIECES);
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a.dot(axis).total_cmp(&b.dot(axis)));
    let mut shapes = slabs(&sorted, pieces);
    match shapes.len() {
        0 | 1 => shapes.pop(),
        _ => {
            let placed = shapes
                .into_iter()
                .map(|shape| (Vec3::ZERO, Quat::IDENTITY, shape));
            Some(Collider::compound(placed.collect()))
        }
    }
}

/// Cuts `sorted`, points in order along the longest side of a part, into `pieces` runs of as many
/// points, each reaching a quarter of a run into the next so neighbours overlap, and returns the
/// convex hull of each. Every point lies in at least one of them.
fn slabs(sorted: &[Vec3], pieces: usize) -> Vec<Collider> {
    let step = sorted.len().div_ceil(pieces).max(4);
    let lap = step / 4;
    let mut shapes = Vec::with_capacity(pieces);
    let mut start = 0;
    while start < sorted.len() {
        let (shape, end) = slab(sorted, start, step + lap);
        shapes.extend(shape);
        if end == sorted.len() {
            break;
        }
        start = end - lap;
    }
    shapes
}

/// Returns the convex hull of the run of `sorted` from `start`, `length` points long and grown by
/// as much again while it is too flat to hold a volume, and where the run ends. A last run still
/// too flat reaches back one run.
fn slab(sorted: &[Vec3], start: usize, length: usize) -> (Option<Collider>, usize) {
    let mut end = start;
    loop {
        end = (end + length).min(sorted.len());
        let shape = convex(&sorted[start..end]);
        if shape.is_some() || end == sorted.len() {
            let back = start.saturating_sub(length);
            return (shape.or_else(|| convex(&sorted[back..end])), end);
        }
    }
}

/// Returns the convex hull of `points`, nothing for fewer than four or for points that span no
/// volume.
fn convex(points: &[Vec3]) -> Option<Collider> {
    (points.len() >= 4)
        .then(|| Collider::convex_hull(points))
        .flatten()
}
