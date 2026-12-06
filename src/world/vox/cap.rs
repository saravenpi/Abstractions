//! The caps of the dug ground: a region takes 4,096 cuts and a world 262,144 cuts and regions, the caps
//! a server keeps, so a world dug alone can always be opened to other players.

use abstractions_net::wire::{CarveRefusal, worn};

use super::key::RegionKey;
use super::op::Op;
use super::region::Region;
use super::store::Vox;
use crate::universe::BodyId;

/// Returns how many ops of `region` have a shape: its cuts, without the craters it took in.
fn cuts(region: &Region) -> usize {
    let shaped = region.ops.iter().filter(|op| op.shape().is_some());
    shaped.count()
}

/// Returns how many cuts and regions of `vox` a server counts: only a region with a footprint or a
/// cut reaches it, so a region that holds craters alone and draws nothing counts for nothing.
fn world(vox: &Vox) -> usize {
    let sent = vox.each().map(|(.., region)| (region.foot, cuts(region)));
    sent.filter(|(foot, cuts)| *foot != 0 || *cuts > 0)
        .map(|(_, cuts)| 1 + cuts)
        .sum()
}

/// Returns the words the HUD shows when the ground takes no more cuts, with the reason `why`.
pub fn worn_words(why: CarveRefusal) -> &'static str {
    match why {
        CarveRefusal::Region => "This ground is dug out. Dig somewhere else.",
        CarveRefusal::World => "This world is dug out. It takes no more digging.",
    }
}

impl Vox {
    /// Returns every region of every body, with its body and its key.
    pub fn each(&self) -> impl Iterator<Item = (BodyId, RegionKey, &Region)> {
        self.bodies
            .iter()
            .flat_map(|(body, map)| map.iter().map(move |(key, region)| (*body, *key, region)))
    }

    /// Returns why region `key` of `body` takes no more cuts, or nothing while it does: its log is
    /// full, or the world is, counted as a server counts it.
    pub fn worn(&self, body: BodyId, key: RegionKey) -> Option<CarveRefusal> {
        let here = self.region(body, key).map_or(0, cuts);
        worn(here, world(self))
    }

    /// Takes the newest op equal to `op` out of region `key` of `body` when the caps refuse it as the
    /// newest cut: its region or the world holds as many cuts as a server keeps without it, the world
    /// counted as a server counts it, where a region left with no cut and no footprint counts for
    /// nothing. Returns true when it took it out.
    pub fn take_back(&mut self, (body, key): (BodyId, RegionKey), op: Op) -> bool {
        let total = world(self);
        let region = self.bodies.get_mut(&body).and_then(|map| map.get_mut(&key));
        let Some(region) = region else {
            return false;
        };
        let Some(at) = region.ops.iter().rposition(|had| *had == op) else {
            return false;
        };
        let here = cuts(region);
        let gone = if here == 1 && region.foot == 0 { 2 } else { 1 };
        if worn(here.saturating_sub(1), total.saturating_sub(gone)).is_none() {
            return false;
        }
        region.ops.remove(at);
        region.taken = region.taken.wrapping_add(1);
        true
    }
}
