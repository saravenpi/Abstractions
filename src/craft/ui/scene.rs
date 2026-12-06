//! What the open screen shows, as plain data: the list of the Pack tab, the count of the grid and
//! the load. The paint system draws it; tests read it without building the screen.

use super::bench::Bench;
use super::stock::{Entry, entries};
use crate::craft::build::Place;
use crate::craft::pack::{Burden, Pack, SLOTS};
use crate::life::Life;

/// Where the screen is open: the world a tool is used on, the life that names tissues and what
/// the pack weighs here.
pub struct Ground<'a> {
    /// The world.
    pub place: Place,
    /// The life underfoot and the terrain seed of its planet.
    pub life: Option<(&'a Life, u64)>,
    /// What the pack weighs here.
    pub burden: Burden,
}

/// Everything the screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    /// The rows of the list of the Pack tab, narrowed by its group and its search.
    pub list: Vec<Entry>,
    /// The storage slots in use and how many the pack has, or why the grid is empty.
    pub count: String,
    /// What the pack weighs on this world.
    pub burden: Burden,
}

/// Returns what the heading over the grid says of `pack`: the slots in use against the room, or
/// in words why the grid is empty.
pub fn count(pack: &Pack) -> String {
    let stored = pack.grid.iter().skip(SLOTS).flatten().count();
    let carried = pack.grid.iter().take(SLOTS).flatten().count();
    match (stored, carried) {
        (0, 0) => "Empty".to_string(),
        (0, _) => "All on the hotbar".to_string(),
        _ => format!("{stored} / {}", pack.capacity().saturating_sub(SLOTS)),
    }
}

/// Returns what the screen shows for `bench` and `pack` on `ground`.
pub fn scene(bench: &Bench, pack: &Pack, ground: &Ground) -> Scene {
    let narrow = (bench.group, bench.pack_search.as_str());

    Scene {
        list: entries(pack, (&ground.place, ground.life), narrow),
        count: count(pack),
        burden: ground.burden,
    }
}
