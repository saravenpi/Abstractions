//! Dug ground as voxels: below the height field, a pick that digs deeper than a crater opens a region,
//! a 64 m leaf column of 0.5 m cells held as bricks of signed distances. Each region keeps a log of
//! integer ops that replays the same everywhere, its footprint is cut out of the chunk mesh and collider,
//! and its bricks are drawn by dual contouring with a trimesh collider each.

mod base;
mod brick;
mod cap;
mod carve;
mod collide;
mod contour;
mod crystal;
mod cut;
mod embed;
mod floor;
mod grid;
mod job;
mod key;
pub(in crate::world) mod lit;
mod live;
mod mend;
mod op;
mod paint;
mod qef;
mod region;
#[cfg(test)]
mod rig;
mod save;
mod sdf;
mod sky;
mod sprout;
mod store;
pub mod tune;
mod view;

#[cfg(test)]
mod tests_cap;
#[cfg(test)]
mod tests_contour;
#[cfg(test)]
mod tests_cost;
#[cfg(test)]
mod tests_crystal;
#[cfg(test)]
mod tests_cut;
#[cfg(test)]
mod tests_drawn;
#[cfg(test)]
mod tests_floor;
#[cfg(test)]
mod tests_import;
#[cfg(test)]
mod tests_live;
#[cfg(test)]
mod tests_op;
#[cfg(test)]
mod tests_region;
#[cfg(test)]
mod tests_save;
#[cfg(test)]
mod tests_seam;
#[cfg(test)]
mod tests_sky;
#[cfg(test)]
mod tests_top;

use bevy::prelude::*;

pub use self::brick::matter;
pub use self::cap::worn_words;
pub use self::collide::Dug;
pub use self::cut::cuts_cell;
pub use self::floor::Bed;
pub use self::key::{RegionKey, locate, point};
pub use self::lit::Lit;
pub use self::mend::Recut;
pub use self::op::{Mode, Op};
pub use self::region::Region;
pub use self::save::{Bodies, Ground4, Kept};
pub use self::store::{Cuts, Vox};
use crate::screens::Screen;
use crate::world::digs::{self, Digs};
use crate::world::{Planet, chunks, streaming};

/// Run condition: the streamed planet has a region, or a region is still drawn.
fn lively(vox: Res<Vox>, lit: Res<Lit>, planet: Option<Res<Planet>>) -> bool {
    let here = planet.is_some_and(|planet| vox.regions(planet.body).next().is_some());
    here || !lit.shown.is_empty() || lit.busy()
}

/// Forgets the living regions of the world left behind.
fn forget(mut lit: ResMut<Lit>) {
    *lit = Lit::default();
}

/// Registers the regions, their saving, their drawing and the cut of the chunks under them.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Vox>()
        .init_resource::<Lit>()
        .init_resource::<save::Encoded>()
        .add_message::<Recut>()
        .add_systems(
            OnEnter(Screen::Loading),
            (forget, save::load.after(digs::load)),
        )
        .add_systems(
            Update,
            (
                (
                    carve::take_in
                        .run_if(resource_changed::<Digs>.or_else(resource_changed::<Vox>)),
                    mend::warm,
                    collide::host,
                )
                    .chain()
                    .run_if(streaming.and_then(lively)),
                chunks::mend_cuts.run_if(on_message::<Recut>.and_then(streaming)),
            ),
        )
        .add_systems(
            PostUpdate,
            mend::mend
                .run_if(lively)
                .before(TransformSystems::Propagate),
        )
        .add_systems(FixedUpdate, mend::land.run_if(|lit: Res<Lit>| lit.busy()));
}
