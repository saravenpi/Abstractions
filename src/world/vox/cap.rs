//! The caps of the dug ground: a region takes 4,096 cuts and a world 262,144 cuts and regions, the caps
//! a server keeps, so a world dug alone can always be opened to other players.

use abstractions_net::wire::{CarveRefusal, worn};

use super::key::RegionKey;
use super::region::Region;
use super::store::Vox;
use crate::universe::BodyId;

/// Returns how many ops of `region` have a shape: its cuts, without the craters it took in.
fn cuts(region: &Region) -> usize {
    let shaped = region.ops.iter().filter(|op| op.shape().is_some());
    shaped.count()
}

/// Returns the words the HUD shows when the ground takes no more cuts, with the reason `why`.
pub fn worn_words(why: CarveRefusal) -> &'static str {
    match why {
        CarveRefusal::Region => {
            "This ground has been dug too much to dig further: this patch is full"
        }
        CarveRefusal::World => {
            "This ground has been dug too much to dig further: the world is full"
        }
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
    /// full, or the world is.
    pub fn worn(&self, body: BodyId, key: RegionKey) -> Option<CarveRefusal> {
        let here = self.region(body, key).map_or(0, cuts);
        let world: usize = self.each().map(|(.., region)| 1 + cuts(region)).sum();
        worn(here, world)
    }
}
