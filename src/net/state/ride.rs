//! Riding as a passenger: the ship of this machine is a copy of the ship the player sits in,
//! moved each frame from the records of its pilot. The passenger gives it nothing: no helm, no
//! drive and no flight step runs on the copy. Its frame changes still do, on the pose written
//! here, so the passenger goes from the ground to space, to another star and through a warp
//! with the ship, and the body of the player sits in the copy, not where it last stood.

use abstractions_net::jitter::View;
use abstractions_net::wire::{self, ShipBody, WARP_ACTIVE, WARP_SPOOLING};
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::bodies::{Bodies, star_of};
use super::draw::moment;
use super::frame::{Place, Pose};
use super::track::Remotes;
use crate::ship::{Fleet, Helm, Pace, SPOOL_TIME, Ship, Warp};
use crate::space::{Clock, Frame};
use crate::universe::Universe;

/// Shortest frame time a warp speed is measured over, in seconds.
const SHORTEST: f64 = 1.0e-3;

/// Run condition: the player at this machine rides a ship as its passenger.
pub fn riding(fleet: Option<Res<Fleet>>) -> bool {
    fleet.is_some_and(|fleet| fleet.riding.is_some())
}

/// What the copy is written from and into, besides the ship.
#[derive(SystemParam)]
pub struct Cabin<'w> {
    /// Which ship the player rides.
    fleet: Res<'w, Fleet>,
    /// Universe time, the clock of the records.
    clock: Res<'w, Clock>,
    /// Frame time.
    time: Res<'w, Time>,
    /// The universe the bodies are looked up in.
    universe: Option<Res<'w, Universe>>,
    /// The helm, which shows the stick of the pilot.
    helm: ResMut<'w, Helm>,
    /// The bookkeeping of the flight steps, of which the copy takes none.
    pace: ResMut<'w, Pace>,
}

impl Cabin<'_> {
    /// Shows the stick of the pilot, pitch up then roll left, on the helm of the copy, and
    /// books that the copy took no flight step.
    fn hold(&mut self, [pitch, roll]: [f32; 2]) {
        let stick = DVec3::new(f64::from(pitch), 0.0, f64::from(roll));
        if self.helm.controls.turn != stick {
            self.helm.controls.turn = stick;
        }
        let still = self.pace.stilled();
        self.pace.set_if_neq(still);
    }
}

/// Returns `pose` of the frame `from` in the frame `to` at `time`, through the frame of their
/// galaxy when the two lie around different stars of it.
fn across(bodies: &mut Bodies, pose: Pose, (from, to): (Place, Place), time: f64) -> Option<Pose> {
    bodies.convert(pose, from, to, time).or_else(|| {
        let galaxy = Place::Galaxy(star_of(from)?.galaxy);
        let between = bodies.convert(pose, from, galaxy, time)?;
        bodies.convert(between, galaxy, to, time)
    })
}

/// Returns the frame of the game nearest the wire frame `from`: the surface of its body, or the
/// frame of its star.
fn home(from: wire::Frame) -> Frame {
    match from {
        wire::Frame::Surface(body) | wire::Frame::Around(body) => Frame::Surface(body),
        wire::Frame::System(star) => Frame::System(star),
    }
}

/// Returns the pose of the sample `view` of records in the wire frame `from`, in the frame the
/// copy is in, `held`, with that frame; or, when `held` cannot be reached from the records, in
/// the frame of the game nearest theirs, which the copy then takes.
pub fn carried(
    bodies: &mut Bodies,
    view: &View<ShipBody>,
    (from, held): (wire::Frame, Frame),
    now: f64,
) -> Option<(Frame, Pose)> {
    let pose = Pose {
        pos: view.position,
        vel: view.newer.velocity.as_dvec3(),
        rot: view.rotation.as_dquat(),
    };
    let place = Place::from(from);
    [held, home(from)].into_iter().find_map(|frame| {
        let to = Place::from(frame);
        let time = moment((place, to), view.time, now);
        across(bodies, pose, (place, to), time).map(|pose| (frame, pose))
    })
}

/// Returns `ship` as the copy of a ship in `state` at `pose` in `frame`, its drive running at
/// `speed` metres per second in warp. What a record does not carry stays as it was.
pub fn copied(ship: &Ship, (frame, pose): (Frame, Pose), state: &ShipBody, speed: f64) -> Ship {
    let warp = match state.warp {
        WARP_ACTIVE => Warp::Active { speed },
        WARP_SPOOLING => Warp::Spooling {
            left: SPOOL_TIME * f64::from(1.0 - state.warp_level.clamp(0.0, 1.0)),
        },
        _ => Warp::Off,
    };
    Ship {
        frame,
        pos: pose.pos,
        vel: pose.vel,
        rot: pose.rot,
        spin: DVec3::ZERO,
        throttle: f64::from(state.throttle.clamp(0.0, 1.0)),
        landed: state.landed,
        touching: state.landed,
        damage: f64::from(state.damage),
        warp,
        gear: f64::from(state.gear),
        stowed: state.gear < 0.5,
        headlight: state.headlight,
        ..ship.clone()
    }
}

/// Moves the ship of this machine as the copy of the ship the player rides: its pose, its
/// velocity and its state are those of the records of its pilot, sampled as a puppet is, in the
/// frame the copy is in. The helm shows the stick of the pilot and the flight steps book
/// nothing. `was` is where the copy was a frame ago, which the warp speed is read from.
pub fn mirror(
    mut cabin: Cabin,
    (mut remotes, mut bodies): (ResMut<Remotes>, ResMut<Bodies>),
    mut ships: Query<&mut Ship>,
    mut was: Local<Option<(Frame, DVec3)>>,
) {
    let ridden = cabin.fleet.riding;
    let track = ridden.and_then(|ship| remotes.ships.get_mut(&ship));
    let (Some(track), Ok(mut ship)) = (track, ships.single_mut()) else {
        *was = None;
        return;
    };
    if let Some(universe) = cabin.universe.as_deref() {
        bodies.sync(universe);
    }
    let now = cabin.clock.seconds;
    let sample = track.buffer.sample(now);
    let placed = sample.and_then(|view| {
        let at = carried(&mut bodies, &view, (track.frame, ship.frame), now)?;
        Some((view, at))
    });
    let Some((view, (frame, pose))) = placed else {
        return;
    };
    let step = cabin.time.delta_secs_f64().max(SHORTEST);
    let before = was.replace((frame, pose.pos));
    let moved = before.filter(|(old, _)| *old == frame);
    let speed = moved.map_or(0.0, |(_, old)| pose.pos.distance(old) / step);
    let next = copied(&ship, (frame, pose), &view.newer, speed);
    ship.set_if_neq(next);
    cabin.hold(view.newer.stick);
}
