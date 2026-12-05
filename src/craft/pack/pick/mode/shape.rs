//! The block and level digs themselves: the blow that broke the face removes the aimed block, or
//! levels the aimed column at the locked height, as one voxel op whatever the depth. The dig is
//! refused with its reason when a cell is past the gate of the pick, when the pack has too little
//! stone for the fill, or where no region may stand.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::dig::{dig_clods, dig_power, dug_mineral, reject_dig};
use super::super::limit::{SEAM_WORDS, SHARED_WORDS, fill_words};
use super::super::tier::{breaker, tool_tier};
use super::super::tunnel::{shape, sunk};
use super::super::{ore, striker};
use super::survey::{Probe, chunks, survey};
use super::{DigMode, Digging, fill};
use crate::audio::{Body, Impact, Outer};
use crate::craft::Pack;
use crate::craft::build::Place;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::pack::Notice;
use crate::craft::wield::Held;
use crate::effects::Fling;
use crate::space::{Anchor, Location, up};
use crate::ui::{Icon, Toast};
use crate::universe::BodyId;
use crate::world::digs::Digs;
use crate::world::vox::{Lit, Op, RegionKey, Vox};
use crate::world::{Globe, Terrain};

/// What a shaped dig reads and changes besides the ground: the mode, the pack that pays a fill and
/// the living regions.
#[derive(SystemParam)]
pub(crate) struct Shaping<'w> {
    /// The mode, the locked height and the aim.
    digging: ResMut<'w, Digging>,
    /// The pack a fill takes its stone from.
    pack: ResMut<'w, Pack>,
    /// The living regions, which say where dug ground is air.
    lit: Option<Res<'w, Lit>>,
    /// Tells what a fill took from the pack.
    toasts: Option<MessageWriter<'w, Toast>>,
}

/// What a blow of a shaped dig comes to.
enum Outcome {
    /// It locked the height of a level dig and dug nothing.
    Locked,
    /// Nothing stands to be removed and nothing lies to be filled.
    Nothing,
    /// It may not be made, for this reason.
    Refused(String),
    /// It writes this op into this region, removes so many cells and costs so many units of stone.
    Dig((BodyId, RegionKey), Op, u32, u16),
}

/// Returns the ore a shaped dig with `held` that removes `removed` cells spills at `at`, of the
/// `mineral` dug there, or nothing when it removes no ground.
fn spilled(held: &Held, removed: u32, (at, mineral): (Vec3, Mineral)) -> Option<Spill> {
    let (depth, want) = dig_power(breaker(held));
    let count = chunks(want, removed, depth);
    let stack = ore(mineral, count);
    (count > 0).then_some(Spill { at, stack })
}

/// Returns the sound of a blow of `tool` with `joules` on ground of `mineral` at `at`.
pub(in super::super) fn thud(at: Vec3, mineral: Mineral, (tool, joules): (Body, f32)) -> Impact {
    Impact {
        at,
        joules,
        cut: false,
        outer: Outer::Ground,
        struck: Body {
            stiffness: mineral.material().stiffness,
            mass: 40.0,
        },
        tool,
        deflected: false,
    }
}

impl Shaping<'_> {
    /// Returns true when `held` digs freeform: the shaped digs are not asked.
    pub(in super::super) fn free(&self, held: &Held) -> bool {
        self.digging.of(held) == DigMode::Free
    }

    /// Returns what a blow of `held` at planet position `pos` of `body` on `globe` comes to, read
    /// from the crater stamps `digs` and the regions `vox`: the gate of the pick holds for every
    /// cell removed, and the pack must hold the stone of the fill.
    fn plan(
        &mut self,
        pos: DVec3,
        (globe, body, held): (&Globe, BodyId, &Held),
        (digs, vox): (&Digs, &Vox),
    ) -> Outcome {
        let mode = self.digging.of(held);
        let scale = (globe.leaf_level(), globe.radius());
        let Some((target, op)) = self.digging.struck(mode, pos, scale) else {
            return Outcome::Locked;
        };
        let place = (body, target.key);
        let dug = (vox, self.lit.as_deref());
        let last = default();
        let probe = Probe {
            globe,
            place,
            digs,
            dug,
            last,
        };
        let cell = |at: IVec3| probe.cell(at);
        let found = match mode {
            DigMode::Level => survey(target.level_cells(), cell, tool_tier(held)),
            _ => survey(target.block_cells(), cell, tool_tier(held)),
        };
        let cost = fill::units(found.filled);
        let lacking = || fill::lacking(&self.pack, cost);
        match found.refusal.clone().or_else(lacking) {
            Some(line) => Outcome::Refused(line),
            None if found.removed + found.filled == 0 => Outcome::Nothing,
            None => Outcome::Dig(place, op, found.removed, cost),
        }
    }

    /// Takes the `cost` units of basalt of a fill from the pack and says what it took, so the
    /// player sees the stone go.
    fn pay(&mut self, cost: u16) {
        let paid = cost > 0 && fill::pay(&mut self.pack, cost);
        if let Some(toasts) = self.toasts.as_mut().filter(|_| paid) {
            toasts.write(Toast::note(Icon::Pack, fill_words(cost)));
        }
    }

    /// Digs the block or levels the column the blow at `at` broke into: refuses it with the reason
    /// when it may not be made, else writes its op, takes the basalt of the fill from the pack, says
    /// what it took and spills the ore of the ground removed.
    pub(in super::super) fn dig(
        &mut self,
        at: Vec3,
        (terrain, location, held, anchor): (&Terrain, &Location, &Held, &Anchor),
        (spills, digs, vox): (&mut MessageWriter<Spill>, &Digs, Option<&mut Vox>),
        (sounds, flings, notice): (
            &mut MessageWriter<Impact>,
            &mut MessageWriter<Fling>,
            &mut Notice,
        ),
    ) {
        let globe: &Globe = terrain.globe();
        let pos = anchor.to_frame(at);
        let blow = striker(held, &Place::on(globe.gravity(), globe.record()));
        let mineral = dug_mineral(globe.record(), globe.seed(), pos, sunk(globe, pos));
        let Some(vox) = vox else {
            let why = (mineral, SHARED_WORDS.to_string());
            return reject_dig(at, why, blow, sounds, notice);
        };
        let (place, op, removed, cost) =
            match self.plan(pos, (globe, location.body, held), (digs, &*vox)) {
                Outcome::Dig(place, op, removed, cost) => (place, op, removed, cost),
                Outcome::Refused(line) => {
                    return reject_dig(at, (mineral, line), blow, sounds, notice);
                }
                Outcome::Locked => {
                    sounds.write(thud(at, mineral, blow));
                    return;
                }
                Outcome::Nothing => return,
            };
        if shape(globe, place, op, vox, digs).is_none() {
            return reject_dig(at, (mineral, SEAM_WORDS.to_string()), blow, sounds, notice);
        }
        self.pay(cost);
        spills.write_batch(spilled(held, removed, (at, mineral)));
        sounds.write(thud(at, mineral, blow));
        flings.write_batch(dig_clods(mineral, at, up(anchor, at)));
    }
}
