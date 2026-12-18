//! Spawning the body under the player: its segments, materials, visor, lamp, fabric and plumes.

use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::animate::{Anim, Bone, Skeleton, animate};
use super::fx::{boots, lamp, lamp_color, plume_color, wings};
use super::kick::Kick;
use super::looks::{Looks, paint};
use super::mesh::fabric;
use super::outfit::{Outfit, fit};
use super::pose::Pose;
use super::rig::{SEGS, Seg, locals};
use super::tread::Footfall;
use super::tune::{ANKLE_RISE, HEAD, LAMP_CLEAR, LAMP_HDR, LIGHT_POWER, LIGHT_RANGE, NECK, NOZZLE};
use super::wing::Panel;
use super::{Avatar, AvatarPose};
use crate::player::Player;

/// Distance from the camera, in meters, at which a body changes between its rich meshes and its
/// light ones: there it is under thirty game pixels tall and the two look the same.
const SWAP: f32 = 24.0;

/// The materials that change while the body lives, and what they currently show.
#[derive(Component, Debug, Clone)]
pub struct Kit {
    /// Unlit material of the lens of the helmet lamp, dimmed with the lamp.
    pub lens: Handle<StandardMaterial>,
    /// Unlit material of the nozzle glows and the plumes, brightened by the thrust.
    pub glow: Handle<StandardMaterial>,
    /// Thrust as last applied to the glow.
    pub thrust: f32,
    /// Share of its light the helmet lamp gives, as last applied: less while the head is hurt.
    pub dim: f32,
}

/// Marks the light of the helmet lamp of the body whose root it names. It sits in the middle of the
/// head, never nearer a wall than the body is wide: in front of the helmet it burnt a white spot on
/// any wall the body stood against, and passed through thin ones. The helmet round it casts no
/// shadow of it.
#[derive(Component, Debug, Clone, Copy)]
pub struct Lamp(pub Entity);

/// Marks the plume under a boot of the body whose root it names.
#[derive(Component, Debug, Clone, Copy)]
pub struct Plume(pub Entity);

/// The asset stores the parts are created in.
#[derive(SystemParam)]
pub struct Stock<'w> {
    /// Mesh assets.
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    /// Material assets.
    pub(super) materials: ResMut<'w, Assets<StandardMaterial>>,
}

/// Creates the materials that follow the helmet lamp and the thrust.
pub(super) fn kit(stock: &mut Stock) -> Kit {
    Kit {
        lens: stock
            .materials
            .add(paint(lamp_color(LAMP_HDR), false, None)),
        glow: stock.materials.add(paint(plume_color(0.0), false, None)),
        thrust: 0.0,
        dim: 1.0,
    }
}

/// Spawns the fifteen segments under `root`, each a child of its parent segment, and returns them.
/// A segment wears its rich mesh near the camera; its light mesh is a child that shows from afar.
///
/// Every part states its visibility itself, so the body does not depend on the renderer adding it.
fn bones(commands: &mut Commands, looks: &Looks, root: Entity) -> [Entity; SEGS] {
    let rest = locals(&Pose::default());
    let mut all = [root; SEGS];
    for seg in Seg::ALL {
        let parent = seg.parent().map_or(root, |parent| all[parent as usize]);
        let default_mat = if seg == Seg::Head {
            &looks.helmet
        } else {
            &looks.shell
        };
        let material = looks.materials[seg as usize]
            .as_ref()
            .unwrap_or(default_mat);
        let shell = MeshMaterial3d(material.clone());
        let near = (
            Mesh3d(looks.segments[seg as usize].clone()),
            shell.clone(),
            VisibilityRange::abrupt(0.0, SWAP),
        );
        let bone = (Bone(seg), near, rest[seg as usize], Visibility::default());
        let bone = commands.spawn((bone, ChildOf(parent))).id();
        let far = (
            Mesh3d(looks.far[seg as usize].clone()),
            shell,
            VisibilityRange::abrupt(SWAP, f32::INFINITY),
        );
        commands.spawn((far, Visibility::default(), ChildOf(bone)));
        all[seg as usize] = bone;
    }
    all
}

/// Spawns the parts of the body `root` that shine: the visor and the lamp lens on the helmet, the
/// lamp light in the middle of the head, and the boot burners.
fn glows(
    commands: &mut Commands,
    looks: &Looks,
    kit: &Kit,
    (root, bones): (Entity, &[Entity; SEGS]),
) {
    let head = bones[Seg::Head as usize];
    let visor = (
        Mesh3d(looks.visor.clone()),
        MeshMaterial3d(looks.glass.clone()),
    );
    commands.spawn((visor, Visibility::default(), ChildOf(head)));
    let lens = (Mesh3d(looks.lens.clone()), MeshMaterial3d(kit.lens.clone()));
    commands.spawn((lens, Visibility::default(), NotShadowCaster, ChildOf(head)));
    let light = PointLight {
        color: lamp_color(1.0),
        intensity: LIGHT_POWER,
        range: LIGHT_RANGE,
        radius: 0.05,
        shadow_maps_enabled: false,
        shadow_map_near_z: LAMP_CLEAR,
        ..default()
    };
    let ahead = Transform::from_xyz(NECK[0], NECK[1] + HEAD.0, 0.0);
    let torso = bones[Seg::Torso as usize];
    commands.spawn((Lamp(root), light, ahead, ChildOf(torso)));
    let burn = MeshMaterial3d(kit.glow.clone());
    for boot in [bones[Seg::BootL as usize], bones[Seg::BootR as usize]] {
        let under = Transform::from_xyz(0.0, -ANKLE_RISE - 0.002, NOZZLE.1);
        let rim = under.with_scale(Vec3::splat(NOZZLE.0 * 0.85));
        let disc = (Mesh3d(looks.disc.clone()), burn.clone(), rim);
        commands.spawn((disc, Visibility::default(), NotShadowCaster, ChildOf(boot)));
        let plume = (Plume(root), Mesh3d(looks.cone.clone()), burn.clone(), under);
        commands.spawn((plume, Visibility::Hidden, NotShadowCaster, ChildOf(boot)));
    }
}

/// Spawns the three panels of fabric under `root`, folded and hidden. Each body drapes its own
/// meshes; the material is shared.
fn cloth(commands: &mut Commands, stock: &mut Stock, looks: &Looks, root: Entity) {
    for panel in Panel::ALL {
        let sheet = (
            panel,
            Mesh3d(stock.meshes.add(fabric())),
            MeshMaterial3d(looks.cloth.clone()),
            Visibility::Hidden,
        );
        commands.spawn((sheet, NoFrustumCulling, ChildOf(root)));
    }
}

/// Spawns the look of a suited body, with no player and no controller, and returns its root: the
/// segments from the shared `looks`, the visor, the lamp, the fabric and the plumes, posed
/// every frame from the [`AvatarPose`] on the root. Whatever writes that pose drives the body:
/// the controller of the player at this machine, or a pose received from somewhere else.
///
/// The root is made a child of `parent` when one is given, and is despawned with it.
pub fn puppet(
    commands: &mut Commands,
    stock: &mut Stock,
    looks: &Looks,
    parent: Option<Entity>,
) -> Entity {
    let kit = kit(stock);
    let body = (
        Avatar,
        AvatarPose::default(),
        Anim::default(),
        Kick::default(),
        Footfall::default(),
        Outfit::default(),
        Transform::default(),
        Visibility::default(),
    );
    let root = commands.spawn((Name::new("Avatar"), body)).id();
    if let Some(parent) = parent {
        commands.entity(root).insert(ChildOf(parent));
    }
    let bones = bones(commands, looks, root);
    glows(commands, looks, &kit, (root, &bones));
    cloth(commands, stock, looks, root);
    commands.entity(root).insert((kit, Skeleton(bones)));
    root
}

/// Gives every player that has no body one, as its child, from the shared look, which is
/// built on the first call. A body is despawned with its player.
pub fn spawn(
    mut commands: Commands,
    mut stock: Stock,
    looks: Option<Res<Looks>>,
    players: Query<Entity, With<Player>>,
    existing: Query<&ChildOf, With<Avatar>>,
) {
    let bare = |player: &Entity| !existing.iter().any(|body| body.parent() == *player);
    if !players.iter().any(|player| bare(&player)) {
        return;
    }
    let had = looks.is_some();
    let looks = match looks {
        Some(looks) => looks.clone(),
        None => Looks::new(&mut stock.meshes, &mut stock.materials),
    };
    for player in players.iter().filter(bare) {
        puppet(&mut commands, &mut stock, &looks, Some(player));
    }
    if !had {
        commands.insert_resource(looks);
    }
}

/// Registers only what dresses, poses and paints the bodies, for a studio with no game around it:
/// the probe uses it to look at the body alone, in armour or bare.
pub fn studio(app: &mut App) {
    let dress = fit.run_if(resource_exists::<Looks>);
    app.add_systems(Update, (dress, animate, wings, boots, lamp).chain());
}
