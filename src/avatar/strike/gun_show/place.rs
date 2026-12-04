//! Where each held gun goes every frame: before the eye in first person, in the hands of the robot
//! and of the puppets of other players in third person, and where its rounds leave.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::super::super::animate::Anim;
use super::super::super::own::Own;
use super::super::super::rig::globals;
use super::super::super::show::Shown;
use super::super::layer::Layer;
use super::hold::{dip, first_person_offset, in_hands, mouth};
use super::{GunModel, WieldedGun};
use crate::craft::gun::{GunKind, GunState};
use crate::render::GameCamera;

/// Game camera transform and optional parent query.
type CameraQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, Option<&'static ChildOf>),
    (With<GameCamera>, Without<GunModel>),
>;

/// Animated bodies with active wielded firearms.
type PlacedBodies<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Anim,
        Option<&'static Layer>,
        &'static WieldedGun,
        Option<&'static ChildOf>,
        &'static Transform,
    ),
    Without<GunModel>,
>;

/// Camera, view mode, and parent transforms read while placing wielded firearms.
#[derive(SystemParam)]
pub struct PlaceView<'w, 's> {
    /// Local player and avatar lookup.
    own: Own<'w, 's>,
    /// Current body visibility setting (first-person vs third-person).
    shown: Option<Res<'w, Shown>>,
    /// Local firearm runtime state updated with `muzzle_world`.
    state: Option<ResMut<'w, GunState>>,
    /// Active game camera local transform and optional parent.
    cameras: CameraQuery<'w, 's>,
    /// Parent transforms for resolving world-space camera and body frames.
    parents: Query<'w, 's, &'static Transform, (Without<GunModel>, Without<GameCamera>)>,
}

/// Resolves world-space `Transform` from a child `local` transform and optional `parent`.
fn resolve_world(
    local: &Transform,
    parent: Option<&ChildOf>,
    parents: &Query<&Transform, (Without<GunModel>, Without<GameCamera>)>,
) -> Transform {
    let base = parent
        .and_then(|c| parents.get(c.parent()).ok())
        .copied()
        .unwrap_or(Transform::IDENTITY);
    base * *local
}

/// Computes local gun transform in body space and optional world-space muzzle tip for one body.
fn place_one(
    view: &PlaceView,
    (is_local, shown): (bool, Shown),
    (anim, layer, kind, body_world): (&Anim, Option<&Layer>, GunKind, Transform),
    (ads, recoil, dip): (f32, f32, f32),
) -> (Transform, Option<Vec3>) {
    if is_local
        && shown == Shown::FirstPerson
        && let Ok((cam_tf, cam_of)) = view.cameras.single()
    {
        let cam_world = resolve_world(cam_tf, cam_of, &view.parents);
        let gun_world = cam_world * first_person_offset(kind, ads, recoil, dip);
        let in_body =
            GlobalTransform::from(gun_world).reparented_to(&GlobalTransform::from(body_world));
        return (in_body, Some(mouth(gun_world, kind)));
    }
    let mut in_body = in_hands(kind, &globals(&anim.pose), layer);
    if is_local {
        let kick = Transform::from_xyz(0.0, 0.0, recoil * 0.06)
            .with_rotation(Quat::from_rotation_x(recoil * 0.18));
        in_body = in_body * kick;
    }
    let muzzle = is_local.then(|| mouth(body_world * in_body, kind));
    (in_body, muzzle)
}

/// Places every wielded firearm in first-person camera space, or in third person in the hands
/// along the axis its strike layer poses the arms for.
pub fn place(
    mut view: PlaceView,
    bodies: PlacedBodies,
    mut guns: Query<(&mut Transform, &mut Visibility), With<GunModel>>,
) {
    let mine = view.own.body().map(|(_, body)| body);
    let shown = view.shown.as_deref().copied().unwrap_or(Shown::FirstPerson);
    let state_vals = view
        .state
        .as_deref()
        .map(|s| (s.ads, s.recoil, s.reloading));
    let (ads, recoil, left) = state_vals.unwrap_or((0.0, 0.0, 0.0));
    let mut muzzle_out = None;
    for (body, anim, layer, wielded, of, body_tf) in &bodies {
        let Ok((mut gun_tf, mut vis)) = guns.get_mut(wielded.entity) else {
            continue;
        };
        let is_local = mine == Some(body);
        let hidden = is_local && shown == Shown::Hidden;
        vis.set_if_neq([Visibility::Inherited, Visibility::Hidden][usize::from(hidden)]);
        let body_world = resolve_world(body_tf, of, &view.parents);
        let spec = (anim, layer, wielded.kind, body_world);
        let brought = dip(left, wielded.kind.stats().reload);
        let (in_body, muzzle) = place_one(&view, (is_local, shown), spec, (ads, recoil, brought));
        *gun_tf = in_body;
        muzzle_out = muzzle.or(muzzle_out);
    }
    if let (Some(muzzle), Some(state)) = (muzzle_out, view.state.as_deref_mut()) {
        state.muzzle_world = Some(muzzle);
    }
}
