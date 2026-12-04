//! The census: twice a second, what the place around the camera supports, which groups should be
//! drawn there, and the dealing of them into the pool.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::brood::{Brood, brood};
use super::cells::{Slot, Want, around, deal};
use super::clime::{Clime, abundance, calm, share};
use super::habit::Habit;
use super::home::settle;
use super::pool::Kit;
use super::swarm::Swarm;
use super::tune::{CARRION_DELAY, GROUPS, RANGE};
use super::{Buzz, Carrion};
use crate::effects::eye::Eye;
use crate::effects::ground::Ground;
use crate::effects::sense::Sensed;
use crate::effects::shed::SLOTS;
use crate::life::Rung;
use crate::life::guild::FLIGHT_AIR;
use crate::render::{DayClock, daylight};
use crate::settings::Settings;
use crate::space::{Anchor, Clock, Frame};
use crate::universe::NO_AIR;
use crate::universe::hash::mix;
use crate::wind::Wind;
use crate::world::digs::Digs;
use crate::world::{Globe, Solid, Terrain};

/// Metres under the ground under it from which the camera counts as in a cave.
const UNDER: f32 = 2.0;

/// The pool of groups: each with its material and whether it shows.
type Pool<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Swarm,
        &'static mut MeshMaterial3d<StandardMaterial>,
        &'static mut Visibility,
    ),
>;

/// What the census reads and writes.
#[derive(SystemParam)]
pub struct Census<'w, 's> {
    /// The shared clock.
    clock: Res<'w, Clock>,
    /// The hour of the day.
    day: Res<'w, DayClock>,
    /// The frame everything is rendered in, when there is one.
    anchor: Option<Res<'w, Anchor>>,
    /// The ground under the camera, on a planet.
    terrain: Option<Res<'w, Terrain>>,
    /// The holes dug in the ground.
    digs: Option<Res<'w, Digs>>,
    /// The camera this frame.
    eye: Res<'w, Eye>,
    /// The weather and the plants around the camera.
    sensed: Res<'w, Sensed>,
    /// The wind at the camera.
    wind: Res<'w, Wind>,
    /// The settings, for how much small life is drawn.
    settings: Option<Res<'w, Settings>>,
    /// The carcasses near the robot.
    carrion: Res<'w, Carrion>,
    /// The looks of the small life of the planet.
    brood: ResMut<'w, Brood>,
    /// How loud the small life is, for the ambience.
    buzz: ResMut<'w, Buzz>,
    /// The two materials of small life.
    kit: Res<'w, Kit>,
    /// The groups.
    pool: Pool<'w, 's>,
}

/// Returns the place around the camera of `eye` on `globe` as small life reads it.
fn clime(c: &Census, ground: &Ground, globe: &Globe) -> Clime {
    let record = globe.record();
    let shelled = globe.life().is_some_and(|life| life.rung >= Rung::Shelled);
    let eye = &c.eye;
    let air = globe.air(ground.anchor.to_frame(eye.at).normalize(), eye.altitude);
    let sources = &c.sensed.shed.sources;
    let flowers = sources.iter().filter(|s| s.shed.flower.is_some()).count();
    Clime {
        alive: globe.lives() == Some(true) && shelled && record.pressure >= NO_AIR,
        flight: record.pressure >= f64::from(FLIGHT_AIR),
        sea: record.ocean > 0.0,
        temperature: air.temperature,
        moisture: air.moisture.clamp(0.0, 1.0),
        plants: sources.len() as f32 / SLOTS as f32,
        flowers: flowers as f32 / SLOTS as f32,
        daylight: daylight(c.day.phase),
        rain: c.sensed.sky.rain,
        wind: c.wind.velocity().length(),
        height: eye.altitude,
        under: eye.altitude < ground.height(eye.at) - UNDER,
    }
}

/// Adds to `wants` the flies of every carcass within [`RANGE`] of unit direction `eye` on a planet of
/// `radius` metres, dead for [`CARRION_DELAY`] seconds, where flyers are out in `clime` at `level`.
fn carrion(
    c: &Census,
    (clime, level): (&Clime, f32),
    (eye, radius): (DVec3, f64),
    wants: &mut Vec<Want>,
) {
    let out = abundance(clime) * calm(clime) * level > 0.0 && clime.flight;
    for &(dir, since) in c.carrion.spots.iter().take(c.carrion.len) {
        let metres = (dir.distance(eye) * radius) as f32;
        if out && c.clock.seconds - since >= CARRION_DELAY && metres <= RANGE {
            let key = mix(dir.x.to_bits() ^ dir.z.to_bits().rotate_left(21)) | 1;
            wants.push(Want {
                key,
                habit: Habit::Carrion,
                dir,
                metres,
            });
        }
    }
}

/// Frees every group at once and hides it.
fn reset(pool: &mut Pool) {
    for (mut swarm, _, mut shown) in pool {
        swarm.key = 0;
        swarm.leaving = false;
        *shown = Visibility::Hidden;
    }
}

/// Deals `wants` into the pool: a group no longer wanted fades out, and a new one starts at its
/// home with the look of its habit on this planet, or is skipped where it cannot live.
fn apply(c: &mut Census, ground: &Ground, terrain: &Terrain, (wants, under): (&[Want], bool)) {
    let mut slots = [Slot::default(); GROUPS];
    for (slot, (swarm, ..)) in slots.iter_mut().zip(c.pool.iter()) {
        *slot = Slot {
            key: swarm.key,
            leaving: swarm.leaving,
        };
    }
    let taken = deal(&mut slots, wants);
    let time = c.clock.phase();
    for ((slot, take), (mut swarm, mut look, _)) in slots.iter().zip(taken).zip(c.pool.iter_mut()) {
        swarm.leaving = slot.leaving;
        let Some(want) = take.and_then(|i| wants.get(i)) else {
            continue;
        };
        let Some(home) = settle(ground, terrain, want, under) else {
            continue;
        };
        let brood = c.brood.looks[want.habit as usize];
        *swarm = Swarm::start(
            want.key,
            want.habit,
            home,
            (brood.colour, brood.scale),
            time,
        );
        look.0 = [&c.kit.lit, &c.kit.glow][usize::from(want.habit == Habit::Glow)].clone();
    }
}

/// Frees every group and reads the looks of the small life of `globe`, when it is another planet
/// than the one last read.
fn arrive(c: &mut Census, globe: &Globe) {
    if c.brood.seed == globe.seed() {
        return;
    }
    reset(&mut c.pool);
    c.brood.seed = globe.seed();
    c.brood.looks = globe
        .life()
        .map_or(Default::default(), |life| brood(life, globe.seed()));
}

/// Fills `wants` with the groups of the cells and the carcasses within [`RANGE`] of unit direction
/// `dir` on `globe`, rolled in `clime` at `level`, and keeps the nearest [`GROUPS`].
fn want(
    c: &Census,
    (clime, level): (&Clime, f32),
    (dir, globe): (DVec3, &Globe),
    wants: &mut Vec<Want>,
) {
    let shares = Habit::ALL.map(|habit| share(clime, habit));
    around(
        globe.seed(),
        (dir, globe.radius()),
        (&shares, level),
        RANGE,
        wants,
    );
    carrion(c, (clime, level), (dir, globe.radius()), wants);
    wants.sort_unstable_by(|a, b| a.metres.total_cmp(&b.metres).then(a.key.cmp(&b.key)));
    wants.truncate(GROUPS);
}

/// Reads the place around the camera, rolls the groups of the cells and carcasses within
/// [`RANGE`], nearest first, and deals the nearest [`GROUPS`] into the pool. Off the surface of a
/// planet every group is freed, and on another planet than before they are freed first.
pub fn census(mut c: Census, mut wants: Local<Vec<Want>>) {
    let surface = |a: &Anchor| !a.flat && matches!(a.frame, Frame::Surface(_));
    let anchor = c.anchor.as_deref().copied().filter(surface);
    let (Some(anchor), Some(terrain)) = (anchor, c.terrain.as_deref().cloned()) else {
        c.buzz.0 = 0.0;
        return reset(&mut c.pool);
    };
    let globe = terrain.globe().clone();
    arrive(&mut c, &globe);
    let (eye, digs) = (*c.eye, c.digs.as_deref().cloned());
    let ground = Ground::new(
        &anchor,
        Solid::under(&terrain, &anchor, digs.as_ref()),
        &eye,
    );
    let clime = clime(&c, &ground, &globe);
    let level = c
        .settings
        .as_deref()
        .map_or(1.0, |s| s.gameplay.small_life.factor());
    c.buzz.0 = abundance(&clime) * (1.0 - clime.rain.clamp(0.0, 1.0)) * level.ceil();
    let dir = anchor.to_frame(eye.at).normalize();
    want(&c, (&clime, level), (dir, &globe), &mut wants);
    apply(&mut c, &ground, &terrain, (&wants, clime.under));
}
