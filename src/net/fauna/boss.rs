//! The attacks of the largest animal of a planet, for everyone. The machine that steers the animal
//! decides the attack and the player it goes for, and tells the others, again every second while the
//! attack lasts so a player who joins sees it. The others start the same attack as far in as the
//! shared clock says, and it runs on each machine from then on: if the machine that started it leaves,
//! the attack finishes all the same, and whoever takes the animal over goes on telling it with the
//! same start. Each machine judges the hits on its own robot. What hurts the animal goes through the
//! hunt, as for any animal.

use abstractions_net::log::PlayerId;
use abstractions_net::wire::{Act, AnimalKey, Attack, BOSS_ATTACK, ClientMsg, Event, ServerMsg};
use bevy::prelude::*;

use crate::fauna::{
    Beast, BossMind, BossSpecial, BossTold, Dead, Grit, RETELL, RemoteFauna, boss_hear,
};
use crate::net::link::{FromServer, Link};
use crate::net::state::Remotes;
use crate::player::Player;
use crate::space::{Anchor, Clock, Location};
use crate::world::Terrain;

/// The living largest animals drawn here.
type Bosses<'w, 's> = Query<'w, 's, (&'static Beast, &'static mut BossMind), Without<Dead>>;

/// Returns the player whose robot is the puppet `foe` here, or `you` for no puppet.
fn player_of(remotes: &Remotes, foe: Option<Entity>, you: PlayerId) -> Option<PlayerId> {
    let Some(puppet) = foe else {
        return Some(you);
    };
    let shown = remotes
        .robots
        .iter()
        .find(|(_, track)| track.puppet == Some(puppet));
    shown.map(|(player, _)| *player)
}

/// Returns the puppet that shows here the robot of `target`, or nothing when it is `you` or not shown.
fn puppet_of(remotes: &Remotes, target: Option<PlayerId>, you: Option<PlayerId>) -> Option<Entity> {
    let other = target.filter(|player| Some(*player) != you)?;
    remotes.robots.get(&other)?.puppet
}

/// Tells the server of the attack each largest animal this machine steers is in: as it begins, then
/// every [`RETELL`] seconds, each time with the moment it began.
pub(super) fn tell(
    (mut link, remotes, remote): (ResMut<Link>, Res<Remotes>, Res<RemoteFauna>),
    (location, clock, time): (Option<Res<Location>>, Res<Clock>, Res<Time>),
    mut bosses: Bosses,
) {
    let (Some(you), Some(location)) = (link.you, location) else {
        return;
    };
    for (beast, mut mind) in &mut bosses {
        let key = beast.lead.key();
        let Some(special) = mind.active else {
            continue;
        };
        mind.echo -= time.delta_secs();
        if mind.echo > 0.0 || remote.contains(key) {
            continue;
        }
        mind.echo = RETELL;
        let attack = Attack {
            animal: AnimalKey {
                body: location.body,
                herd: key.0,
                slot: key.1,
            },
            kind: BOSS_ATTACK + special.code(),
            target: player_of(&remotes, mind.foe, you),
            started: clock.seconds - f64::from(mind.timer),
        };
        link.send(ClientMsg::Hunt(Act::Attack(attack)));
    }
}

/// Returns the robot the attack told goes for, as [`puppet_of`] gives it, and where it stands in render
/// space: the puppet of the `target` player, or the robot `me` of this machine.
fn aim(
    remotes: &Remotes,
    (target, you): (Option<PlayerId>, Option<PlayerId>),
    (places, me): (&Query<&Transform>, Option<Entity>),
) -> (Option<Entity>, Vec3) {
    let foe = puppet_of(remotes, target, you);
    let stands = foe.or(me).and_then(|e| places.get(e).ok());
    (foe, stands.map_or(Vec3::ZERO, |t| t.translation))
}

/// What the attacks told are placed by: the session, the planet and the clock.
type Heard<'w> = (
    Res<'w, Link>,
    Res<'w, Remotes>,
    Res<'w, Terrain>,
    Res<'w, Anchor>,
    Res<'w, Clock>,
    Res<'w, RemoteFauna>,
);

/// Where every body stands, the local player, and the difficulty that paces the attacks.
type Targets<'w, 's> = (
    Query<'w, 's, &'static Transform>,
    Query<'w, 's, Entity, With<Player>>,
    Option<Res<'w, Grit>>,
);

/// Returns the attack of the largest animal `msg` tells of, when it tells of one that happens on
/// `body`, and what was told.
fn special_of<'a>(
    msg: &'a ServerMsg,
    body: Option<&Location>,
) -> Option<(&'a Attack, BossSpecial)> {
    let ServerMsg::Hunt(Event::Attack(told)) = msg else {
        return None;
    };
    let here = body.is_some_and(|location| location.body == told.animal.body);
    let code = told.kind.checked_sub(BOSS_ATTACK).filter(|_| here)?;
    Some((told, BossSpecial::of_code(code)?))
}

/// Starts on the largest animals drawn here the attacks the machines that steer them told of, each as
/// far in as the shared clock says. An animal already in an attack keeps it, unless this machine
/// follows the animal and is told another attack than the one it began itself.
pub(super) fn play(
    mut from: MessageReader<FromServer>,
    (link, remotes, terrain, anchor, clock, remote): Heard,
    location: Option<Res<Location>>,
    (places, player, grit): Targets,
    mut bosses: Bosses,
) {
    let globe = terrain.globe();
    for FromServer(msg) in from.read() {
        let Some((told, special)) = special_of(msg, location.as_deref()) else {
            continue;
        };
        let key = (told.animal.herd, told.animal.slot);
        let drawn = bosses.iter_mut().find(|(beast, _)| beast.lead.key() == key);
        let (Some((beast, mut mind)), Some(life)) = (drawn, globe.life()) else {
            continue;
        };
        let Some(species) = life.species.get(usize::from(beast.index)) else {
            continue;
        };
        let (foe, at) = aim(
            &remotes,
            (told.target, link.you),
            (&places, player.single().ok()),
        );
        let heard = BossTold {
            special,
            late: (clock.seconds - told.started) as f32,
            gravity: globe.gravity() as f32,
            foe,
            at: beast.spot.local(anchor.to_frame(at)),
            follows: remote.contains(key),
            grit: grit.as_deref().map_or(1.0, |grit| grit.0),
        };
        boss_hear(&mut mind, beast, species, &heard);
    }
}
