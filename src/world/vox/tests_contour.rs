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
        let ground = ((p.y - 10) * STEPS).clamp(-127, 127) as i8;
        self.0.edit(p, (ground, 0))
    }

    /// Returns true: every column is drawn.
    fn open(&self, _: IVec2) -> bool {
        true
    }

    /// Returns the height of the ground.
    fn floor(&self, _: f32, _: f32) -> f32 {
        10.0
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
