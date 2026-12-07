//! The work done on the ground: each blow puts its energy into the pit it strikes, and the pit opens
//! once it has the work its volume and its stone take. The lattice of the dug ground is half a metre,
//! too coarse to show the litre a blow takes off, so the hole grows by whole pits and the work of a
//! pit begun is kept while the robot strikes elsewhere. The rubble of each blow has already fallen,
//! so a pit forgotten loses work, never stone. The work is this machine's own: another player's
//! blows on the same pit add to theirs, and only the pit that opens travels.

use bevy::prelude::*;

use super::mode::DigMode;
use super::tune::PITS;
use crate::screens::Screen;
use crate::universe::BodyId;
use crate::world::vox::RegionKey;

/// What one blow works on: a lattice point a freeform blow opens, or the block or the column a
/// shaped blow cuts, by the point that names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pit {
    /// The planet.
    pub body: BodyId,
    /// The region whose lattice the point is counted in.
    pub key: RegionKey,
    /// The lattice point: the one a freeform blow opens, the low corner of a block, the centre of
    /// a levelled column.
    pub at: IVec3,
    /// The mode of the dig, so a block and a point at the same place are not one pit.
    pub mode: DigMode,
}

/// The work put into the pits begun, in joules, oldest first.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Hollow(Vec<(Pit, f32)>);

impl Hollow {
    /// Puts `joules` into `pit`, which opens at `need` joules. Returns the share of the work done,
    /// from 0 to 1, and true when this blow opens it: the pit is then forgotten. Past [`PITS`] pits
    /// the oldest is forgotten.
    pub fn work(&mut self, pit: Pit, joules: f32, need: f32) -> (f32, bool) {
        let at = match self.0.iter().position(|(known, _)| *known == pit) {
            Some(at) => at,
            None => {
                if self.0.len() >= PITS {
                    self.0.remove(0);
                }
                self.0.push((pit, 0.0));
                self.0.len() - 1
            }
        };
        let done = self.0[at].1 + joules.max(0.0);
        if done >= need {
            self.0.remove(at);
            return (1.0, true);
        }
        self.0[at].1 = done;
        (done / need, false)
    }
}

/// Forgets every pit begun once the world is left.
fn forget(mut hollow: ResMut<Hollow>) {
    *hollow = Hollow::default();
}

/// Registers the work on the pits.
pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Hollow>()
        .add_systems(OnExit(Screen::Gameplay), forget);
}
