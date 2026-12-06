//! How each voice reaches this player, worked out each frame from where the two are. Through the
//! air it starts at the mouth of the robot of the speaker and takes the one spatial path of every
//! sound: it falls with distance, grows with the density of the air, comes late at the speed of
//! sound and dull behind a hill. A vacuum carries nothing but what touch or a shared hull carries.
//! On the radio it comes flat in both ears, late by the time light takes, under static as thick as
//! its link is weak, and not at all when no way keeps it (see [`super::link`], [`super::path`]).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::hear::Speakers;
use super::law::{contact, light_delay, timbre};
use super::link::hiss;
use super::sky::Sky;
use super::tune::{HULL_SHARE, MOUTH, REACH, TOUCH, TOUCH_SHARE};
use crate::audio::spatial::{Ground, Listener, Origin, Spot, spot};
use crate::audio::talk::{Heard, Way};
use crate::net::{Players, Remotes};
use crate::settings::{Persistent, Settings};
use crate::ship::Fleet;
use crate::sim::PlayerId;
use crate::space::{Location, Travel};

/// How the voice of a speaker reaches this player now, through the air and on the radio, each
/// with its delay in seconds. The radio is nothing while no way keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ways {
    /// Through the air and the bodies.
    pub air: (Heard, f64),
    /// On the radio.
    pub radio: Option<(Heard, f64)>,
}

impl Ways {
    /// Returns how a packet on the radio or not is heard and its delay, if it is at all.
    pub fn of(&self, radio: bool) -> Option<(Heard, f64)> {
        if radio { self.radio } else { Some(self.air) }
    }
}

/// Where this player and the others are.
#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    /// The ears of this player.
    pub listener: Res<'w, Listener>,
    /// The ground between a voice and the ears.
    ground: Ground<'w>,
    /// The other players.
    pub remotes: Res<'w, Remotes>,
    /// Where each robot is drawn.
    puppets: Query<'w, 's, &'static GlobalTransform>,
    /// The ship this player sits in.
    fleet: Option<Res<'w, Fleet>>,
    /// The body this player is at.
    pub location: Option<Res<'w, Location>>,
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

/// Works out how each speaker is heard through the air and on the radio, and how late.
pub fn route(
    mut speakers: ResMut<Speakers>,
    (scene, mut sky): (Scene, Sky),
    (settings, players): (Res<Persistent<Settings>>, Res<Players>),
) {
    let chart = sky.chart(&scene);
    for (player, speaker) in &mut speakers.0 {
        let name = players.0.iter().find(|(id, _)| *id == player.0);
        let gain = name.map_or(1.0, |(_, name)| settings.voices.of(name).gain());
        let link = chart
            .as_ref()
            .and_then(|chart| sky.radio(chart, &scene, *player));
        speaker.ways = Ways {
            air: air(scene.air(*player), scene.listener.air.sound, gain),
            radio: link.and_then(|(snr, metres)| radio(snr, metres, gain)),
        };
    }
}

/// Returns how a voice on a radio link of signal to noise ratio `snr` over `metres` is heard at
/// `gain`, and its delay, or nothing when the link loses it.
fn radio(snr: f64, metres: f64, gain: f32) -> Option<(Heard, f64)> {
    let heard = Heard {
        way: Way::Radio,
        hiss: hiss(snr)?,
        gain,
        ..Heard::default()
    };
    Some((heard, light_delay(metres)))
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
