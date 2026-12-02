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

use crate::fauna::{Beast, BossMind, BossSpecial, BossTold, Dead, RETELL, RemoteFauna, boss_hear};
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

/// What the attacks told are placed by: the session, the planet and the clock.
type Heard<'w> = (
    Res<'w, Link>,
    Res<'w, Remotes>,
    Res<'w, Terrain>,
    Res<'w, Anchor>,
    Res<'w, Clock>,
);

/// Returns the attack of the largest animal `told` is, when it is one and happens on `body`.
fn special_of(told: &Attack, body: Option<&Location>) -> Option<BossSpecial> {
    let here = body.is_some_and(|location| location.body == told.animal.body);
    let code = told.kind.checked_sub(BOSS_ATTACK).filter(|_| here)?;
    BossSpecial::of_code(code)
}

/// Starts on the largest animals drawn here the attacks the machines that steer them told of, each as
/// far in as the shared clock says. An animal already in an attack keeps it.
pub(super) fn play(
    mut from: MessageReader<FromServer>,
    (link, remotes, terrain, anchor, clock): Heard,
    location: Option<Res<Location>>,
    (places, player): (Query<&Transform>, Query<Entity, With<Player>>),
    mut bosses: Bosses,
) {
    let globe = terrain.globe();
    for FromServer(msg) in from.read() {
        let ServerMsg::Hunt(Event::Attack(told)) = msg else {
            continue;
        };
        let Some(special) = special_of(told, location.as_deref()) else {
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
        let foe = puppet_of(&remotes, told.target, link.you);
        let stands = foe.or(player.single().ok());
        let at = stands
            .and_then(|e| places.get(e).ok())
            .map_or(Vec3::ZERO, |t| t.translation);
        let heard = BossTold {
            special,
            late: (clock.seconds - told.started) as f32,
            gravity: globe.gravity() as f32,
            foe,
            at: beast.spot.local(anchor.to_frame(at)),
        };
        boss_hear(&mut mind, beast, species, &heard);
    }
}
