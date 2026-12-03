//! The copies of the outline: raised under the meshes of an outlined thing, the rims grown each
//! frame to the width the setting asks, and taken away with the mark or when the setting changes.

use std::f32::consts::FRAC_PI_3;

use bevy::camera::primitives::{Aabb, MeshAabb};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::cover::CoverMaterial;
use super::rim::RimMaterial;
use super::{Dressed, Hull, Layer, MOST_HULLS, Outlined, Paint, Silhouette, grown, width};
use crate::render::tune::REFERENCE_ROWS;
use crate::render::{GameCamera, LowRes, Warm};
use crate::settings::{Persistent, Settings};

/// The drawn mesh, the mesh named for the halo and the box of every entity that is no hull.
type Drawn<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Mesh3d>,
        Option<&'static Silhouette>,
        Option<&'static Aabb>,
    ),
    Without<Hull>,
>;

/// The meshes of an outlined thing, as the hulls copy them.
#[derive(SystemParam)]
pub(super) struct Sources<'w, 's> {
    /// The children of every entity.
    children: Query<'w, 's, &'static Children>,
    /// The drawn mesh, the mesh named for the halo and the box of every entity that is no hull.
    drawn: Drawn<'w, 's>,
    /// The mesh assets, for a box no entity carries yet.
    meshes: Res<'w, Assets<Mesh>>,
}

/// The rows of the low-resolution target the game is drawn on.
#[derive(SystemParam)]
pub(super) struct Rows<'w> {
    /// The target.
    low: Option<Res<'w, LowRes>>,
    /// The images, the target among them.
    images: Res<'w, Assets<Image>>,
}

impl Rows<'_> {
    /// Returns the rows of the target, or the reference rows before it exists.
    fn get(&self) -> f32 {
        let image = self.low.as_deref().and_then(|low| self.images.get(&low.0));
        image.map_or(REFERENCE_ROWS as f32, |image| image.height() as f32)
    }
}

/// Makes the materials of the outline at the opacity the setting asks, and draws the cover and
/// the line in the warm-up so their pipelines are ready before the first aim.
pub(super) fn paint(
    mut commands: Commands,
    settings: Res<Persistent<Settings>>,
    (mut rims, mut covers): (ResMut<Assets<RimMaterial>>, ResMut<Assets<CoverMaterial>>),
    (mut meshes, mut warm): (ResMut<Assets<Mesh>>, ResMut<Warm>),
) {
    let alpha = settings.gameplay.outline.halo().map_or(0.0, |halo| halo.1);
    let paint = Paint {
        cover: covers.add(CoverMaterial {}),
        halo: rims.add(RimMaterial::halo(alpha)),
        line: rims.add(RimMaterial::line(alpha)),
    };
    let cube = meshes.add(Cuboid::default());
    warm.add(cube.clone(), paint.cover.clone());
    warm.add(cube, paint.line.clone());
    commands.insert_resource(paint);
}

/// Sets the opacity of the outline when the setting changed, and takes every copy away so the
/// things still outlined are dressed again in the new style, or not at all when it is off.
pub(super) fn restyle(
    mut commands: Commands,
    (settings, paint): (Res<Persistent<Settings>>, Res<Paint>),
    mut rims: ResMut<Assets<RimMaterial>>,
    (hulls, dressed): (Query<Entity, With<Hull>>, Query<Entity, With<Dressed>>),
    mut shown: Local<Option<crate::settings::Outline>>,
) {
    let look = settings.gameplay.outline;
    if *shown == Some(look) {
        return;
    }
    *shown = Some(look);
    paint.restyle(&mut rims, look.halo().map_or(0.0, |halo| halo.1));
    hulls
        .iter()
        .for_each(|hull| commands.entity(hull).despawn());
    for thing in &dressed {
        commands.entity(thing).remove::<Dressed>();
    }
}

/// Takes away the hulls of every thing that lost its mark this frame.
pub(super) fn lower(
    mut commands: Commands,
    mut lost: RemovedComponents<Outlined>,
    hulls: Query<(Entity, &Hull)>,
) {
    for thing in lost.read() {
        commands.entity(thing).try_remove::<Dressed>();
        let own = hulls.iter().filter(|(_, hull)| hull.of == thing);
        own.for_each(|(hull, _)| commands.entity(hull).despawn());
    }
}

/// Raises the copies under each mesh of `thing` and of what it carries, up to [`MOST_HULLS`]
/// meshes.
fn dress(commands: &mut Commands, sources: &Sources, paint: &Paint, thing: Entity) {
    let parts = std::iter::once(thing).chain(sources.children.iter_descendants(thing));
    let mut made = 0;
    for part in parts {
        let Ok((drawn, silhouette, aabb)) = sources.drawn.get(part) else {
            continue;
        };
        let Some(mesh) = silhouette
            .map(|s| s.0.clone())
            .or(drawn.map(|d| d.0.clone()))
        else {
            continue;
        };
        let own = || sources.meshes.get(&mesh).and_then(MeshAabb::get_aabb);
        let fitted = silhouette.is_none().then_some(aabb.copied()).flatten();
        let Some(bounds) = fitted.or_else(own) else {
            continue;
        };
        let hull = Hull {
            of: thing,
            centre: bounds.center.into(),
            half: bounds.half_extents.into(),
            layer: Layer::Line,
        };
        paint.raise(commands, part, &mesh, hull);
        made += 1;
        if made == MOST_HULLS {
            break;
        }
    }
}

/// Dresses every outlined thing that has no hulls yet, unless the setting turns the halo off.
pub(super) fn raise(
    mut commands: Commands,
    (settings, paint): (Res<Persistent<Settings>>, Res<Paint>),
    waiting: Query<Entity, (With<Outlined>, Without<Dressed>)>,
    sources: Sources,
) {
    if settings.gameplay.outline.halo().is_none() {
        return;
    }
    for thing in &waiting {
        dress(&mut commands, &sources, &paint, thing);
        commands.entity(thing).insert(Dressed);
    }
}

/// Run condition: a hull is drawn.
pub(super) fn any(hulls: Query<(), With<Hull>>) -> bool {
    !hulls.is_empty()
}

/// Grows every copy so the line is as many game pixels wide as the setting asks and the halo one
/// more, at the distance of its mesh from the camera. A cover keeps the size of its mesh.
pub(super) fn fit(
    settings: Res<Persistent<Settings>>,
    camera: Query<(&GlobalTransform, &Projection), With<GameCamera>>,
    rows: Rows,
    meshes: Query<&GlobalTransform, Without<Hull>>,
    mut hulls: Query<(&Hull, &ChildOf, &mut Transform)>,
) {
    let (Some((px, _)), Ok((eye, lens))) = (settings.gameplay.outline.halo(), camera.single())
    else {
        return;
    };
    let fov = match lens {
        Projection::Perspective(lens) => lens.fov,
        _ => FRAC_PI_3,
    };
    let rows = rows.get();
    for (hull, of, mut pose) in &mut hulls {
        let Ok(at) = meshes.get(of.parent()) else {
            continue;
        };
        let distance = eye.translation().distance(at.transform_point(hull.centre));
        let rim = width(hull.layer.pixels(px), distance, fov, rows);
        let scale = grown(hull.half, at.scale(), rim);
        let next = Transform {
            translation: hull.centre * (Vec3::ONE - scale),
            rotation: Quat::IDENTITY,
            scale,
        };
        pose.set_if_neq(next);
    }
}
