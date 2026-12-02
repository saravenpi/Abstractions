//! Carving: the interact key cuts the part of a carcass the robot looks at within its reach, with a
//! tool or bare hands, when the prompt names that cut and what it gives. The tool rule of the harvest
//! decides what it gives, and the part is gone from the body for everyone who sees it, with all that
//! hung on it: each of those pieces is harvested as a cut of its own.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::aim::{Carcasses, Parts, Target, named, target, worth};
use super::tune::CARVE;
use crate::audio::{Body, Impact};
use crate::craft::Held;
use crate::craft::harvest::{Claims, Cut, Harvest, harvest, tool};
use crate::craft::matter::Grade;
use crate::fauna::beast::Beast;
use crate::fauna::bleed::impact;
use crate::fauna::herds::Herds;
use crate::fauna::want::Lead;
use crate::life::body::hung;
use crate::life::{Life, Species};
use crate::player::{Aimed, Interact, Player, Verb};
use crate::render::GameCamera;
use crate::settings::{Persistent, Settings};
use crate::sim::PlayerId;
use crate::world::Terrain;

/// What reads the key and the view: the camera, the local robot whose reach the cut is, the keys,
/// their bindings, the action the interact key does, the tool in the hand and the thing aimed at.
#[derive(SystemParam)]
pub struct Eyes<'w, 's> {
    aim: Res<'w, Aimed>,
    camera: Query<'w, 's, &'static GlobalTransform, With<GameCamera>>,
    robots: Query<'w, 's, (&'static GlobalTransform, &'static PlayerId), With<Player>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    settings: Res<'w, Persistent<Settings>>,
    interact: ResMut<'w, Interact>,
    held: Option<Res<'w, Held>>,
}

impl Eyes<'_, '_> {
    /// Returns where the local robot stands, when it does.
    fn robot(&self) -> Option<Vec3> {
        let mine = self.robots.iter().find(|(_, id)| **id == PlayerId::LOCAL);
        mine.map(|(placed, _)| placed.translation())
    }

    /// Offers `cut` of a carcass of `species` of `life` on the planet `seed`, named with what it
    /// gives with the tool in the hand, bare hands giving less, and returns true when the interact
    /// key takes it now.
    fn offer(&mut self, (life, seed): (&Life, u64), (species, cut): (&Species, Cut)) -> bool {
        let tool = self.held.as_deref().and_then(tool);
        let grams = harvest(life, seed, cut, tool).map(|stack| (stack.mass * 1e3).round() as u32);
        let name = named(species, usize::from(cut.part));
        self.interact.weighed(Verb::Carve, name, grams);
        let key = self.settings.controls.keys.ship.board;
        self.interact.pressed(Verb::Carve, &self.keys, key)
    }
}

/// Returns the cut of part `part` of a carcass `lead` of `herds`, of the species numbered `species`,
/// graded by how it was killed: poor when the kill is not recorded.
fn cut_of(herds: &Herds, lead: Lead, (species, part): (u16, usize)) -> Cut {
    let found = match lead {
        Lead::Carcass { key, .. } => herds.carved.iter().find(|c| c.key == key),
        _ => None,
    };
    Cut {
        species,
        part: part as u8,
        kill: found.map_or(Grade::Poor, |c| c.kill),
    }
}

/// Records that the parts of `mask`, a bit for each part index, of the carcass `lead` were taken.
fn note(herds: &mut Herds, lead: Lead, mask: u64) {
    let Lead::Carcass { key, .. } = lead else {
        return;
    };
    let held = herds.carved.iter_mut().filter(|c| c.key == key);
    held.for_each(|c| c.taken |= mask);
}

/// Takes part `index` of the carcass `beast` of `species` off its body with all that hangs on it,
/// so a cut neck does not leave its head in the air, and asks for the tissue of each piece worth
/// taking: at once alone, or once the server gives it in a session, where it waits in `claims`.
fn take(
    (commands, asks): (&mut Commands, &mut MessageWriter<Harvest>),
    (herds, mut claims): (&mut Herds, Option<&mut Claims>),
    (beast, species): (&mut Beast, &Species),
    index: usize,
) {
    let (lead, of) = (beast.lead, beast.index);
    let gone = hung(&species.body.parts, index);
    for (i, slot) in beast.parts.iter_mut().enumerate().take(64) {
        if gone >> i & 1 == 0 {
            continue;
        }
        let Some(part) = slot.take() else {
            continue;
        };
        commands.entity(part).despawn();
        let cut = cut_of(herds, lead, (of, i));
        let granted = worth(species, i).then(|| claim(claims.as_deref_mut(), lead, (i, cut)));
        if let Some(cut) = granted.flatten() {
            asks.write(Harvest(cut));
        }
    }
    note(herds, lead, gone);
}

/// Returns the cut to harvest now: at once alone, or nothing in a session, where it waits in
/// `claims` for the server to give the part `index` of the carcass `lead` to this player.
fn claim(claims: Option<&mut Claims>, lead: Lead, (index, cut): (usize, Cut)) -> Option<Cut> {
    let (Some(claims), Lead::Carcass { key, .. }) = (claims, lead) else {
        return Some(cut);
    };
    claims.claim((key, index as u8), cut)
}

/// Returns the sound of the flint knife cutting part `index` of the carcass of `species` at `at`.
fn knife(species: &Species, index: usize, at: Vec3) -> Impact {
    let edge = Body {
        stiffness: CARVE.1,
        mass: CARVE.2,
    };
    impact(species, index, (at, CARVE.0, true), edge)
}

/// Offers to cut the part of the carcass the robot aims at, and cuts it when the interact key goes
/// down while the prompt names that cut. The part leaves the body at once with all that hangs on it;
/// in a session their tissue enters the pack once the server gives it to this player.
pub fn carve(
    mut eyes: Eyes,
    (mut herds, terrain, mut claims): (ResMut<Herds>, Res<Terrain>, Option<ResMut<Claims>>),
    (mut commands, mut asks, mut sounds): (Commands, MessageWriter<Harvest>, MessageWriter<Impact>),
    (mut dead, parts): (Carcasses, Parts),
) {
    let globe = terrain.globe().clone();
    let (Ok(eye), Some(life)) = (eyes.camera.single().copied(), globe.life()) else {
        return;
    };
    let seen = target((&eye, eyes.robot()), (&parts, &dead), life);
    let Some(Target { part, body, index }) = seen.filter(|seen| eyes.aim.is(seen.part)) else {
        return;
    };
    let Ok(mut beast) = dead.get_mut(body) else {
        return;
    };
    let Some(species) = life.species.get(usize::from(beast.index)) else {
        return;
    };
    let cut = cut_of(&herds, beast.lead, (beast.index, index));
    if !eyes.offer((life, terrain.seed()), (species, cut)) {
        return;
    }
    let at = parts
        .get(part)
        .map_or(eye.translation(), |p| p.1.translation());
    sounds.write(knife(species, index, at));
    let held = (&mut *herds, claims.as_deref_mut());
    take(
        (&mut commands, &mut asks),
        held,
        (&mut *beast, species),
        index,
    );
}
