//! The systems that play mining: every blow of the robot on a rock or on the face of the ground, the
//! digs it was refused, and the pieces it takes into the pack.

use bevy::prelude::*;

use super::super::ground::knock;
use super::super::kind::{Kind, Matter};
use super::super::pick::origin;
use super::super::rotor::Rotor;
use super::super::send;
use super::super::strike::Strike;
use super::super::tune::HAND_REACH;
use super::sound::{Stroke, class, hew, pickup, refused};
use super::{Mined, Struck};
use crate::audio::spatial::tune::HIT;
use crate::audio::spatial::{Listener, Sound};
use crate::audio::{Impact, Outer};
use crate::craft::pack::crack::Crack;
use crate::craft::pack::mode::{DigMode, Digging};
use crate::craft::pack::tier::{Breaker, breaker, mineral_tier, tool_tier};
use crate::craft::pack::{Foraged, HarvestTarget, Hewn, Knocked};
use crate::craft::{Burden, Held};

/// What a blow reads of the robot: the tool it holds, the crack under way and the mode of the dig.
type Robot<'w> = (
    Option<Res<'w, Held>>,
    Option<Res<'w, Crack>>,
    Option<Res<'w, Digging>>,
);

/// Where the sounds of mining go: the listener they are placed for, the seeds of the recipes and
/// the sounds of the world.
type Out<'w> = (
    Res<'w, Listener>,
    ResMut<'w, Rotor>,
    MessageWriter<'w, Sound>,
);

/// Returns how the robot of `robot` strikes at what `struck` names: the tier of its tool, its bare
/// hands, the stage of the crack under way, and the mode of the dig on the face of the ground.
fn stroke((held, crack, digging): &Robot, struck: Option<Struck>) -> Stroke {
    let held = held.as_deref();
    let dig = match (held, digging.as_deref()) {
        (Some(held), Some(digging)) if struck == Some(Struck::Face) => digging.of(held),
        _ => DigMode::Free,
    };
    Stroke {
        tier: held.map_or(0, tool_tier),
        hands: held.is_none_or(|held| breaker(held) == Breaker::Hands),
        stage: crack.as_deref().map_or(0, Crack::stage),
        dig,
        node: struck == Some(Struck::Rock { node: true }),
    }
}

/// Returns the clank of the knock `blow` of `stroke` when the tool is too soft for the stone of the
/// rock, or nothing when it bites: [`hew`] then sounds the blow.
fn soft(blow: &Knocked, stroke: &Stroke) -> Option<Strike> {
    let stone = blow.rock.stone()?;
    let kind = knock(stroke.tier, mineral_tier(stone));
    (kind == Kind::Clank).then(|| refused(class(stone), stroke))
}

/// Plays every blow of the robot on a rock or on the face of the ground, from where it landed, and
/// notes where it landed in [`Mined`]: a tool too soft for a rock clanks, and each judged blow sounds
/// as [`hew`] says, its seed new each time.
pub fn blows(
    (mut knocked, mut foraged, mut hewn): (
        MessageReader<Knocked>,
        MessageReader<Foraged>,
        MessageReader<Hewn>,
    ),
    (mut mined, time): (ResMut<Mined>, Res<Time>),
    robot: Robot,
    (listener, mut rotor, mut sounds): Out,
) {
    let now = time.elapsed_secs();
    for blow in knocked.read() {
        let node = blow.rock.stone.is_some();
        mined.mark(blow.at, now, Struck::Rock { node });
        if let Some(strike) = soft(blow, &stroke(&robot, None)) {
            send(
                &mut sounds,
                rotor.seed(strike),
                origin(&listener, blow.at, HIT.0),
            );
        }
    }
    let faces = foraged
        .read()
        .filter(|f| matches!(f.target, HarvestTarget::Face | HarvestTarget::Ground));
    for face in faces {
        mined.mark(face.at, now, Struck::Face);
    }
    for blow in hewn.read() {
        let stroke = stroke(&robot, mined.near(blow.at, now));
        for strike in hew(blow, &stroke).into_iter().flatten() {
            send(
                &mut sounds,
                rotor.seed(strike),
                origin(&listener, blow.at, HIT.0),
            );
        }
    }
}

/// Plays the clank of every dig of the robot that was refused: the game glances such a blow off the
/// ground it may not open, at a place [`blows`] noted.
pub fn refusals(
    mut impacts: MessageReader<Impact>,
    (mined, time): (Res<Mined>, Res<Time>),
    robot: Robot,
    (listener, mut rotor, mut sounds): Out,
) {
    let now = time.elapsed_secs();
    let glanced = impacts
        .read()
        .filter(|impact| impact.deflected && impact.outer == Outer::Ground);
    for impact in glanced {
        let Some(struck) = mined.near(impact.at, now) else {
            continue;
        };
        let strike = refused(Matter::Stone, &stroke(&robot, Some(struck)));
        send(
            &mut sounds,
            rotor.seed(strike),
            origin(&listener, impact.at, HIT.0),
        );
    }
}

/// Plays a piece taken into the pack, held to the body of the robot, when the pack grew by a piece
/// since it was last weighed. The first weighing only sets the mark.
pub fn pickups(
    burden: Res<Burden>,
    mut last: Local<Option<f32>>,
    (listener, mut rotor, mut sounds): Out,
) {
    let gained = last.replace(burden.load).map(|was| burden.load - was);
    let (Some(strike), Some(body)) = (gained.and_then(pickup), listener.body) else {
        return;
    };
    send(
        &mut sounds,
        rotor.seed(strike),
        origin(&listener, body, HAND_REACH),
    );
}
