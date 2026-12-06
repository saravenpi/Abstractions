//! The shape of the body of a giant as it is drawn: for each part, the points of the drawn body it
//! carries, in its own frame, and their convex hull, which is the collider the robot meets. The box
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

/// Returns the collider of a part whose drawn body has `points` in its frame: their convex hull,
/// nothing for fewer than four points or for points that span no volume.
pub fn hull(points: &[Vec3]) -> Option<Collider> {
    (points.len() >= 4)
        .then(|| Collider::convex_hull(points))
        .flatten()
}
