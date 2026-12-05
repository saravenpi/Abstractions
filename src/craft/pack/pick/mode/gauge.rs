//! What a block or a level dig costs in blows, read before the face cracks: as many as the hardest
//! stone the cut removes takes, so a shaped dig is no faster through hard stone than a freeform one.
//! A cut that will be refused takes none: the dig goes on at once and says why.

use bevy::ecs::system::SystemParam;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::super::tier::tool_tier;
use super::survey::Probe;
use super::{DigMode, Digging, fill};
use crate::craft::Pack;
use crate::craft::wield::Held;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::vox::{Lit, Vox};

/// What the blows of a shaped dig are read from: the mode and its aim, the dug regions and the
/// pack that pays a fill.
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
    /// Returns the blows a face struck by `held` at planet position `pos` of `body` on `globe`
    /// takes, and whether the last of them digs, when a freeform dig there takes `free`. A block or
    /// a level cut takes the blows of the hardest cell it removes, one at least; the first blow of
    /// a level dig only locks the height. Returns nothing when the shaped dig will be refused.
    pub(in super::super) fn judged(
        &self,
        held: &Held,
        (globe, body): (&Globe, BodyId),
        digs: &Digs,
        (pos, free): (DVec3, u8),
    ) -> Option<(u8, bool)> {
        let mode = self.digging.of(held);
        if mode == DigMode::Free {
            return Some((free, true));
        }
        let vox = self.vox.as_deref()?;
        let scale = (globe.leaf_level(), globe.radius());
        let Some(target) = self.digging.aimed(mode, pos, scale) else {
            return Some((1, false));
        };
        let probe = Probe {
            globe,
            place: (body, target.key),
            digs,
            dug: (vox, self.lit.as_deref()),
            last: default(),
        };
        let found = probe.found(mode, &target, tool_tier(held));
        let lacking = || fill::lacking(&self.pack, fill::units(found.filled));
        let barred = found.refusal.clone().or_else(lacking);
        barred.is_none().then_some((found.blows.max(1), true))
    }
}
