//! The blows of this robot on the robots of the others: the path a blade swept since last frame is
//! met against the plates of a puppet, posed as it is drawn, and the first plate it touches takes a
//! blow, times the motion value of the move, on its player, who hurts and is pushed by it as by an
//! animal. The puppet staggers on this screen at once, from the same push, the swing is heard by
//! everyone, and the hit is told as a [`combat::Hit`] for the pause, the camera and the sparks.

use abstractions_net::log::PlayerId;
use abstractions_net::wire::Blow as Told;
use bevy::math::Vec2;
use bevy::prelude::*;

use super::codec::struck_of;
use super::hits::upright;
use crate::audio::{Body, Impact, Outer};
use crate::avatar::Anim;
use crate::avatar::hurt::{Reel, capacity, hurtboxes, impulse, reel};
use crate::avatar::strike::tune::REACH_PAD;
use crate::avatar::strike::{Act, Held, Strike, landed};
use crate::combat::{self, Blow, Capsule, Contact, Weight, sweep};
use crate::craft::build::{Intent, Mode, mass};
use crate::fauna::senses::tune::ROBOT_KG;
use crate::net::hunt::hooks;
use crate::net::link::Link;
use crate::net::state::Remote;
use crate::net::state::Remotes;
use crate::space::Anchor;

/// The puppets of the robots of the others, placed and posed.
type Puppets<'w, 's> = Query<'w, 's, (&'static GlobalTransform, &'static Anim), With<Remote>>;

/// Returns where the blade that moved from `was` to `now`, as thick as twice `pad`, first meets one
/// of `plates`: of two met, the one met earlier in the move.
pub fn meet(plates: &[Capsule], (was, now): ([Vec3; 2], [Vec3; 2]), pad: f32) -> Option<Contact> {
    plates
        .iter()
        .filter_map(|plate| sweep(was, now, plate, pad))
        .min_by(|a, b| a.share.total_cmp(&b.share))
}

/// Returns the puppet of a robot the blade swept from `was` to `now` meets, with its player, its
/// place and the contact.
fn struck(
    (remotes, puppets): (&Remotes, &Puppets),
    stroke: ([Vec3; 2], [Vec3; 2]),
    pad: f32,
) -> Option<(PlayerId, Entity, GlobalTransform, Contact)> {
    remotes.robots.iter().find_map(|(player, track)| {
        let puppet = track.puppet?;
        let (body, anim) = puppets.get(puppet).ok()?;
        let plates = hurtboxes(&body.compute_transform(), anim);
        Some((*player, puppet, *body, meet(&plates, stroke, pad)?))
    })
}

/// Returns the sound of the blade of `held` on the robot plate at `at`, as the blow `told` carries.
fn ring(held: &Held, told: &Told, at: Vec3) -> Impact {
    let head = &held.build.head;
    let outer = Outer::RobotPlate;
    Impact {
        at,
        joules: told.joules,
        cut: told.cut,
        outer,
        struck: struck_of(outer),
        tool: Body {
            stiffness: head.material.stiffness,
            mass: head.mass,
        },
        deflected: false,
    }
}

/// Returns the blow of `held` that reaches `at` with the blade `now`, going `along`, on `victim`,
/// its energy times the motion value `motion` of the move.
fn blow_of(
    held: &Held,
    (now, along, at): ([Vec3; 2], Vec3, Vec3),
    (victim, anchor, body): (PlayerId, &Anchor, &GlobalTransform),
    motion: f32,
) -> Told {
    let (hit, _) = landed(held, now, at);
    let joules = hit.energy * motion;
    let turn = upright(anchor, body.translation()).inverse();
    let tool = mass(&held.build.pieces()).max(f32::EPSILON);
    Told {
        victim,
        at: (turn * (at - body.translation())).to_array(),
        joules,
        cut: hit.mode != Mode::Blunt,
        dir: (turn * along).to_array(),
        momentum: (2.0 * tool * joules).sqrt(),
        kind: match hit.mode {
            Mode::Slash => Blow::Slash,
            Mode::Stab => Blow::Pierce,
            Mode::Blunt => Blow::Blunt,
        }
        .code(),
    }
}

/// Returns the stagger a blow of `momentum` going `along`, in render space, gives the puppet at
/// `body`.
fn stagger(along: Vec3, momentum: f32, body: &GlobalTransform) -> Option<Reel> {
    let local = body.rotation().inverse() * along;
    let speed = impulse(momentum, ROBOT_KG);
    reel(speed, capacity(0.0, false), Vec2::new(local.x, -local.z))
}

/// Returns the hit of `by` on `on` the blow `told` of a tool held as `intent` makes at `met`,
/// staggering it when `broke`.
fn told(
    (by, on): (Entity, Entity),
    (told, intent): (&Told, Intent),
    met: &Contact,
    broke: bool,
) -> combat::Hit {
    let blow = match intent {
        Intent::Cut => combat::Blow::Slash,
        Intent::Pierce | Intent::Throw => combat::Blow::Pierce,
        Intent::Crush => combat::Blow::Blunt,
    };
    combat::Hit {
        by,
        on,
        at: met.at,
        normal: met.normal,
        blow,
        weight: Weight::of(told.joules),
        joules: told.joules,
        guarded: false,
        broke,
        killed: false,
    }
}

/// Lands the swing of every robot of this machine whose blade swept into the body of another
/// player's robot since last frame.
pub fn duel(
    (mut link, mut sounds, mut hits): (
        ResMut<Link>,
        MessageWriter<Impact>,
        MessageWriter<combat::Hit>,
    ),
    (anchor, remotes): (Res<Anchor>, Res<Remotes>),
    mut bodies: Query<(Entity, &GlobalTransform, &mut Strike, &Held), Without<Remote>>,
    puppets: Puppets,
    mut commands: Commands,
) {
    for (by, placed, mut strike, held) in &mut bodies {
        if !matches!(strike.act, Act::Swing(_)) || strike.landed {
            continue;
        }
        let world = |pair: [Vec3; 2]| pair.map(|p| placed.transform_point(p));
        let (now, was) = (world(strike.blade[0]), world(strike.blade[1]));
        let pad = (held.build.head.size() / 2.0).max(REACH_PAD);
        let Some((victim, puppet, body, met)) = struck((&remotes, &puppets), (was, now), pad)
        else {
            continue;
        };
        strike.landed = true;
        let along = (now[1] - was[1]).normalize_or_zero();
        let motion = strike.chain.row().motion();
        let blow = blow_of(held, (now, along, met.at), (victim, &anchor, &body), motion);
        sounds.write(ring(held, &blow, met.at));
        let reel = stagger(along, blow.momentum, &body);
        hits.write(told(
            (by, puppet),
            (&blow, held.style.intent()),
            &met,
            reel.is_some(),
        ));
        if let Some(reel) = reel {
            commands.entity(puppet).insert(reel);
        }
        hooks::send_blow(&mut link, blow);
    }
}
