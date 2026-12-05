//! Drawing: every thing within [`DRAW`] metres of the robot lies as a real object at its place, the
//! model the hand holds and the pack draws, on its side, with a collider, resting on the ground.
//! What lies farther stays stored and is not drawn.

use std::f64::consts::TAU;

use abstractions_net::wire::Lying;
use avian3d::prelude::*;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use super::tune::{DRAW, HEAP_SIDE, REACH, THIN};
use super::{Ground, Thing, codec};
use crate::avatar::strike::drawn::model;
use crate::avatar::strike::{Kit, kit};
use crate::craft::gun::mesh::gun_tris;
use crate::craft::model::mesh::dress;
use crate::craft::model::{Fit, Tri, bounds, set};
use crate::craft::ui::models::ItemPreview;
use crate::player::{Aimable, Player, Verb};
use crate::screens::Screen;
use crate::space::{Anchor, Frame, Placed};
use crate::universe::BodyId;

/// A thing of the ground drawn in the world.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Lies {
    /// Its id in the ground.
    pub id: u64,
    /// Its mass in kilograms, as drawn.
    pub mass: f32,
    /// The plain word for it.
    pub name: &'static str,
    /// Height of its middle over the ground it lies on, in metres.
    pub rise: f32,
}

/// Returns the model of `thing` as it is held, the turn that lays it down, and for a heap how wide
/// it is: the cube of its volume. Nothing for a tool that lost a material.
fn held(thing: &Thing) -> Option<(Vec<Tri>, Quat, Option<f32>)> {
    let quarter = std::f32::consts::FRAC_PI_2;
    Some(match thing {
        Thing::Tool(item) => (
            model(&item.build()?, 0.0),
            Quat::from_rotation_x(quarter),
            None,
        ),
        Thing::Gun(gun) => (
            gun_tris(gun.kind, gun.barrel),
            Quat::from_rotation_z(quarter),
            None,
        ),
        Thing::Heap(stack) => {
            let volume = stack.mass / stack.material.density.max(1.0);
            let side = volume.cbrt().clamp(HEAP_SIDE.0, HEAP_SIDE.1);
            let tris = ItemPreview::from_stuff(&stack.stuff).tris();
            (tris, Quat::IDENTITY, Some(side))
        }
    })
}

/// Returns the model of `thing` as it lies, its middle at the origin, and its size in metres
/// across, up and along: a tool flat along its shaft, a gun on its side, a heap as wide as the cube
/// of its volume. Nothing for a tool that lost a material.
pub(super) fn lain(thing: &Thing) -> Option<(Vec<Tri>, Vec3)> {
    let (mut tris, rot, wide) = held(thing)?;
    set(&mut tris, &Fit::turned(rot, Vec3::ZERO));
    let (lo, hi) = bounds(&tris);
    let scale = wide.map_or(1.0, |side| side / (hi - lo).max_element().max(1e-3));
    set(
        &mut tris,
        &Fit::sized(Vec3::splat(scale), -(lo + hi) * 0.5 * scale),
    );
    Some((tris, ((hi - lo) * scale).max(Vec3::splat(THIN))))
}

/// Returns the size of `thing` as it lies, in metres across, up and along.
pub(super) fn extent(thing: &Thing) -> Option<Vec3> {
    lain(thing).map(|(_, size)| size)
}

/// Returns how `lying` is turned in the frame of its body: upright on the ground, spun about the
/// local up by an angle its id gives, so that things put down together do not all line up.
fn turn(anchor: &Anchor, lying: &Lying) -> DQuat {
    let up = match anchor.flat {
        true => DVec3::Y,
        false => DVec3::from(lying.at).normalize_or(DVec3::Y),
    };
    let spin = (lying.id as f64 * 2.399_963).rem_euclid(TAU);
    DQuat::from_rotation_arc(DVec3::Y, up) * DQuat::from_rotation_y(spin)
}

/// Spawns `thing`, the thing of `lying`, drawn from `kit`, resting on the ground where it lies.
fn raise(commands: &mut Commands, kit: &Kit, (lying, thing): (&Lying, Thing), anchor: &Anchor) {
    let Some((tris, size)) = lain(&thing) else {
        return;
    };
    let rot = turn(anchor, lying);
    let pos = DVec3::from(lying.at) + rot * DVec3::Y * f64::from(size.y * 0.5);
    let shown = Transform {
        translation: anchor.to_render(pos),
        rotation: anchor.rotation_to_render(rot),
        scale: Vec3::ONE,
    };
    let lies = Lies {
        id: lying.id,
        mass: lying.mass,
        name: codec::word(&thing),
        rise: size.y * 0.5,
    };
    let solid = (RigidBody::Static, Collider::cuboid(size.x, size.y, size.z));
    let marks = (
        lies,
        Aimable::new(Verb::Take).within(REACH),
        Name::new("On the ground"),
        DespawnOnExit(Screen::Gameplay),
    );
    let placed = (Placed { pos, rot }, shown, Visibility::default());
    let root = commands.spawn((marks, placed, solid)).id();
    dress(commands, root, tris, kit.paint.clone());
}

/// Returns true when `lying` lies on the body of `here` within `reach` metres of the robot there.
fn near(lying: &Lying, here: Option<(BodyId, DVec3)>, reach: f64) -> bool {
    here.is_some_and(|(body, me)| lying.body == body && DVec3::from(lying.at).distance(me) < reach)
}

/// The kit of drawn tools, when it is made, and the store it is made in.
type Stores<'w> = (Option<Res<'w, Kit>>, ResMut<'w, Assets<StandardMaterial>>);

/// The robot, and what is drawn on the ground already.
type Seen<'w, 's> = (
    Query<'w, 's, &'static Transform, With<Player>>,
    Query<'w, 's, (Entity, &'static Lies)>,
);

/// Draws what lies within [`DRAW`] metres of the robot and is not drawn yet, and takes away what
/// was taken, changed or left behind: farther than a quarter more, or on another body.
pub(super) fn show(
    mut commands: Commands,
    (ground, anchor): (Res<Ground>, Res<Anchor>),
    (shown, mut materials): Stores,
    (robot, drawn): Seen,
    mut ids: Local<Vec<u64>>,
) {
    let here = match (anchor.frame, robot.single()) {
        (Frame::Surface(body), Ok(at)) => Some((body, anchor.to_frame(at.translation))),
        _ => None,
    };
    ids.clear();
    for (entity, lies) in &drawn {
        let same = |l: &&Lying| (l.mass - lies.mass).abs() < 1e-6 && near(l, here, DRAW * 1.25);
        match ground.pile.get(lies.id).filter(same) {
            Some(_) => ids.push(lies.id),
            None => commands.entity(entity).despawn(),
        }
    }
    let fresh = ground.pile.lying.iter();
    let fresh = fresh.filter(|l| near(l, here, DRAW) && !ids.contains(&l.id));
    let mut made = shown.map(|kit| (*kit).clone());
    let had = made.is_some();
    for lying in fresh {
        let Some(thing) = codec::thing(lying) else {
            continue;
        };
        let paints = made.get_or_insert_with(|| kit(&mut materials));
        raise(&mut commands, paints, (lying, thing), &anchor);
    }
    if let Some(made) = made.filter(|_| !had) {
        commands.insert_resource(made);
    }
}
