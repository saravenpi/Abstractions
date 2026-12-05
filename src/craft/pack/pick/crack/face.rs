//! Blows on the face of the ground: each one that lands cracks the face, and the one that breaks it
//! is passed on as a dig of the ground. A dig the pick may not make goes on at once, so the dig says
//! why it is refused.

use bevy::ecs::message::{MessageCursor, Messages};
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::dig::dig_power;
use super::super::limit::{kept, refusal};
use super::super::mode::Gauge;
use super::super::stance::{Stance, gated};
use super::super::strike::struck;
use super::super::tier::{breaker, mineral_tier, tool_tier};
use super::super::tune::SOIL_DEPTH;
use super::super::{Foraged, HarvestTarget, Hewn, striker};
use super::{Crack, Spot, blows_to_break, mohs, outer_of};
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::Place;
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

/// What a face struck at a point is: the stone under it, what the blow meets, the blows it takes to
/// break and the point in the frame of the anchor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Met {
    /// The stone the dig reaches.
    mineral: Mineral,
    /// Soil near the first ground, else the stone.
    outer: Outer,
    /// Blows it takes to break.
    need: u8,
    /// Where it is struck, in the frame of the anchor.
    at: DVec3,
}

/// Returns what a blow of `held` at `at` meets on the ground of `scene`, or nothing when the dig is
/// refused there: too deep for the pick, unless bare hands dig up from soles that stand `soles`
/// metres from the centre of the planet, a stone too hard for it, the ground of the base or the rock of a cave.
fn met(
    at: Vec3,
    (terrain, location, anchor, digs, base): &Scene,
    held: &Held,
    soles: Option<f64>,
) -> Option<Met> {
    let globe = terrain.globe();
    let frame = anchor.to_frame(at);
    let whole = kept(base.as_deref(), (&**terrain, location.body), frame);
    whole.is_none().then_some(())?;
    let reach = dig_power(breaker(held)).0;
    let hit = struck(globe, digs, (location.body, frame), reach);
    let (depth, mineral) = (hit.deep, hit.mineral);
    let (have, need) = (tool_tier(held), mineral_tier(mineral));
    let gate = gated(depth, frame, breaker(held), soles);
    refusal(gate, have, need).is_none().then_some(())?;
    let outer = match depth < SOIL_DEPTH {
        true => Outer::Soil,
        false => outer_of(mineral),
    };
    let blows = blows_to_break(mohs(outer, mineral), have - need);
    Some(Met {
        mineral,
        outer,
        need: blows,
        at: frame,
    })
}

/// Returns what a blow of `held` at `at` meets on the ground of `scene`, with the blows the face
/// takes in the mode of the dig and whether the last of them digs, as `gauge` reads them. Nothing
/// when the dig is refused, there or anywhere a block or a level cut reaches. The depth gate is
/// read against the soles of the robot of `stance`.
fn judged(
    at: Vec3,
    scene: &Scene,
    held: &Held,
    (gauge, stance): (&Gauge, &Stance),
) -> Option<(Met, (u8, bool))> {
    let met = met(at, scene, held, stance.soles(&scene.2))?;
    let ground = (&**scene.0.globe(), scene.1.body);
    let blows = gauge.judged(held, ground, &scene.3, (met.at, met.need))?;
    Some((met, blows))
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

/// What a judged blow on the ground writes: the crack, the judgement and the sound.
type Told<'w> = (
    ResMut<'w, Crack>,
    MessageWriter<'w, Hewn>,
    MessageWriter<'w, Impact>,
);

/// Judges every blow that landed on a face of the ground: a dig the pick may not make goes on to be
/// refused; else the face cracks and sounds, and the blow that breaks it goes on as a dig. The mode
/// of the dig says how many blows that takes, see [`Gauge::judged`]: a block or a level cut takes
/// those of the hardest stone it removes.
pub(crate) fn face(
    (mut cursor, mut landed): (Local<MessageCursor<Foraged>>, Local<Vec<Vec3>>),
    mut foraged: ResMut<Messages<Foraged>>,
    (scene, held, gauge, stance): (Scene, Res<Held>, Gauge, Stance),
    (mut crack, mut hewn, mut sounds): Told,
) {
    landed.clear();
    let faces = cursor
        .read(&foraged)
        .filter(|f| f.target == HarvestTarget::Face);
    landed.extend(faces.map(|f| f.at));
    let globe = scene.0.globe();
    let place = Place::on(globe.gravity(), globe.record());
    for at in landed.iter().copied() {
        let dig = Foraged {
            target: HarvestTarget::Ground,
            at,
        };
        let Some((met, (need, digs))) = judged(at, &scene, &held, (&gauge, &stance)) else {
            foraged.write(dig);
            continue;
        };
        let broke = crack.strike((Spot::Face, met.at), need);
        hewn.write(Hewn {
            at,
            mineral: met.mineral,
            outer: met.outer,
            broke: broke && digs,
        });
        match broke {
            true => _ = foraged.write(dig),
            false => _ = sounds.write(contact(at, &met, &held, &place)),
        }
    }
}
