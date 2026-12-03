//! Firearm wielding in first person, third person, and on remote player puppets.

use bevy::prelude::*;

use super::super::Avatar;
use super::super::own::Own;
use crate::craft::Pack;
use crate::craft::gun::mesh::gun_mesh;
use crate::craft::gun::{GunKind, GunState};
use crate::craft::matter::Mineral;
use place::place;

mod hold;
mod place;
#[cfg(test)]
mod stage;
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
    /// Child entity carrying the procedural gun mesh.
    pub entity: Entity,
    /// Firearm chassis currently displayed.
    pub kind: GunKind,
    /// Barrel mineral currently displayed.
    pub barrel: Mineral,
}

/// Marker on the child entity carrying a rendered firearm mesh.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct GunModel;

/// Mesh, material, and cached white material handle bundle for gun spawning.
type GunAssets<'w, 's> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    Local<'s, Option<Handle<StandardMaterial>>>,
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

/// Mesh, material, and cache tuple used when spawning held firearm models.
type GunRes<'a> = (
    &'a mut Assets<Mesh>,
    &'a mut Assets<StandardMaterial>,
    &'a mut Option<Handle<StandardMaterial>>,
);

/// Replaces `wielded` on `body` with `want`, spawning or despawning child gun meshes as needed.
fn set_gun(
    commands: &mut Commands,
    (meshes, materials, cache): GunRes,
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
    let mat = cache
        .get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.5,
                ..default()
            })
        })
        .clone();
    let look = (
        Mesh3d(meshes.add(gun_mesh(kind, barrel))),
        MeshMaterial3d(mat),
    );
    let vis = (Transform::default(), Visibility::default());
    let entity = commands
        .spawn((Name::new("Gun"), GunModel, look, vis, ChildOf(body)))
        .id();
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
    (mut meshes, mut materials, mut cache): GunAssets,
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
            set_gun(
                &mut commands,
                (&mut meshes, &mut materials, &mut cache),
                body,
                wielded,
                want,
            );
        }
    }
}

/// Returns the systems that sync and pose wielded firearms in first and third person.
pub(super) fn systems() -> impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, ()> {
    (
        sync.after(crate::craft::wield::choose),
        place
            .after(super::super::AvatarSet::Animate)
            .after(sync)
            .run_if(any_with_component::<WieldedGun>),
    )
        .into_configs()
}
