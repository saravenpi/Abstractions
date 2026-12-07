//! What a blow on the ground works on, read before the face cracks: the pit of a freeform blow, or
//! the block or the column of a shaped one, with the energy it takes to open. A block or a level cut
//! takes the work of every cell it removes, each by its own stone, so a shaped dig is no faster
//! through hard stone than a freeform one. A cut that will be refused takes none: the dig goes on at
//! once and says why.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::hollow::Pit;
use super::super::tier::tool_tier;
use super::pit::pit;
use super::survey::Probe;
use super::{DigMode, Digging, fill};
use crate::craft::Pack;
use crate::craft::wield::Held;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::vox::{Lit, Vox};

/// What a blow on the ground works on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Work {
    /// The first blow of a level dig: it locks the height and opens nothing.
    Lock,
    /// A pit, which opens once the blows put in this many joules.
    Open(Pit, f32),
}

/// What the work of a blow is read from: the mode and its aim, the dug regions and the pack that
/// pays a fill.
#[derive(SystemParam)]
pub(crate) struct Gauge<'w> {
    /// The mode, the locked height and the aim.
    digging: Res<'w, Digging>,
    /// The dug regions, missing where the session opens none.
    vox: Option<Res<'w, Vox>>,
    /// The living regions, which say where dug ground is air.
    lit: Option<Res<'w, Lit>>,
    /// The pack a fill takes its stone from.
    pack: Res<'w, Pack>,
}

impl Gauge<'_> {
    /// Returns what a face struck by `held` at planet position `pos` of `body` on `globe` works on,
    /// read through the crater stamps `digs`: the pit of a freeform blow, else what [`Self::shaped`]
    /// gives.
    pub(in super::super) fn judged(
        &self,
        held: &Held,
        (globe, body): (&Globe, BodyId),
        digs: &Digs,
        pos: DVec3,
    ) -> Option<Work> {
        let mode = self.digging.of(held);
        if mode != DigMode::Free {
            return self.shaped((held, mode), (globe, body), digs, pos);
        }
        let empty = Vox::default();
        let vox = self.vox.as_deref().unwrap_or(&empty);
        let dent = pit(globe, digs, (vox, self.lit.as_deref()), (body, pos));
        Some(Work::Open(dent.pit, dent.need))
    }

    /// Returns what a blow of `held` in shaped `mode` at `pos` works on: the block or the column
    /// with the work of every cell it removes, or the lock of the first blow of a level dig.
    /// Returns nothing when the cut will be refused.
    fn shaped(
        &self,
        (held, mode): (&Held, DigMode),
        (globe, body): (&Globe, BodyId),
        digs: &Digs,
        pos: DVec3,
    ) -> Option<Work> {
        let scale = (globe.leaf_level(), globe.radius());
        let Some(target) = self.digging.aimed(mode, pos, scale) else {
            return Some(Work::Lock);
        };
        let probe = Probe {
            globe,
            place: (body, target.key),
            digs,
            dug: (self.vox.as_deref()?, self.lit.as_deref()),
            last: default(),
        };
        let found = probe.found(mode, &target, tool_tier(held));
        let lacking = || fill::lacking(&self.pack, fill::mass(found.filled));
        let barred = found.refusal.clone().or_else(lacking);
        let pit = Pit {
            body,
            key: target.key,
            at: target.at,
            mode,
        };
        barred.is_none().then_some(Work::Open(pit, found.work))
    }
}
