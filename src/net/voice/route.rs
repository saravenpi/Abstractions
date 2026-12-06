//! How each voice reaches this player, worked out each frame from where the two are. Through the
//! air it starts at the mouth of the robot of the speaker and takes the one spatial path of every
//! sound: it falls with distance, grows with the density of the air, comes late at the speed of
//! sound and dull behind a hill. A vacuum carries nothing but what touch or a shared hull carries.
//! On the radio it comes flat in both ears, late by the time light takes, with static that grows
//! with distance, and not at all when a planet lies between the two.

use abstractions_net::wire::Frame;
use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::hear::Speakers;
use super::law::{blocked, contact, light_delay, static_level, timbre};
use super::tune::{HULL_SHARE, MOUTH, REACH, TOUCH, TOUCH_SHARE, WAIT_MAX};
use crate::audio::Talk;
use crate::audio::spatial::{Ground, Listener, Origin, Spot, spot};
use crate::audio::talk::{Heard, Way};
use crate::net::state::{Bodies, Place, Pose};
use crate::net::{Players, Remotes};
use crate::settings::{Persistent, Settings};
use crate::ship::Fleet;
use crate::sim::PlayerId;
use crate::space::{Anchor, Clock, Location, Travel};
use crate::universe::{BodyId, Universe};

/// Where this player and the others are.
#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    /// The ears of this player.
    listener: Res<'w, Listener>,
    /// The ground between a voice and the ears.
    ground: Ground<'w>,
    /// The other players.
    remotes: Res<'w, Remotes>,
    /// Where each robot is drawn.
    puppets: Query<'w, 's, &'static GlobalTransform>,
    /// The ship this player sits in.
    fleet: Option<Res<'w, Fleet>>,
    /// The body this player is at.
    location: Option<Res<'w, Location>>,
}

/// The bodies of the star system and the time, for the radio.
#[derive(SystemParam)]
pub struct Sky<'w> {
    /// The planets and moons of each star.
    bodies: ResMut<'w, Bodies>,
    /// The frame of the render anchor.
    anchor: Option<Res<'w, Anchor>>,
    /// Universe time.
    clock: Res<'w, Clock>,
    /// The universe the bodies come from.
    universe: Option<Res<'w, Universe>>,
}

impl Scene<'_, '_> {
    /// Returns true when this player and `player` sit in the same ship.
    fn same_hull(&self, player: PlayerId) -> bool {
        let seated = self
            .location
            .as_deref()
            .is_some_and(|l| l.travel == Travel::InShip);
        let fleet = self.fleet.as_deref().filter(|_| seated);
        let Some(owner) = fleet.and_then(|fleet| fleet.riding.or(fleet.active)) else {
            return false;
        };
        let (pilots, riders) = (&self.remotes.pilots, &self.remotes.passengers);
        pilots.get(&owner) == Some(&player) || riders.get(&owner) == Some(&player)
    }

    /// Returns how the voice of `player` reaches the ears through the air and touch, or nothing
    /// before their robot is drawn.
    fn air(&self, player: PlayerId) -> Option<Spot> {
        let puppet = self.remotes.robots.get(&player)?.puppet?;
        let at = self.puppets.get(puppet).ok()?.translation() + self.listener.up * MOUTH;
        let metres = at.distance(self.listener.at);
        let share = contact(
            metres,
            self.same_hull(player),
            (TOUCH, TOUCH_SHARE, HULL_SHARE),
        );
        let from = match share > 0.0 {
            true => Origin::Held(at, REACH, share),
            false => Origin::At(at, REACH),
        };
        let open = self.ground.open(from);
        let heard = spot(&self.listener, from, open);
        match heard.heard() {
            true => Some(spot(
                &self.listener,
                from,
                self.ground.hide(&self.listener, from, open),
            )),
            false => Some(heard),
        }
    }
}

impl Sky<'_> {
    /// Returns the metres between this player, whose ears are seen by `scene`, and `player`
    /// over the radio, or nothing when a planet lies between them or they are around another star.
    fn radio(&mut self, scene: &Scene, player: PlayerId) -> Option<f64> {
        let (anchor, location) = (self.anchor.as_deref()?, scene.location.as_deref()?);
        self.bodies.sync(self.universe.as_deref()?);
        let (time, star) = (self.clock.seconds, location.body.star);
        let (frame, there) = scene.remotes.whereabouts().find(|(id, _)| *id == player)?.1;
        let still = |pos: DVec3| Pose {
            pos,
            vel: DVec3::ZERO,
            rot: Default::default(),
        };
        let to = Place::System(star);
        let here = still(anchor.to_frame(scene.listener.at));
        let mine = self
            .bodies
            .convert(here, Place::from(anchor.frame), to, time)?
            .pos;
        let theirs = self
            .bodies
            .convert(still(there), Place::from(frame), to, time)?
            .pos;
        let skip = [Some(location.body), on(frame)];
        let planets = self
            .bodies
            .system(star)
            .iter()
            .filter(|p| !skip.contains(&Some(p.id)));
        let spheres = planets.map(|planet| (planet.position(time), planet.radius));
        (frame.star() == star && !blocked(mine, theirs, spheres)).then(|| mine.distance(theirs))
    }
}

/// Returns the body a wire frame is on or around.
fn on(frame: Frame) -> Option<BodyId> {
    match frame {
        Frame::Surface(body) | Frame::Around(body) => Some(body),
        Frame::System(_) => None,
    }
}

/// Works out how each speaker is heard and where their next packets are due, and gives it to
/// their line.
pub fn route(
    mut speakers: ResMut<Speakers>,
    (scene, mut sky): (Scene, Sky),
    (talk, settings, players): (Res<Talk>, Res<Persistent<Settings>>, Res<Players>),
) {
    for (player, speaker) in &mut speakers.0 {
        let name = players.0.iter().find(|(id, _)| *id == player.0);
        let gain = name.map_or(1.0, |(_, name)| settings.voices.of(name).gain());
        let (heard, delay) = match speaker.radio {
            true => radio(sky.radio(&scene, *player), gain),
            false => air(scene.air(*player), scene.listener.air.sound, gain),
        };
        speaker.delay = delay;
        talk.bus().lines[speaker.line].publish(&heard);
    }
}

/// Returns how a voice on the radio over `metres` is heard at `gain`, and its delay: silent when
/// it does not reach.
fn radio(metres: Option<f64>, gain: f32) -> (Heard, f64) {
    let reach = metres.filter(|m| light_delay(*m) <= WAIT_MAX);
    let heard = Heard {
        way: Way::Radio,
        hiss: reach.map_or(0.0, static_level),
        gain: if reach.is_some() { gain } else { 0.0 },
        ..Heard::default()
    };
    (heard, reach.map_or(0.0, light_delay))
}

/// Returns how a voice through the air at `spot`, in air whose speed of sound is `sound`, is heard
/// at `gain`, and its delay: silent before the robot of its speaker is drawn.
fn air(spot: Option<Spot>, sound: f32, gain: f32) -> (Heard, f64) {
    let Some(spot) = spot else {
        return (Heard::default(), 0.0);
    };
    let heard = Heard {
        way: Way::Air,
        spot: Spot { delay: 0.0, ..spot },
        gain,
        timbre: timbre(sound),
        ..Heard::default()
    };
    (heard, f64::from(spot.delay))
}
