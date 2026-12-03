//! The meshes and the material shared by every placed chest, torch and workbench.

use bevy::prelude::*;

use super::station::bench_tris;
use crate::craft::gun::mesh::{Paint, Piece, lay, tris_mesh};

/// The dark iron of bands and collars.
const IRON: Paint = Paint::Fixed([0.18, 0.19, 0.22]);

/// The wooden chest (`0.72 x 0.48 x 0.50` m): its body, a lid band, two side bands and the latch.
const CHEST: &[Piece] = &[
    Piece::Box(
        [-0.36, -0.24, -0.25],
        [0.36, 0.24, 0.25],
        Paint::Fixed([0.46, 0.27, 0.12]),
    ),
    Piece::Box([-0.365, 0.08, -0.255], [0.365, 0.11, 0.255], IRON),
    Piece::Box([-0.28, -0.245, -0.258], [-0.22, 0.245, 0.258], IRON),
    Piece::Box([0.22, -0.245, -0.258], [0.28, 0.245, 0.258], IRON),
    Piece::Box(
        [-0.045, 0.01, 0.245],
        [0.045, 0.13, 0.275],
        Paint::Fixed([0.76, 0.58, 0.18]),
    ),
];

/// The standing torch (`0.85` m tall): its wooden shaft, an iron collar and the ember head.
const TORCH: &[Piece] = &[
    Piece::Prism(
        [0.0, -0.425, 0.0],
        [0.0, 0.26, 0.0],
        [0.04, 0.05],
        8,
        Paint::Fixed([0.38, 0.22, 0.10]),
    ),
    Piece::Prism([0.0, 0.20, 0.0], [0.0, 0.27, 0.0], [0.058, 0.062], 8, IRON),
    Piece::Prism(
        [0.0, 0.26, 0.0],
        [0.0, 0.425, 0.0],
        [0.072, 0.015],
        6,
        Paint::Fixed([0.98, 0.52, 0.08]),
    ),
];

/// Cached procedural meshes and vertex-colored material shared by all placed chests and torches.
#[derive(Resource, Clone)]
pub(super) struct PropAssets {
    /// Wooden plank box mesh with iron bands and front latch (`0.72 x 0.48 x 0.50` m).
    pub(super) chest: Handle<Mesh>,
    /// Wooden pole mesh with iron collar and ember head (`0.85` m tall).
    pub(super) torch: Handle<Mesh>,
    /// Workbench mesh: a plank top on four legs with a shelf and a vise (`1.10 x 0.85 x 0.60` m).
    pub(super) bench: Handle<Mesh>,
    /// Vertex-colored matte material.
    pub(super) mat: Handle<StandardMaterial>,
}

/// Builds the mesh of the model `pieces`.
fn model(pieces: &[Piece]) -> Mesh {
    let mut tris = Vec::with_capacity(64);
    lay(&mut tris, pieces, &[]);
    tris_mesh(&tris)
}

/// Builds a fresh [`PropAssets`] cache in `meshes` and `materials`.
pub(super) fn make_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> PropAssets {
    PropAssets {
        chest: meshes.add(model(CHEST)),
        torch: meshes.add(model(TORCH)),
        bench: meshes.add(tris_mesh(&bench_tris())),
        mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.78,
            ..default()
        }),
    }
}
