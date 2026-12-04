//! Firearm wielding in first person, third person, and on remote player puppets.

use bevy::prelude::*;

use super::super::Avatar;
use super::super::own::Own;
use crate::craft::Pack;
use crate::craft::gun::mesh::gun_tris;
use crate::craft::gun::{GunKind, GunState};
use crate::craft::matter::Mineral;
use crate::craft::model::mesh::{Paints, dress, paints};
use place::place;

mod hold;
mod place;
#[cfg(test)]
mod stage;
mod string;
#[cfg(test)]
mod tests;

/// Firearm carried by a remote player puppet for third-person rendering.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoteGun {
    /// Pistol or rifle chassis.
    pub kind: GunKind,
    /// Primary barrel mineral.
    pub barrel: Mineral,
}

/// Child firearm mesh spawned on an avatar body.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct WieldedGun {
    /// Child entity that carries the meshes of the gun.
    pub entity: Entity,
    /// Firearm chassis currently displayed.
    pub kind: GunKind,
    /// Barrel mineral currently displayed.
    pub barrel: Mineral,
}

/// The materials a drawn firearm was drawn with, on its root, for the parts drawn again later.
#[derive(Component, Debug, Clone)]
pub struct Skins(pub Paints);

/// Marker on the root of a drawn firearm: its meshes are its children.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct GunModel;

/// The store of materials and the cached materials of the three finishes.
type GunAssets<'w, 's> = (
    ResMut<'w, Assets<StandardMaterial>>,
    Local<'s, Option<Paints>>,
);

/// Avatar bodies carrying optional remote or wielded firearm markers.
type AvatarGuns<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static RemoteGun>,
        Option<&'static WieldedGun>,
    ),
    With<Avatar>,
>;

/// Replaces `wielded` on `body` with `want`, drawn with `paint`: the old model goes with its
/// meshes, the new one is the model the pack and the ground draw.
fn set_gun(
    commands: &mut Commands,
    paint: Paints,
    body: Entity,
    wielded: Option<&WieldedGun>,
    want: Option<(GunKind, Mineral)>,
) {
    if let Some(old) = wielded {
        commands.entity(old.entity).despawn();
    }
    let Some((kind, barrel)) = want else {
        commands.entity(body).remove::<WieldedGun>();
        return;
    };
    let vis = (Transform::default(), Visibility::default());
    let entity = commands
        .spawn((
            Name::new("Gun"),
            GunModel,
            Skins(paint.clone()),
            vis,
            ChildOf(body),
        ))
        .id();
    dress(commands, entity, gun_tris(kind, barrel), paint);
    commands.entity(body).insert(WieldedGun {
        entity,
        kind,
        barrel,
    });
}

/// Spawns, updates, or despawns the held firearm mesh on the local robot and remote puppets.
pub fn sync(
    mut commands: Commands,
    (pack, own, mut state): (Option<Res<Pack>>, Own, Option<ResMut<GunState>>),
    (mut materials, mut cache): GunAssets,
    bodies: AvatarGuns,
) {
    let mine = own.body().map(|(_, body)| body);
    let local = pack
        .as_deref()
        .and_then(Pack::held_gun)
        .map(|g| (g.kind, g.barrel));
    if local.is_none()
        && let Some(state) = state.as_deref_mut()
    {
        state.muzzle_world = None;
    }
    for (body, remote, wielded) in &bodies {
        let want = if Some(body) == mine {
            local
        } else {
            remote.map(|r| (r.kind, r.barrel))
        };
        if want != wielded.map(|w| (w.kind, w.barrel)) {
            let paint = cache.get_or_insert_with(|| paints(&mut materials)).clone();
            set_gun(&mut commands, paint, body, wielded, want);
        }
    }
}

/// Returns the systems that sync and pose wielded firearms in first and third person.
pub(super) fn systems() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    (
        sync.after(crate::craft::wield::choose),
        string::string
            .after(sync)
            .run_if(any_with_component::<WieldedGun>),
        place
            .after(super::super::AvatarSet::Animate)
            .after(sync)
            .run_if(any_with_component::<WieldedGun>),
    )
        .into_configs()
}
