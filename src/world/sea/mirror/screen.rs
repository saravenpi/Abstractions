//! Taking off the water mirror the actors whose reflection the terrain hides: an animal behind a
//! hill must not show in the lake in front of it. The mirror camera does not draw the terrain, so
//! each actor near enough is tested on the CPU, and its tree leaves the mirror layer while hidden.

use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::super::Sea;
use super::super::material::WaterMaterial;
use super::occlude::hidden;
use super::plane::Plane;
use super::tune::{REACH, TALL};
use super::{MirrorCamera, Reflected};
use crate::render::{GameCamera, reflected, seen_only};
use crate::space::Anchor;
use crate::world::Terrain;

/// Frames over which every mirrored actor is tested once.
const TURNS: usize = 4;

/// What the screen reads and writes of a mirrored actor: its pose and the layers its tree takes.
type Actor = (
    &'static GlobalTransform,
    &'static mut Propagate<RenderLayers>,
);

/// Returns whether the mirror camera draws this frame.
pub fn drawing(mirrors: Query<&Camera, With<MirrorCamera>>) -> bool {
    mirrors.iter().any(|camera| camera.is_active)
}

/// Returns the height in metres of the render point `at` above the ground of `terrain`, read
/// through `anchor`, negative under it; infinite on a world with no ground.
fn above(terrain: &Terrain, anchor: &Anchor, at: Vec3) -> f32 {
    if !terrain.globe().has_ground() {
        return f32::INFINITY;
    }
    let chart = terrain.locate(anchor.to_frame(at));
    chart.y - terrain.height(chart.x, chart.z)
}

/// Puts each mirrored actor within [`REACH`] of the mirror camera on the game layer alone while
/// the terrain hides its reflection, and back on the game and mirror layers when it does not. Its
/// foot, its middle and its top are tested, and one clear point shows it whole. The layers are
/// written only when they flip, so the tree is walked again only then. Each frame tests one actor
/// in [`TURNS`] in turn: a hill hides or shows a reflection slower than that.
pub fn screen(
    game: Query<&GlobalTransform, With<GameCamera>>,
    mut actors: Query<Actor, With<Reflected>>,
    seas: Query<&MeshMaterial3d<WaterMaterial>, With<Sea>>,
    materials: Res<Assets<WaterMaterial>>,
    (terrain, anchor, mut turn): (Res<Terrain>, Res<Anchor>, Local<usize>),
) {
    let water = seas
        .iter()
        .next()
        .and_then(|handle| materials.get(&handle.0));
    let (Some(material), Some(eye)) = (water, game.iter().next()) else {
        return;
    };
    let plane = Plane::under(&material.water);
    let eye = eye.translation();
    let under = plane.mirror(eye);
    *turn = (*turn + 1) % TURNS;
    for (k, (pose, layers)) in actors.iter_mut().enumerate() {
        let foot = pose.translation();
        if k % TURNS != *turn || foot.distance(under) >= REACH {
            continue;
        }
        let points = [0.0, 0.5, 1.0].map(|share| foot + plane.up * TALL * share);
        let shut = hidden(&plane, eye, points, |at| above(&terrain, &anchor, at));
        flip(layers, shut);
    }
}

/// Sets `layers` to the game layer alone when `shut`, else to the game and mirror layers, and
/// writes them only when they change. Layers the mirror did not give, as the doll of the pack
/// screen on a layer of its own, are left alone.
fn flip(mut layers: Mut<Propagate<RenderLayers>>, shut: bool) {
    let (open, closed) = (reflected(), seen_only());
    if layers.0 != open && layers.0 != closed {
        return;
    }
    layers.set_if_neq(Propagate(if shut { closed } else { open }));
}
