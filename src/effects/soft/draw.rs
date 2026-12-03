//! Each frame while a sprite lives or a trail flies: the sheet rewritten from the eye of this frame,
//! the sprites from the farthest to the nearest so the blended ones blend in order (the glowing ones
//! add, in any order), then the trails.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::material::Sheet;
use super::pool::Soft;
use super::quad::{Quad, View, billboard, laid};
use super::ribbon::ribbon;
use super::streak::streak;
use super::strip::{Strip, write};
use super::tune::{HOT, SPRITES, TRAIL_POINTS, TRAIL_WET, TRAILS};
use super::{Look, Trail};
use crate::effects::eye::Eye;
use crate::space::Anchor;

/// The sheet: its place, its mesh and whether it shows.
type Sheet3d<'w, 's> =
    Single<'w, 's, (&'static Transform, &'static Mesh3d, &'static mut Visibility), With<Sheet>>;

/// What the drawing reuses from frame to frame: the vertices, the order of the sprites and the places
/// of a trail.
#[derive(Debug, Default)]
pub struct Work {
    /// The vertices of the sheet.
    strip: Strip,
    /// Squared distance to the eye and slot of every sprite alive.
    order: Vec<(f32, usize)>,
    /// The places of one trail in the frame of the sheet.
    points: Vec<Vec3>,
}

/// Writes every sprite of `soft` seen from `view` into `work`, the farthest first.
fn sprites(soft: &Soft, view: &View, work: &mut Work) {
    work.order.clear();
    let alive = soft.sprites.iter().enumerate();
    let far = alive.filter_map(|(i, s)| s.map(|s| (s.at.distance_squared(view.eye), i)));
    work.order.extend(far);
    work.order.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (index, &(_, slot)) in work.order.iter().enumerate() {
        let Some(sprite) = soft.sprites[slot] else {
            continue;
        };
        let quad = match sprite.look {
            Look::Laid(wet) => laid(&sprite, wet),
            Look::Spark | Look::Drop(_) => streak(&sprite, view),
            Look::Gas | Look::Hot => billboard(&sprite, view),
        };
        work.strip.lay(index, &quad);
    }
}

/// Writes the ribbons of `trails` seen from `view` into `work`, after the sprites, their places read
/// through `anchor` into the frame of a sheet at `origin`.
fn trails<'a>(
    trails: impl Iterator<Item = &'a Trail>,
    (anchor, origin): (&Anchor, Vec3),
    view: &View,
    work: &mut Work,
) {
    let mut quads = [Quad::default(); TRAIL_POINTS - 1];
    for (k, trail) in trails.take(TRAILS).enumerate() {
        work.points.clear();
        let placed = trail.points.iter().take(trail.count);
        work.points
            .extend(placed.map(|p: &DVec3| anchor.to_render(*p) - origin));
        let code = if trail.hot { HOT } else { -TRAIL_WET };
        let n = ribbon(
            &work.points,
            (trail.width, trail.colour, code),
            view,
            &mut quads,
        );
        let first = SPRITES + k * (TRAIL_POINTS - 1);
        for (j, quad) in quads.iter().take(n).enumerate() {
            work.strip.lay(first + j, quad);
        }
    }
}

/// Rewrites the sheet from the eye of this frame, and hides it once nothing is left to draw.
pub fn draw(
    (eye, anchor): (Res<Eye>, Res<Anchor>),
    mut soft: ResMut<Soft>,
    flying: Query<&Trail>,
    (sheet, mut meshes): (Sheet3d, ResMut<Assets<Mesh>>),
    mut work: Local<Work>,
) {
    let (place, handle, mut shown) = sheet.into_inner();
    let origin = place.translation;
    let idle = soft.live() == 0 && flying.is_empty();
    soft.shown = !idle;
    if idle {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    let view = View {
        eye: eye.at - origin,
        right: eye.rot * Vec3::X,
        up: eye.rot * Vec3::Y,
    };
    work.strip.clear();
    sprites(&soft, &view, &mut work);
    trails(flying.iter(), (&anchor, origin), &view, &mut work);
    if let Some(mut mesh) = meshes.get_mut(&handle.0) {
        write(&mut mesh, &work.strip);
    }
    shown.set_if_neq(Visibility::Inherited);
}
