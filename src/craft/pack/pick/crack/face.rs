//! Blows on the face of the ground: each one that lands puts its energy into the pit it strikes,
//! breaks off the rubble that energy breaks, which falls as a heap, and cracks the face by the share
//! of the work of the pit done. The blow that completes the work is passed on as a dig of the
//! ground, which opens the pit. A dig the pick may not make goes on at once, so the dig says why it
//! is refused. A running breaker strikes with what it put into the ground since its last blow, its
//! steel point judged as a siderite pick.

use bevy::ecs::message::{MessageCursor, Messages};
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::bite::{meets, spill, telling};
use super::super::dig::reach;
use super::super::hollow::Hollow;
use super::super::limit::{kept, refusal};
use super::super::mode::{Gauge, Work};
use super::super::power::{Bit, Drive};
use super::super::stance::{Stance, gated};
use super::super::strike::struck;
use super::super::tier::mineral_tier;
use super::super::tune::MOST_BLOWS;
use super::super::{Foraged, HarvestTarget, Hewn, striker};
use super::{Crack, Spot};
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::Place;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::wield::Held;
use crate::home::Base;
use crate::space::{Anchor, Location};
use crate::world::Terrain;
use crate::world::digs::Digs;

/// What a blow on the ground reads: the world, where the robot is, the anchor, the digs and the base.
type Scene<'w> = (
    Res<'w, Terrain>,
    Res<'w, Location>,
    Res<'w, Anchor>,
    Res<'w, Digs>,
    Option<Res<'w, Base>>,
);

/// What a face struck at a point is: the stone under it, what the blow meets, how many tiers the
/// pick stands above the stone and the point in the frame of the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Met {
    /// The stone the dig reaches.
    mineral: Mineral,
    /// Soil near the first ground, else the stone.
    outer: Outer,
    /// Tiers the pick stands above what the stone needs.
    surplus: u8,
    /// Where it is struck, in the frame of the anchor.
    at: DVec3,
}

/// Returns what a blow of `bit` at `at` meets on the ground of `scene`, or nothing when the dig is
/// refused there: too deep for the pick, unless bare hands dig up from soles that stand `soles`
/// metres from the centre of the planet, a stone too hard for it, the ground of the base or the rock of a cave.
fn met(
    at: Vec3,
    (terrain, location, anchor, digs, base): &Scene,
    bit: Bit,
    soles: Option<f64>,
) -> Option<Met> {
    let globe = terrain.globe();
    let frame = anchor.to_frame(at);
    let whole = kept(base.as_deref(), (&**terrain, location.body), frame);
    whole.is_none().then_some(())?;
    let hit = struck(globe, digs, (location.body, frame), reach(bit.breaker));
    let (depth, mineral) = (hit.deep, hit.mineral);
    let (have, need) = (bit.tier, mineral_tier(mineral));
    let gate = gated(depth, frame, bit.breaker, soles);
    refusal(gate, have, need).is_none().then_some(())?;
    Some(Met {
        mineral,
        outer: meets(depth, mineral),
        surplus: have - need,
        at: frame,
    })
}

/// Returns what a blow of `held`, struck with `bit`, at `at` meets on the ground of `scene`, with
/// the work it does as `gauge` reads it. Nothing when the dig is refused, there or anywhere a block
/// or a level cut reaches. The depth gate is read against the soles of the robot of `stance`.
fn judged(
    at: Vec3,
    scene: &Scene,
    (held, bit): (&Held, Bit),
    (gauge, stance): (&Gauge, &Stance),
) -> Option<(Met, Work)> {
    let met = met(at, scene, bit, stance.soles(&scene.2))?;
    let ground = (&**scene.0.globe(), scene.1.body);
    let work = gauge.judged(held, ground, &scene.3, met.at)?;
    Some((met, work))
}

/// Returns the sound of a blow of `held` on the face `met` at `at`, on a world of `place`.
fn contact(at: Vec3, met: &Met, held: &Held, place: &Place) -> Impact {
    let (tool, joules) = striker(held, place);
    Impact {
        at,
        joules,
        cut: false,
        outer: met.outer,
        struck: Body {
            stiffness: met.mineral.material().stiffness,
            mass: 40.0,
        },
        tool,
        deflected: false,
    }
}

/// What a judged blow on the ground writes: the crack, the work on the pits, the judgement, the
/// rubble and the sound.
type Told<'w> = (
    ResMut<'w, Crack>,
    ResMut<'w, Hollow>,
    MessageWriter<'w, Hewn>,
    MessageWriter<'w, Spill>,
    MessageWriter<'w, Impact>,
);

/// What a blow on a face changes as it works on its pit: the crack, the work on the pits, the rubble
/// and the judgement.
type Pits<'a, 'w> = (
    &'a mut Crack,
    &'a mut Hollow,
    &'a mut MessageWriter<'w, Spill>,
    &'a mut MessageWriter<'w, Hewn>,
);

/// Puts a blow of `joules` at `at` on the face `met` into `work`: the rubble it breaks off falls,
/// the crack shows the share of the work of the pit done, and the blow is judged. Returns true when
/// it opens the pit; the first blow of a level dig opens at once and digs nothing.
fn work_on((at, joules): (Vec3, f32), (met, work): (&Met, Work), pits: Pits) -> bool {
    let (crack, hollow, spills, hewn) = pits;
    let (opened, digs) = match work {
        Work::Lock => (true, false),
        Work::Open(pit, need) => {
            let put = telling(joules, met.surplus);
            let (share, opened) = hollow.work(pit, put, need);
            crack.mark(met.at, share);
            spills.write(spill(at, put, (met.outer, met.mineral)));
            (opened, true)
        }
    };
    let (mineral, outer, broke) = (met.mineral, met.outer, opened && digs);
    hewn.write(Hewn {
        at,
        mineral,
        outer,
        broke,
    });
    opened
}

impl Crack {
    /// Shows the work done on the pit of a face struck at `at`, in the frame of the anchor, as the
    /// stage of a crack there: `share` of its work, from 0 to 1, gives stage 1 to 3, and 1 opens it
    /// and leaves no crack.
    pub fn mark(&mut self, at: DVec3, share: f32) {
        if share >= 1.0 {
            *self = Crack::default();
            return;
        }
        let stage = ((share * 3.0).ceil() as u8).clamp(1, 3);
        *self = Crack {
            on: Some(Spot::Face),
            at,
            blows: stage,
            need: MOST_BLOWS,
            idle: 0.0,
        };
    }
}

/// Returns the joules of a blow of `held` on a world of `place`, or of the running breaker `drive`:
/// all it put into the ground since its last blow, which this blow spends.
fn blow(held: &Held, place: &Place, drive: &mut Drive) -> f32 {
    match drive.on {
        true => std::mem::take(&mut drive.joules),
        false => striker(held, place).1,
    }
}

/// Judges every blow that landed on a face of the ground: a dig the pick may not make goes on to be
/// refused; else the blow works on its pit, see [`work_on`], and sounds, and the blow that opens
/// the pit goes on as a dig. The mode of the dig says what the pit is, see [`Gauge::judged`].
pub(crate) fn face(
    (mut cursor, mut landed): (Local<MessageCursor<Foraged>>, Local<Vec<Vec3>>),
    mut foraged: ResMut<Messages<Foraged>>,
    (scene, held, gauge, stance, mut drive): (Scene, Res<Held>, Gauge, Stance, ResMut<Drive>),
    (mut crack, mut hollow, mut hewn, mut spills, mut sounds): Told,
) {
    landed.clear();
    let faces = cursor
        .read(&foraged)
        .filter(|f| f.target == HarvestTarget::Face);
    landed.extend(faces.map(|f| f.at));
    if landed.is_empty() {
        return;
    }
    let globe = scene.0.globe();
    let place = Place::on(globe.gravity(), globe.record());
    let joules = blow(&held, &place, &mut drive);
    let bit = Bit::of(&held, &drive);
    for at in landed.iter().copied() {
        let dig = Foraged {
            target: HarvestTarget::Ground,
            at,
        };
        let Some((met, work)) = judged(at, &scene, (&held, bit), (&gauge, &stance)) else {
            foraged.write(dig);
            continue;
        };
        let pits = (&mut *crack, &mut *hollow, &mut spills, &mut hewn);
        match work_on((at, joules), (&met, work), pits) {
            true => _ = foraged.write(dig),
            false => _ = sounds.write(contact(at, &met, &held, &place)),
        }
    }
}
