//! The canvas of the marks of a fight: one entity, one mesh of [`SLOTS`] times [`QUADS`] quads and
//! one unlit, translucent material with the colours in the vertices. Its vertices are rewritten in
//! place while an effect lives, so the whole of it costs one draw call and allocates nothing after
//! the first frame.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;

use super::fx::Fx;
use super::shape::{Quad, View, draw};
use super::tune::{QUADS, SLOTS};
use crate::screens::Screen;
use crate::space::Rebased;

/// Vertices of the canvas: four a quad.
pub const VERTICES: usize = SLOTS * QUADS * 4;

/// Marks the entity of the canvas. Its place follows anchor rebases, and every effect is kept
/// relative to it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Canvas;

/// The vertices of the canvas, written here before they are copied into its mesh. Sized once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Strip {
    /// Positions in the frame of the canvas.
    pub positions: Vec<[f32; 3]>,
    /// Linear colours with opacity: above 1 glows.
    pub colours: Vec<[f32; 4]>,
}

/// Builds the mesh of the canvas once: every vertex at the origin and clear.
pub fn mesh() -> Mesh {
    let indices = (0..(SLOTS * QUADS) as u16)
        .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; VERTICES])
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; VERTICES])
    .with_inserted_indices(Indices::U16(indices))
}

/// Returns the material of the canvas: unlit and translucent, so a dark crack and a bright spark
/// both read, with no fog, seen from both sides.
pub fn material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        fog_enabled: false,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Spawns the canvas when gameplay starts, unless it exists: hidden, at the render origin.
pub fn spawn(
    mut commands: Commands,
    (mut meshes, mut materials): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>),
    old: Query<(), With<Canvas>>,
    mut fx: ResMut<Fx>,
) {
    if !old.is_empty() {
        return;
    }
    *fx = Fx::default();
    commands.spawn((
        Name::new("Combat marks"),
        Canvas,
        Mesh3d(meshes.add(mesh())),
        MeshMaterial3d(materials.add(material())),
        Transform::IDENTITY,
        Visibility::Hidden,
        Rebased,
        NoFrustumCulling,
        NotShadowCaster,
        DespawnOnEnter(Screen::Title),
    ));
}

/// Fills `strip` with every effect of `fx` seen from `view`: each slot writes its quads into its
/// share, and the quads it leaves are folded to nothing.
pub fn fill(fx: &Fx, view: &View, strip: &mut Strip) {
    strip.positions.resize(VERTICES, [0.0; 3]);
    strip.colours.resize(VERTICES, [0.0; 4]);
    let mut quads = [Quad::default(); QUADS];
    for (slot, effect) in fx.slots.iter().enumerate() {
        quads.fill(Quad::default());
        if let Some(effect) = effect {
            draw(effect, view, &mut quads);
        }
        lay(strip, slot * QUADS * 4, &quads);
    }
}

/// Writes `quads` into `strip` from vertex `first` on: four corners each, the base colour on the
/// first two and the tip colour on the last two.
fn lay(strip: &mut Strip, first: usize, quads: &[Quad]) {
    let corners = quads.iter().flat_map(|quad| {
        let [a, b, c, d] = quad.corners;
        [(a, quad.base), (b, quad.base), (c, quad.tip), (d, quad.tip)]
    });
    for (k, (corner, colour)) in corners.enumerate() {
        strip.positions[first + k] = corner.to_array();
        strip.colours[first + k] = colour;
    }
}

/// Copies `strip` into the vertex buffers of `mesh` without changing their size.
pub fn write(mesh: &mut Mesh, strip: &Strip) {
    if let Ok(VertexAttributeValues::Float32x3(positions)) =
        mesh.try_attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        positions.copy_from_slice(&strip.positions);
    }
    if let Ok(VertexAttributeValues::Float32x4(colours)) =
        mesh.try_attribute_mut(Mesh::ATTRIBUTE_COLOR)
    {
        colours.copy_from_slice(&strip.colours);
    }
}
