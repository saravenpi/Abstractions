//! The tool drawn in the hands: the model of its figure with the skin of its head, the grip in the
//! right hand and the shaft along the axis of the strike, or slung over the back while stowed.

use bevy::prelude::*;

use super::super::animate::Anim;
use super::super::own::Own;
use super::super::rig::{Seg, globals};
use super::super::show::Shown;
use super::super::tune::SHOULDER;
use super::act::{Act, Strike};
use super::drawn::model;
use super::feel::tune::{SLING, SLING_AXIS};
use super::held::Held;
use super::layer::Layer;
use super::tune::HAND_GRIP;
use crate::craft::build::Build;
use crate::craft::model::mesh::{Paints, dress, paints};

/// Colour of the head of a drawn tool, as sRGB: the trail of a swing takes a share of it.
pub const HEAD: [f32; 3] = [0.32, 0.32, 0.34];

/// The materials every drawn tool shares.
#[derive(Resource, Debug, Clone)]
pub struct Kit {
    /// The material of each finish of a model: matte, metal and crystal.
    pub paint: Paints,
}

/// The drawn tool of a body, on its root.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wielded(pub Entity);

/// Returns the kit, made once.
pub fn kit(materials: &mut Assets<StandardMaterial>) -> Kit {
    Kit {
        paint: paints(materials),
    }
}

/// Spawns the drawn tool of `build` under `parent` and returns its root, its model moved `shift`
/// along its shaft.
pub fn tool(
    commands: &mut Commands,
    kit: &Kit,
    build: &Build,
    parent: Option<Entity>,
    shift: f32,
) -> Entity {
    let root = commands
        .spawn((
            Name::new("Tool"),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    dress(commands, root, model(build, shift), kit.paint.clone());
    if let Some(parent) = parent {
        commands.entity(root).insert(ChildOf(parent));
    }
    root
}

/// The drawn tool's kit and the stores of meshes and materials it is built in.
type Stores<'w> = (Option<Res<'w, Kit>>, ResMut<'w, Assets<StandardMaterial>>);

/// Draws the tool of every body whose held item is new or changed, in place of the one drawn
/// before, and takes the drawn tool away from every body whose hands are empty.
pub fn wield(
    mut commands: Commands,
    (kit, mut materials): Stores,
    held: Query<(Entity, &Held, Option<&Wielded>), Changed<Held>>,
    empty: Query<(Entity, &Wielded), Without<Held>>,
) {
    for (body, wielded) in &empty {
        commands.entity(wielded.0).despawn();
        commands.entity(body).remove::<Wielded>();
    }
    if held.is_empty() {
        return;
    }
    let kit = kit.map_or_else(|| kit_new(&mut materials, &mut commands), |kit| kit.clone());
    for (body, item, before) in &held {
        if let Some(before) = before {
            commands.entity(before.0).despawn();
        }
        let drawn = tool(&mut commands, &kit, &item.build, Some(body), 0.0);
        commands.entity(body).insert(Wielded(drawn));
    }
}

/// Returns a new kit and keeps it as a resource.
fn kit_new(materials: &mut Assets<StandardMaterial>, commands: &mut Commands) -> Kit {
    let made = kit(materials);
    commands.insert_resource(made.clone());
    made
}

/// Returns where the grip of a tool is and which way it points in the frame of the body, from the
/// bones `bones` of the body: in the right hand along the axis of the `layer` while `out`, else
/// slung over the back.
pub(super) fn grip(bones: &[Transform], layer: &Layer, out: bool) -> (Vec3, Vec3) {
    let (torso, hand) = (bones[Seg::Torso as usize], bones[Seg::HandR as usize]);
    match out {
        true => (
            hand.transform_point(Vec3::new(0.0, -HAND_GRIP, 0.0)),
            layer
                .aim
                .unwrap_or(torso.rotation * layer.axis)
                .normalize_or(Vec3::NEG_Z),
        ),
        false => (
            torso.transform_point(Vec3::from_array(SLING)),
            (torso.rotation * Vec3::from_array(SLING_AXIS)).normalize_or(Vec3::Y),
        ),
    }
}

/// Returns the turn that lays the shaft of a tool along `axis` and its edge, local +X, along the
/// way the tip `moved`, so a swung axe, hammer or knife leads with its cutting side. A tool that
/// does not move, is stowed or moves along its shaft keeps the shortest turn onto `axis`.
fn edge_up(axis: Vec3, moved: Vec3, out: bool) -> Quat {
    let lead = moved.reject_from(axis);
    if !out || lead.length() < 0.015 {
        return Quat::from_rotation_arc(Vec3::Y, axis);
    }
    let x = lead.normalize();
    Quat::from_mat3(&Mat3::from_cols(x, axis, x.cross(axis)))
}

/// Puts the drawn tool of every body in its right hand along the axis of its strike, or slung over
/// its back while stowed, and keeps the grip and the tip of this frame and the last in its strike.
/// A tool slung on the local body is hidden in first person, where it would fill the view.
pub fn place(
    mut bodies: Query<(Entity, &Anim, &mut Strike, &Held, &Wielded, &Layer)>,
    mut tools: Query<(&mut Transform, &mut Visibility)>,
    (shown, own): (Res<Shown>, Own),
) {
    let mine = own.body().map(|(_, body)| body);
    for (body, anim, mut strike, held, wielded, layer) in &mut bodies {
        let bones = globals(&anim.pose);
        let (grip, axis) = grip(&bones, layer, held.out);
        strike.blade = [[grip, grip + axis * held.build.reach()], strike.blade[0]];
        let shoulder = bones[Seg::Torso as usize].transform_point(Vec3::from_array(SHOULDER));
        strike.shoulder = [shoulder, strike.shoulder[0]];
        let Ok((mut transform, mut drawn)) = tools.get_mut(wielded.0) else {
            continue;
        };
        let moved = match strike.act {
            Act::Windup(_) => strike.blade[1][1] - strike.blade[0][1],
            Act::Recover(_) => Vec3::ZERO,
            _ => strike.blade[0][1] - strike.blade[1][1],
        };
        *transform =
            Transform::from_translation(grip).with_rotation(edge_up(axis, moved, held.out));
        let hidden = !held.out && mine == Some(body) && *shown != Shown::Full;
        drawn.set_if_neq(match hidden {
            false => Visibility::Inherited,
            true => Visibility::Hidden,
        });
    }
}
