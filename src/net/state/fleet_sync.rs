//! Helper conversions for shared ship ownership sync: the local ship turned into a track, and a
//! track turned into the state the local ship takes.

use abstractions_net::wire::{self, ShipBody};
use bevy::prelude::*;

use super::bodies::{Bodies, star_of};
use super::draw::drop_puppet;
use super::frame::{Place, Pose};
use super::store::Tracked;
use super::track::{Remotes, Track};
use crate::ship::{Ship, SwapShip};
use crate::sim::PlayerId;
use crate::space::Frame;
use crate::universe::Universe;

/// Ambient scene data passed into fleet event handlers.
pub(super) struct Context<'a> {
    /// Player id assigned by the server.
    pub(super) you: Option<PlayerId>,
    /// Local ship state, when spawned.
    pub(super) local_ship: Option<&'a Ship>,
    /// Render frame of the player anchor.
    pub(super) anchor_frame: Option<Frame>,
    /// Universe for celestial conversions.
    pub(super) universe: Option<&'a Universe>,
    /// Current universe clock in seconds.
    pub(super) clock: f64,
    /// Local network clock in seconds.
    pub(super) local: f64,
}

/// Returns the wire body of local `ship`, once `converted` into the frame it is sent in.
fn body_of(ship: &Ship, converted: Pose) -> ShipBody {
    ShipBody {
        position: converted.pos,
        velocity: converted.vel.as_vec3(),
        rotation: converted.rot.as_quat(),
        throttle: ship.throttle as f32,
        gear: ship.gear as f32,
        damage: ship.damage as f32,
        landed: ship.landed,
        headlight: ship.headlight,
        ..ShipBody::default()
    }
}

/// Returns the game frame a remote ship in `frame` is shown in: its planet, or the anchor frame of
/// the system it flies in.
fn destination(frame: wire::Frame, anchor: Option<Frame>) -> Frame {
    match frame {
        wire::Frame::Surface(body) | wire::Frame::Around(body) => Frame::Surface(body),
        wire::Frame::System(star) => anchor.unwrap_or(Frame::System(star)),
    }
}

/// Seeds `remotes.ships[ship_id]` from local `ship` so swapping away or yielding never blinks.
pub(super) fn seed_track(
    ship_id: PlayerId,
    ship: &Ship,
    (commands, remotes, bodies): (&mut Commands, &mut Remotes, &mut Bodies),
    ctx: &Context<'_>,
) {
    if let Some(universe) = ctx.universe {
        bodies.sync(universe);
    }
    let from = Place::from(ship.frame);
    let Some(wire_frame) = bodies.choose((from, ship.pos), ship.landed, ctx.clock, star_of(from))
    else {
        return;
    };
    let pose = Pose {
        pos: ship.pos,
        vel: ship.vel,
        rot: ship.rot,
    };
    let Some(converted) = bodies.convert(pose, from, Place::from(wire_frame), ctx.clock) else {
        return;
    };
    let body = body_of(ship, converted);
    let mut track = Track::new(wire_frame);
    track.buffer.push(body.snap(ctx.clock), ctx.clock);
    track.latest = body;
    track.heard = ctx.local;
    if let Some(mut old) = remotes.ships.insert(ship_id, track) {
        drop_puppet(commands, &mut old);
    }
}

/// Builds `SwapShip` in a surface or target game frame from a remote `Track<ShipBody>`.
pub(super) fn extract_swap(
    ship_id: PlayerId,
    track: &mut Track<ShipBody>,
    bodies: &mut Bodies,
    ctx: &Context<'_>,
) -> SwapShip {
    if let Some(universe) = ctx.universe {
        bodies.sync(universe);
    }
    let (pos, vel, rot, state) = match track.buffer.sample(ctx.clock) {
        Some(v) => (v.position, v.newer.velocity, v.rotation, v.newer),
        None => {
            let s = track.latest;
            (s.position, s.velocity, s.rotation, s)
        }
    };
    let dest = destination(track.frame, ctx.anchor_frame);
    let raw = Pose {
        pos,
        vel: vel.as_dvec3(),
        rot: rot.as_dquat(),
    };
    let pose = bodies
        .convert(raw, Place::from(track.frame), Place::from(dest), ctx.clock)
        .unwrap_or(raw);
    SwapShip {
        ship: ship_id,
        frame: dest,
        pos: pose.pos,
        vel: pose.vel,
        rot: pose.rot,
        gear: f64::from(state.gear),
        damage: f64::from(state.damage),
        landed: state.landed,
        headlight: state.headlight,
    }
}
