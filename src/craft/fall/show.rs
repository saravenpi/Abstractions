//! The cache shown where it lies, and taken back when the robot comes to it.

use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::cache::{Cache, Left};
use crate::avatar::hurt::Scars;
use crate::craft::Pack;
use crate::player::Player;
use crate::screens::Screen;
use crate::space::{Anchor, Frame, Rebased};
use crate::ui::{Icon, Toast, Weight};

/// Distance from the cache within which the robot takes it back, in metres.
const PICK: f32 = 2.0;

/// Size of the drawn cache: width, height and depth, in metres.
const SIZE: Vec3 = Vec3::new(0.5, 0.3, 0.4);

/// Marks the drawn cache.
#[derive(Component)]
pub struct Waiting;

/// Returns true when the cache in `left` lies on the body `anchor` is on.
fn on_body(left: &Left, anchor: Option<&Anchor>) -> bool {
    left.0
        .as_ref()
        .zip(anchor)
        .is_some_and(|(cache, anchor)| anchor.frame == Frame::Surface(cache.body))
}

/// Run condition: a cache lies on the planet the anchor is on and is not drawn yet.
pub fn wanted(
    left: Res<Left>,
    anchor: Option<Res<Anchor>>,
    waiting: Query<(), With<Waiting>>,
) -> bool {
    on_body(&left, anchor.as_deref()) && waiting.is_empty()
}

/// Draws the cache as a crate lying where the robot fell.
pub fn show(mut commands: Commands, (left, anchor, scars): (Res<Left>, Res<Anchor>, Res<Scars>)) {
    let Some(cache) = left.0.as_ref() else { return };
    let at = anchor.to_render(DVec3::from(cache.at));
    commands.spawn((
        Waiting,
        Mesh3d(scars.cube.clone()),
        MeshMaterial3d(scars.panel.clone()),
        Transform::from_translation(at + Vec3::Y * SIZE.y * 0.5).with_scale(SIZE),
        Visibility::default(),
        NotShadowCaster,
        Rebased,
        DespawnOnExit(Screen::Gameplay),
    ));
}

/// Returns the toast for a visit to the cache: everything came back when `all`, else the pack is
/// full and the rest waits.
pub fn regained(all: bool) -> Toast {
    match all {
        true => Toast::note(Icon::Pack, "Gear recovered").weighing(Weight::Good),
        false => Toast::note(Icon::Pack, "Pack full")
            .with_detail("The rest of your gear waits in the cache")
            .weighing(Weight::Warn),
    }
}

/// Pours the `cache` into a copy of `pack` and returns that copy when anything moved, with what
/// is left of the cache, or nothing when all of it came back.
pub fn regain(pack: &Pack, cache: &Cache) -> (Option<Pack>, Option<Cache>) {
    let (mut mine, mut rest) = (pack.clone(), cache.pack.clone());
    let moved = mine.pour(&mut rest) > 0;
    let rest = (!rest.bare()).then(|| Cache {
        pack: rest,
        ..cache.clone()
    });
    (moved.then_some(mine), rest)
}

/// Takes the cache back into the pack when the robot stands next to it: tools, firearms, armour
/// and the backpack with the rest. What the pack has no slot for stays in the cache, which waits
/// on; `told` keeps that from being said again until the robot steps away. Hides the drawn crate
/// when the robot has left the planet it lies on.
pub fn recover(
    mut commands: Commands,
    (mut left, mut pack, anchor): (ResMut<Left>, ResMut<Pack>, Option<Res<Anchor>>),
    player: Query<&Transform, With<Player>>,
    waiting: Query<(Entity, &Transform), With<Waiting>>,
    (mut toasts, mut told): (Option<MessageWriter<Toast>>, Local<bool>),
) {
    let Ok((entity, crate_at)) = waiting.single() else {
        return;
    };
    if !on_body(&left, anchor.as_deref()) {
        commands.entity(entity).despawn();
        return;
    }
    let near = |body: &Transform| body.translation.distance(crate_at.translation) <= PICK;
    let Some(cache) = left.0.as_ref().filter(|_| player.single().is_ok_and(near)) else {
        *told = false;
        return;
    };
    let (mine, rest) = regain(&pack, cache);
    let all = rest.is_none();
    if let Some(toasts) = toasts.as_mut().filter(|_| all || !*told) {
        toasts.write(regained(all));
    }
    *told = !all;
    if all {
        commands.entity(entity).despawn();
    }
    if let Some(mine) = mine {
        *pack = mine;
    }
    if all || left.0 != rest {
        left.0 = rest;
    }
}
