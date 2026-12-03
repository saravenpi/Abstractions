//! The blows between robots and the axes they travel in. The blows of the others on the robot of this
//! player each arrive as the blow of an animal does, in render space, so the harm, the shove and the
//! stagger run the same code. The blows the rounds and the bursts of this machine land on the others
//! go out in the axes of the network, as a swing's do.

use abstractions_net::wire;
use abstractions_net::wire::Blow as Told;
use bevy::math::{DQuat, DVec3};
use bevy::prelude::*;

use crate::avatar::Own;
use crate::avatar::blow::Blow;
use crate::craft::gun::RobotStruck;
use crate::net::hunt::hooks::{self, Echoes};
use crate::net::link::Link;
use crate::player::Player;
use crate::space::{Anchor, up};

/// Returns the turn from the axes of the network, whose Y is the local up, to render space at `at`.
pub fn upright(anchor: &Anchor, at: Vec3) -> Quat {
    let normal = up(anchor, at).as_dvec3().normalize_or(DVec3::Y);
    DQuat::from_rotation_arc(DVec3::Y, normal).as_quat()
}

/// Returns the kind of the blow `told`: the one it names, or a slash or a blunt blow by its edge
/// when it names none this game knows.
pub fn kind_of(told: &wire::Blow) -> crate::combat::Blow {
    crate::combat::Blow::of_code(told.kind).unwrap_or(match told.cut {
        true => crate::combat::Blow::Slash,
        false => crate::combat::Blow::Blunt,
    })
}

/// Returns `dir`, given in render space at `at`, in the axes of the network, whose Y is the local up
/// there. Every blow sent to another player goes through it.
pub fn net_axes(anchor: &Anchor, at: Vec3, dir: Vec3) -> [f32; 3] {
    (upright(anchor, at).inverse() * dir).to_array()
}

/// Returns the round or the burst `blow` as the network tells it, in the axes of the body it struck.
pub fn told(anchor: &Anchor, blow: &RobotStruck) -> Told {
    Told {
        victim: blow.victim,
        at: net_axes(anchor, blow.body, blow.at - blow.body),
        joules: blow.joules,
        cut: blow.cut,
        dir: net_axes(anchor, blow.body, blow.dir),
        momentum: blow.momentum,
        kind: blow.kind.code(),
    }
}

/// Tells the server the blows the rounds and the bursts of this machine landed on the robots of the
/// others.
pub fn relay(mut struck: MessageReader<RobotStruck>, anchor: Res<Anchor>, mut link: ResMut<Link>) {
    for blow in struck.read() {
        hooks::send_blow(&mut link, told(&anchor, blow));
    }
}

/// Lets the blows the others landed on this robot hurt and push it.
pub fn play(
    mut echoes: ResMut<Echoes>,
    (anchor, own): (Res<Anchor>, Own),
    players: Query<&Transform, With<Player>>,
    mut blows: MessageWriter<Blow>,
) {
    let told = std::mem::take(&mut echoes.blows);
    let Some(at) = own.body().and_then(|(player, _)| players.get(player).ok()) else {
        return;
    };
    let turn = upright(&anchor, at.translation);
    for (_, blow) in told {
        blows.write(Blow {
            at: at.translation + turn * Vec3::from(blow.at),
            joules: blow.joules,
            cut: blow.cut,
            dir: (turn * Vec3::from(blow.dir)).normalize_or_zero(),
            momentum: blow.momentum,
            by: None,
            kind: kind_of(&blow),
            parryable: false,
        });
    }
}
