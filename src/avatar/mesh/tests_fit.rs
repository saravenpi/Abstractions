//! Tests of what the game reads from the body: its triangle budgets, the eye behind the visor,
//! the grip in the hand and the soles on the ground.

use bevy::prelude::*;

use bevy::mesh::VertexAttributeValues;

use super::{EXTRA_TRIANGLES, build, fabric, glow, lens, visor};
use crate::avatar::rig::Seg;
use crate::avatar::tune::{ANKLE_RISE, BOOT};
use crate::skin::Detail;
use crate::skin::rig::{Tri, inside, pieces};
use crate::view::FACE;

/// Most triangles the fifteen segments have up close, and from afar: the 808 of the body before
/// it had two levels.
const BUDGET: (usize, usize) = (3500, 808);

/// Returns the number of triangles of the fifteen segments at the level `detail`.
fn count(detail: Detail) -> usize {
    Seg::ALL
        .into_iter()
        .map(|seg| build(seg, detail).triangles())
        .sum()
}

/// The body stays inside its budget at both levels, the far level is no more than the old body,
/// and the parts that are not segments count what the budget says.
#[test]
fn triangle_budgets_hold() {
    let (near, far) = (count(Detail::Near), count(Detail::Far));
    assert!(near <= BUDGET.0 && near > 2000, "{near} triangles up close");
    assert!(far <= BUDGET.1 && far > 400, "{far} triangles from afar");
    let shine = [visor(), lens().into_mesh()];
    let extras = shine
        .into_iter()
        .chain([glow(0.0), glow(0.0), glow(1.0), glow(1.0)]);
    let cloth = [fabric(), fabric(), fabric()];
    let counted = extras.chain(cloth).map(|mesh| mesh.count_vertices() / 3);
    assert_eq!(counted.sum::<usize>(), EXTRA_TRIANGLES);
    for seg in Seg::ALL {
        assert!(build(seg, Detail::Near).points().all(|p| p.is_finite()));
    }
}

/// Returns the triangles of `mesh`, a list of loose triangles.
fn triangles(mesh: &Mesh) -> Vec<Tri> {
    let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec::new();
    };
    let corners: Vec<Vec3> = points.iter().map(|p| Vec3::from_array(*p)).collect();
    corners.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
}

/// Returns how far a ray from `from` along `ray` goes before it crosses `tri`, if it does.
fn crossing(from: Vec3, ray: Vec3, [a, b, c]: Tri) -> Option<f32> {
    let (e1, e2) = (b - a, c - a);
    let h = ray.cross(e2);
    let det = e1.dot(h);
    let s = from - a;
    let (u, q) = (s.dot(h) / det, s.cross(e1));
    let (v, t) = (ray.dot(q) / det, e2.dot(q) / det);
    (det.abs() > 1e-12 && u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 0.0).then_some(t)
}

/// The eye of the first person view is inside the sealed helmet: in front of the shell and
/// behind the visor, which it looks out through straight ahead and 30 degrees to each side,
/// within a centimetre and a half. Nothing but glass is in front of it.
#[test]
fn the_eye_is_behind_the_visor() {
    let head = pieces(&build(Seg::Head, Detail::Near));
    assert!(
        !head.iter().any(|shape| inside(shape, FACE)),
        "the eye is buried"
    );
    let glass = triangles(&visor());
    let shell: Vec<Tri> = head.into_iter().flatten().collect();
    let first = |tris: &[Tri], ray: Vec3| {
        let hits = tris.iter().filter_map(|tri| crossing(FACE, ray, *tri));
        hits.fold(f32::MAX, f32::min)
    };
    for turn in [-0.52, 0.0, 0.52_f32] {
        let ray = Quat::from_rotation_y(turn) * Vec3::NEG_Z;
        let near = first(&glass, ray);
        assert!(near < 0.015, "the visor is {near} from the eye at {turn}");
        assert!(
            first(&shell, ray) > near,
            "the shell blocks the view at {turn}"
        );
    }
}

/// The grip of a held tool, 45 mm under the wrist, is inside the hand, and the hand ends within
/// eleven centimetres of the wrist, where the ground and the controls expect the palm.
#[test]
fn the_grip_is_in_the_hand() {
    for seg in [Seg::HandL, Seg::HandR] {
        let hand = build(seg, Detail::Near);
        let shapes = pieces(&hand);
        assert!(
            shapes
                .iter()
                .any(|shape| inside(shape, Vec3::NEG_Y * 0.045))
        );
        let low = hand.points().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!(low > -0.11 && low < -0.08, "the hand ends at {low}");
    }
}

/// The sole of each boot is flat at the height of the ankle above the ground, as long as the
/// box of the boot, and nothing of the boot is under it.
#[test]
fn the_soles_are_flat_on_the_ground() {
    for seg in [Seg::BootL, Seg::BootR] {
        let boot = build(seg, Detail::Near);
        let low = boot.points().map(|p| p.y).fold(f32::MAX, f32::min);
        assert!((low + ANKLE_RISE).abs() < 1e-5, "the sole is at {low}");
        let under: Vec<Vec3> = boot.points().filter(|p| p.y < low + 1e-4).collect();
        let reach =
            |pick: fn(f32, f32) -> f32, start: f32| under.iter().map(|p| p.z).fold(start, pick);
        let (toe, heel) = (reach(f32::min, f32::MAX), reach(f32::max, f32::MIN));
        assert!(toe < BOOT.0[2] - BOOT.1[2] + 0.02 && heel > BOOT.0[2] + BOOT.1[2] - 0.02);
    }
}
