//! Tests of the mesher: dual contouring keeps the flat floors and the straight walls of a box cut.

use bevy::prelude::*;

use super::contour::contour;
use super::grid::Field;
use super::op::{Mode, Op};
use super::tune::STEPS;

/// Flat ground ten cells high with a box carved out of it, every column drawn.
struct Cut(Op);

impl Field for Cut {
    /// Returns the ground under height ten with the box taken out.
    fn point(&self, p: IVec3) -> (i8, u8) {
        self.0.edit(p, self.ground(p))
    }

    /// Returns true: every column is drawn.
    fn open(&self, _: IVec2) -> bool {
        true
    }

    /// Returns the height of the ground.
    fn floor(&self, _: f32, _: f32) -> f32 {
        10.0
    }

    /// Returns the ground under height ten.
    fn ground(&self, p: IVec3) -> (i8, u8) {
        (((p.y - 10) * STEPS).clamp(-127, 127) as i8, 0)
    }
}

/// A box carved down into flat ground meshes with its floor flat on its low face and its wall straight
/// on its side face.
#[test]
fn box_cut_has_flat_floor_and_vertical_wall() {
    let field = Cut(Op::Box {
        min: [4, 4, 4],
        max: [11, 20, 11],
        mode: Mode::Carve,
    });
    let lattice = contour(&field, IVec3::ZERO);
    assert!(!lattice.tris.is_empty());
    let middle = |at: f32| at > 5.5 && at < 9.5;
    let floor: Vec<&Vec3> = lattice
        .at
        .iter()
        .filter(|at| middle(at.x) && middle(at.z) && at.y < 6.0)
        .collect();
    let wall: Vec<&Vec3> = lattice
        .at
        .iter()
        .filter(|at| at.x < 5.0 && middle(at.y) && middle(at.z))
        .collect();
    assert!(!floor.is_empty() && !wall.is_empty());
    assert!(
        floor.iter().all(|at| (at.y - 4.0).abs() < 0.01),
        "{floor:?}"
    );
    assert!(wall.iter().all(|at| (at.x - 4.0).abs() < 0.01), "{wall:?}");
    assert!(lattice.seam.iter().all(|seam| !seam));
}

/// Returns how far, in cells, vertex `at` lies from the surface of flat ground ten cells high with a
/// sphere of `radius` cells carved out around `centre`.
fn off_bowl(at: Vec3, centre: Vec3, radius: f32) -> f32 {
    let ball = (at - centre).length() - radius;
    let ground = at.y - 10.0;
    let rim = Vec2::new((at - centre).xz().length() - radius, ground).length();
    if ball < 0.0 && ground.abs() < 0.5 {
        return rim.min(ball.abs());
    }
    ball.abs().min(ground.abs())
}

/// A bowl carved by one stroke of the pick meshes as a round bowl: every vertex lies close to the
/// ground or to the sphere, and none flies off to a cell corner, which showed as a zigzag rim.
#[test]
fn a_carved_bowl_is_round() {
    let field = Cut(Op::Sphere {
        centre_q4: [32, 40, 32],
        r_q4: 10,
    });
    let lattice = contour(&field, IVec3::ZERO);
    assert!(!lattice.tris.is_empty());
    let centre = Vec3::new(8.0, 10.0, 8.0);
    let worst = lattice
        .at
        .iter()
        .map(|at| off_bowl(*at, centre, 2.5))
        .fold(0.0, f32::max);
    assert!(worst < 0.2, "a vertex lies {worst} cells off the bowl");
}
