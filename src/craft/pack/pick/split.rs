//! Splitting a rock: each blow that reaches it cracks it, and the blow that breaks it takes a piece
//! off. The piece is laid on the ground as a heap of its stone for the robot to walk over, and five
//! chips fly off the break.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::crack::{Crack, Spot, blows_to_break, outer_of};
use super::tier::{mineral_tier, quarry_scale, tier_name, tool_tier};
use super::{Hewn, Knocked, chips, piece, quarry, sound_of, stone_of, striker};
use crate::audio::Impact;
use crate::craft::build::Place;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::pack::Notice;
use crate::craft::pack::tune::NOTICE;
use crate::craft::wield::Held;
use crate::effects::Fling;
use crate::space::{Anchor, Location, up};
use crate::universe::BodyId;
use crate::world::Terrain;
use crate::world::rocks::{RockTaken, Taken};

/// What a broken piece is written to: the rock, the flecks and the heap.
type Broken<'w> = (
    MessageWriter<'w, RockTaken>,
    MessageWriter<'w, Fling>,
    MessageWriter<'w, Spill>,
);

/// The ground, the place, the held tool and the anchor a split reads.
type Scene<'w> = (
    Res<'w, Terrain>,
    Res<'w, Location>,
    Res<'w, Held>,
    Res<'w, Anchor>,
);

/// What every blow is written to: its sound, its judgement and the notice.
type Told<'w> = (
    MessageWriter<'w, Impact>,
    MessageWriter<'w, Hewn>,
    ResMut<'w, Notice>,
);

/// Takes the piece the blow `blow` broke off `stone` at `scale` off the rock on body `body`, whose
/// up there is `up`: the rock is noted smaller for everyone, the piece and five chips fly and the
/// piece is laid as a heap.
fn break_off(
    blow: &Knocked,
    stone: Mineral,
    (scale, body, up): (f32, BodyId, Vec3),
    taken: &mut Taken,
    (told, flings, spills): &mut Broken,
) {
    let Some((id, stack)) = quarry(Some(blow.rock), scale, taken) else {
        return;
    };
    let kilograms = stack.mass;
    told.write(RockTaken {
        planet: body,
        id,
        kilograms,
    });
    flings.write(piece(stone, blow, (kilograms, up)));
    for chip in chips(stone, blow, (kilograms, up)) {
        flings.write(chip);
    }
    spills.write(Spill { at: blow.at, stack });
}

/// Returns the notice that names the pick a stone of tier `need` needs.
fn too_hard(need: u8) -> Notice {
    Notice {
        line: format!("Too hard! Needs {}", tier_name(need)),
        left: NOTICE,
    }
}

/// Strikes the crack of the rock the blow `blow` reached at `at`, in the frame of the anchor, a rock
/// of `stone` under a pick `surplus` tiers above what it needs, and returns the judgement.
fn judge(crack: &mut Crack, (blow, at): (&Knocked, DVec3), stone: Mineral, surplus: u8) -> Hewn {
    let need = blows_to_break(stone.material().hardness, surplus);
    Hewn {
        at: blow.at,
        mineral: stone,
        outer: outer_of(stone),
        broke: crack.strike((Spot::Rock(blow.rock.id), at), need),
    }
}

/// Judges every blow that reached a rock: a tool too soft rings off it and the notice names the pick
/// it needs; else the rock cracks with the sound of its stone, and the blow that breaks it takes a
/// piece off.
pub(crate) fn split(
    mut knocked: MessageReader<Knocked>,
    (terrain, location, held, anchor): Scene,
    (mut crack_under_way, mut taken): (ResMut<Crack>, ResMut<Taken>),
    (mut sounds, mut hewn, mut notice): Told,
    mut broken: Broken,
) {
    let globe = terrain.globe();
    let place = Place::on(globe.gravity(), globe.record());
    let have = tool_tier(&held);
    for blow in knocked.read() {
        let Some(stone) = stone_of(&blow.rock) else {
            continue;
        };
        let need = mineral_tier(stone);
        let mut hit = sound_of(stone, blow, striker(&held, &place));
        hit.deflected = have < need;
        sounds.write(hit);
        if have < need {
            *notice = too_hard(need);
            continue;
        }
        let at = anchor.to_frame(blow.at);
        let judged = judge(&mut crack_under_way, (blow, at), stone, have - need);
        hewn.write(judged);
        if judged.broke {
            let scale = (
                quarry_scale(&held, stone),
                location.body,
                up(&anchor, blow.at),
            );
            break_off(blow, stone, scale, &mut taken, &mut broken);
        }
    }
}
