//! Real-time skeletal pose driver mapping the procedural [`Bone`] hierarchy onto the GPU-skinned
//! `avatar.glb` armature joints and syncing first-person head visibility.

use bevy::app::Propagate;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;

use super::SkinnedRoot;
use crate::avatar::Avatar;
use crate::avatar::animate::{Bone, Skeleton};
use crate::avatar::rig::{SEGS, Seg};
use crate::avatar::tune::PELVIS;

/// Mapping from procedural [`Seg`] joints to their named bones in `avatar.glb`.
const BONES: [(Seg, &str); 13] = [
    (Seg::Pelvis, "pelvis_02"),
    (Seg::Torso, "spine_01_03"),
    (Seg::Head, "head_07"),
    (Seg::UpperArmL, "upperarm_l_09"),
    (Seg::UpperArmR, "upperarm_r_030"),
    (Seg::ForearmL, "lowerarm_l_011"),
    (Seg::ForearmR, "lowerarm_r_032"),
    (Seg::ThighL, "thigh_l_059"),
    (Seg::ThighR, "thigh_r_053"),
    (Seg::ShinL, "calf_l_061"),
    (Seg::ShinR, "calf_r_055"),
    (Seg::BootL, "foot_l_063"),
    (Seg::BootR, "foot_r_057"),
];

/// Mesh node names belonging to the helmet/head that hide in first-person view.
const HEAD_MESHES: [&str; 3] = ["Helmet_Helmet_0", "Helmet_Glass_0", "Object_9"];

/// One bound armature joint with its rest-pose rotations for axis-independent retargeting.
#[derive(Debug, Clone, Copy)]
pub(super) struct JointBinding {
    /// Procedural segment whose live rotation drives this joint.
    seg: Seg,
    /// Spawned glTF joint entity.
    entity: Entity,
    /// Rest local rotation of `entity` in its parent's frame.
    rest_local: Quat,
    /// Accumulated rest rotation of `entity`'s parent in [`Avatar`] root space.
    parent_rest: Quat,
}

/// Discovered joint bindings and head mesh entities for one spawned skinned avatar scene.
#[derive(Component, Debug, Default)]
pub(super) struct SkinnedRig {
    /// Bound skeleton joints driven every frame.
    joints: Vec<JointBinding>,
    /// Helmet, visor and head mesh entities hidden in first-person view.
    head_meshes: Vec<Entity>,
}

/// Read-only query over spawned glTF scene descendants used by [`bind_rigs`].
type SceneNodes<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Name>,
        &'static Transform,
        Option<&'static Children>,
    ),
>;

/// Returns the rest-pose alignment offset in [`Avatar`] space that brings the model's A-pose
/// limbs into the straight-down neutral pose expected by [`crate::avatar::rig`].
fn rest_offset(seg: Seg) -> Quat {
    match seg {
        Seg::UpperArmL => Quat::from_rotation_z(34.0_f32.to_radians()),
        Seg::UpperArmR => Quat::from_rotation_z(-34.0_f32.to_radians()),
        Seg::ForearmL => Quat::from_rotation_z(8.0_f32.to_radians()),
        Seg::ForearmR => Quat::from_rotation_z(-8.0_f32.to_radians()),
        Seg::ThighL => Quat::from_rotation_z(5.0_f32.to_radians()),
        Seg::ThighR => Quat::from_rotation_z(-5.0_f32.to_radians()),
        _ => Quat::IDENTITY,
    }
}

/// Records a single scene node as a skeleton joint or first-person head mesh if its name matches.
fn bind_node(
    entity: Entity,
    label: &str,
    rest_local: Quat,
    parent_rest: Quat,
    rig: &mut SkinnedRig,
) {
    if let Some((seg, _)) = BONES.iter().find(|(_, bone)| *bone == label) {
        rig.joints.push(JointBinding {
            seg: *seg,
            entity,
            rest_local,
            parent_rest,
        });
    }
    if HEAD_MESHES.contains(&label) {
        rig.head_meshes.push(entity);
    }
}

/// Recursively collects bound skeleton joints and head meshes under `children`.
fn collect_rig(children: &Children, parent_rest: Quat, nodes: &SceneNodes, rig: &mut SkinnedRig) {
    for child in children.iter() {
        let Ok((name, transform, grandchildren)) = nodes.get(child) else {
            continue;
        };
        if let Some(label) = name.map(Name::as_str) {
            bind_node(child, label, transform.rotation, parent_rest, rig);
        }
        if let Some(sub) = grandchildren {
            collect_rig(sub, parent_rest * transform.rotation, nodes, rig);
        }
    }
}

/// Discovers and binds the spawned glTF armature joints under each newly loaded [`SkinnedRoot`].
pub(super) fn bind_rigs(
    mut commands: Commands,
    roots: Query<(Entity, &Children), (With<SkinnedRoot>, Without<SkinnedRig>)>,
    nodes: SceneNodes,
) {
    for (root, children) in &roots {
        let mut rig = SkinnedRig::default();
        collect_rig(children, Quat::IDENTITY, &nodes, &mut rig);
        if !rig.joints.is_empty() {
            commands.entity(root).insert(rig);
        }
    }
}

/// Samples all 15 procedural bone rotations and the pelvis shift from `skeleton`.
fn sample_skeleton(
    skeleton: &Skeleton,
    transforms: &Query<&mut Transform>,
) -> ([Quat; SEGS], Vec3) {
    let mut rots = [Quat::IDENTITY; SEGS];
    for (i, &bone) in skeleton.0.iter().enumerate() {
        if let Ok(tf) = transforms.get(bone) {
            rots[i] = tf.rotation;
        }
    }
    let shift = transforms
        .get(skeleton.0[Seg::Pelvis as usize])
        .map_or(Vec3::ZERO, |tf| tf.translation - Vec3::from_array(PELVIS));
    (rots, shift)
}

/// Returns the accumulated A-pose alignment offset of `seg`'s parent limb so child rotations
/// (elbows, knees, ankles) act in straight-down anatomical axes rather than the tilted A-pose.
fn parent_offset(seg: Seg) -> Quat {
    match seg {
        Seg::ForearmL => rest_offset(Seg::UpperArmL),
        Seg::ForearmR => rest_offset(Seg::UpperArmR),
        Seg::ShinL | Seg::BootL => rest_offset(Seg::ThighL),
        Seg::ShinR | Seg::BootR => rest_offset(Seg::ThighR),
        _ => Quat::IDENTITY,
    }
}

/// Applies the live visibility of `head` (hidden or mirror-only in first person) to `head_meshes`.
fn sync_head_vis(
    head: Entity,
    head_meshes: &[Entity],
    head_state: &Query<(&Visibility, Option<&Propagate<RenderLayers>>), With<Bone>>,
    visibilities: &mut Query<&mut Visibility, Without<Bone>>,
) {
    let hide = head_state
        .get(head)
        .is_ok_and(|(v, layer)| *v == Visibility::Hidden || layer.is_some());
    let want = if hide {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for &mesh in head_meshes {
        if let Ok(mut vis) = visibilities.get_mut(mesh) {
            vis.set_if_neq(want);
        }
    }
}

/// Drives every bound [`SkinnedRig`] joint from its parent [`Avatar`]'s live procedural [`Bone`]
/// transforms and syncs first-person head mesh visibility.
pub(super) fn drive_rigs(
    avatars: Query<&Skeleton, With<Avatar>>,
    rigs: Query<(Entity, &SkinnedRoot, &SkinnedRig)>,
    head_state: Query<(&Visibility, Option<&Propagate<RenderLayers>>), With<Bone>>,
    mut transforms: Query<&mut Transform>,
    mut visibilities: Query<&mut Visibility, Without<Bone>>,
) {
    for (root, SkinnedRoot(avatar), rig) in &rigs {
        let Ok(skeleton) = avatars.get(*avatar) else {
            continue;
        };
        let (rots, shift) = sample_skeleton(skeleton, &transforms);
        if let Ok(mut root_tf) = transforms.get_mut(root) {
            root_tf.translation = shift;
        }
        for joint in &rig.joints {
            let p_off = parent_offset(joint.seg);
            let delta = p_off.inverse() * rots[joint.seg as usize] * p_off * rest_offset(joint.seg);
            let local = joint.parent_rest.inverse() * delta * joint.parent_rest;
            if let Ok(mut tf) = transforms.get_mut(joint.entity) {
                tf.rotation = local * joint.rest_local;
            }
        }
        sync_head_vis(
            skeleton.0[Seg::Head as usize],
            &rig.head_meshes,
            &head_state,
            &mut visibilities,
        );
    }
}
