//! The scan: a few times a second, which animals near the local robot should be drawn. New ones are
//! spawned on the ground and fade in; those that went far, died or were left over fade out. The
//! animals of the caves are none of its business: they come and go with their cave.

mod born;

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use self::born::born;
use super::beast::Beast;
use super::fade::leave;
use super::gate::{Spec, footing};
use super::herds::{Herds, herd_arc};
use super::looks::Looks;
use super::sync::RemoteFauna;
use super::tune::{MOST, REACH, SLACK, reach_for};
use super::want::{From, Lead, Want, lingers, members, visitors};
use crate::avatar::Avatar;
use crate::life::Life;
use crate::life::herd::Ledger;
use crate::player::Player;
use crate::space::{Anchor, Clock};
use crate::universe::Universe;
use crate::world::{Globe, Terrain};

/// Share of [`REACH`] within which remote players and hurt animals stay in the scan.
const COOP_REACH: f64 = 2.5 * REACH;

/// The robots of the other players standing free on the planet.
type Remotes<'w, 's> =
    Query<'w, 's, &'static Transform, (With<Avatar>, Without<ChildOf>, Without<Player>)>;

/// What tells whether a drawn animal stays: the other players, where they stand and what they steer,
/// and the ledger of the dead.
struct Near<'a, 'w, 's> {
    /// The robots of the other players.
    remotes: &'a Remotes<'w, 's>,
    /// The render anchor.
    anchor: &'a Anchor,
    /// The animals other players steer.
    remote: Option<&'a RemoteFauna>,
    /// The members of the herds that died.
    ledger: &'a Ledger,
}

/// What the scan reads and writes.
#[derive(SystemParam)]
pub struct Scan<'w, 's> {
    commands: Commands<'w, 's>,
    clock: Res<'w, Clock>,
    time: Res<'w, Time>,
    terrain: Res<'w, Terrain>,
    anchor: Res<'w, Anchor>,
    universe: Option<Res<'w, Universe>>,
    herds: ResMut<'w, Herds>,
    spec: ResMut<'w, Spec>,
    looks: ResMut<'w, Looks>,
    stores: (
        ResMut<'w, Assets<Mesh>>,
        ResMut<'w, Assets<StandardMaterial>>,
    ),
    robot: Query<'w, 's, &'static Transform, With<Player>>,
    remotes: Remotes<'w, 's>,
    beasts: Query<'w, 's, (Entity, &'static mut Beast)>,
    remote: Option<Res<'w, RemoteFauna>>,
}

/// Reads which animals should be drawn, spawns the new ones and fades out the others.
pub fn scan(mut s: Scan, mut wants: Local<Vec<Want>>, mut scratch: Local<Vec<Want>>) {
    let Some((globe, from)) = look(&mut s) else {
        return;
    };
    let Some(life) = globe.life() else {
        return;
    };
    wanted(&s, life, from, (&mut wants, &mut scratch));
    let mut room = MOST.saturating_sub(keep(&mut s, life, &wants, from));
    let now = s.time.elapsed_secs();
    let cap = |w: &Want| {
        let species = life.species.get(usize::from(w.species));
        species.map_or(REACH, reach_for)
    };
    for want in wants.iter().filter(|w| w.metres <= cap(w)) {
        let priority = matches!(want.lead, Lead::Carcass { .. });
        if room == 0 && !priority {
            continue;
        }
        if !drawn(&s, want.lead) && born(&mut s, (life, globe.seed()), want, now) {
            room = room.saturating_sub(1);
        }
    }
}

/// Fills `wants` with the animals of `life` that should be drawn around the robot of `from` and the
/// other players: the herd members, the carcasses and their visitors, and those other players steer.
fn wanted(s: &Scan, life: &Life, from: From, (wants, scratch): (&mut Vec<Want>, &mut Vec<Want>)) {
    members(life, (&s.herds.herds, &s.herds.ledger), from, wants);
    visitors(life, &s.herds.carcasses, from, wants);
    visitors(life, &s.herds.slain, from, wants);
    friends(s, life, from, (wants, scratch));
    if let Some(remote) = s.remote.as_deref() {
        let held = (life, s.herds.carcasses.as_slice(), &s.herds.ledger);
        super::sync::fold_wants(remote, held, from, wants);
    }
}

/// Folds the wants around every remote player within [`COOP_REACH`] of the local robot into `wants`.
fn friends(s: &Scan, life: &Life, from: From, (wants, scratch): (&mut Vec<Want>, &mut Vec<Want>)) {
    for remote in &s.remotes {
        let dir = s.anchor.to_frame(remote.translation).normalize();
        if herd_arc(dir, from.robot) * from.radius > COOP_REACH {
            continue;
        }
        let view = From { robot: dir, ..from };
        members(life, (&s.herds.herds, &s.herds.ledger), view, scratch);
        visitors(life, &s.herds.carcasses, view, scratch);
        visitors(life, &s.herds.slain, view, scratch);
        for item in scratch.drain(..) {
            match wants.iter_mut().find(|w| w.lead.key() == item.lead.key()) {
                Some(w) => w.metres = w.metres.min(item.metres),
                None => wants.push(item),
            }
        }
    }
    wants.sort_unstable_by(|a, b| {
        a.metres
            .total_cmp(&b.metres)
            .then(a.lead.key().cmp(&b.lead.key()))
    });
}

/// Reads the planet under the anchor and the herds around the local robot, and returns the globe and
/// where the wants are read from, when the anchor stands on a living planet with a robot.
fn look(s: &mut Scan) -> Option<(Arc<Globe>, From)> {
    let body = footing(&s.anchor)?;
    if s.spec.planet.as_ref().is_none_or(|p| p.id != body) {
        s.spec.planet = Some(Arc::new(s.universe.as_deref()?.planet(body)));
    }
    let globe = s.terrain.globe().clone();
    let (robot, planet) = (s.robot.single().ok()?, s.spec.planet.clone()?);
    globe.life()?;
    let at = s.anchor.to_frame(robot.translation).normalize();
    let time = s.clock.seconds;
    s.herds.scan((&globe, &planet), at, time);
    let radius = globe.radius();
    Some((
        globe.clone(),
        From {
            robot: at,
            time,
            radius,
        },
    ))
}

/// Fades out every drawn animal of the surface that does not stay, see [`stays`], and returns how many
/// stay. The animals of the caves are left alone and not counted.
fn keep(s: &mut Scan, life: &Life, wants: &[Want], from: From) -> usize {
    let now = s.time.elapsed_secs();
    let mut kept = 0;
    let near = Near {
        remotes: &s.remotes,
        anchor: &s.anchor,
        remote: s.remote.as_deref(),
        ledger: &s.herds.ledger,
    };
    for (_, mut beast) in &mut s.beasts {
        if beast.fade.leaving() || beast.cave.is_some() {
            continue;
        }
        if stays(&near, life, (wants, from), &beast) && kept < MOST {
            kept += 1;
        } else {
            leave(&mut s.commands, &mut beast, now);
        }
    }
    kept
}

/// Returns true when the drawn `beast` stays: wanted, or a living herd member within the draw reach of
/// its species and [`SLACK`] of the robot of `from` or of a nearby player, or hurt within
/// [`COOP_REACH`]. A member is kept while it is near, wherever its place in its herd went, so one that
/// flees away from its herd's place fades out only once it leaves the drawn ring, never in front of
/// the player.
fn stays(s: &Near, life: &Life, (wants, from): (&[Want], From), beast: &Beast) -> bool {
    let key = beast.lead.key();
    let here = beast.spot.planet(beast.motion.root.at).normalize();
    let cap = life
        .species
        .get(usize::from(beast.index))
        .map_or(REACH, reach_for);
    let arc = |dir: DVec3| herd_arc(here, dir) * from.radius;
    let near_me = arc(from.robot) <= COOP_REACH;
    let friend = s.remotes.iter().any(|t| {
        let dir = s.anchor.to_frame(t.translation).normalize();
        herd_arc(dir, from.robot) * from.radius <= COOP_REACH && arc(dir) <= cap + SLACK
    });
    let w = &beast.wits;
    let hurt = w.provoked > 0.0 || w.health.share() < 1.0 || w.broken.0 != 0 || w.leaking;
    let synced = s.remote.is_some_and(|r| r.contains(key));
    let giant_near = cap > REACH && arc(from.robot) <= cap + SLACK;
    wants.iter().any(|w| w.lead.key() == key)
        || friend
        || (near_me && (hurt || synced))
        || giant_near
        || lingers(beast.lead, here, (from, cap), s.ledger)
}

/// Returns true when the animal led by `lead` is drawn, leaving or not.
fn drawn(s: &Scan, lead: Lead) -> bool {
    s.beasts.iter().any(|(_, b)| b.lead.key() == lead.key())
}
