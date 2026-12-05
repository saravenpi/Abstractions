//! What the open screen shows, as plain data: the rows of the pack with the one lit, the details
//! of the focused one, the six slots of the hotbar and the load. The paint system draws it; tests
//! read it without building the screen.

use super::bench::{Bench, Pane};
use super::detail::{Detail, detail};
use super::lines::{Line, lines};
use crate::craft::build::{Look, Place};
use crate::craft::pack::{Burden, Pack, SLOTS};
use crate::life::Life;
use crate::ui::units::fixed;

/// The look the picture of a tool is drawn from.
pub type Shape = Option<Look>;

/// One row of the pack as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// The entry.
    pub line: Line,
    /// Whether it is lit: the cursor of the pack.
    pub lit: bool,
}

/// One slot of the hotbar as the screen shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    /// The word for its tool, such as "spear", or nothing for an empty slot.
    pub name: Option<String>,
    /// The silhouette of its tool.
    pub shape: Shape,
    /// How worn its tool is, 0 new to 1 broken.
    pub worn: f32,
    /// Whether it is the held slot.
    pub held: bool,
}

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
    /// The rows of the pack, grouped by kind.
    pub rows: Vec<Row>,
    /// The focused pack row's details, when the pack is non-empty and the cursor is in bounds.
    pub detail: Option<Detail>,
    /// The six slots of the hotbar.
    pub slots: Vec<Slot>,
    /// What the pack weighs on this world.
    pub burden: Burden,
    /// The load in words.
    pub status: String,
}

/// Returns the load in words: the mass carried against what the frame carries here, and the pace.
pub fn status(burden: &Burden) -> String {
    format!(
        "{} of {} kg carried, pace {}%",
        fixed(burden.load, 1),
        fixed(burden.capacity, 1),
        fixed(burden.pace * 100.0, 0)
    )
}

/// Returns the rows of `all`, the one under the cursor lit in the pack pane.
fn rows(bench: &Bench, all: Vec<Line>) -> Vec<Row> {
    all.into_iter()
        .enumerate()
        .map(|(at, line)| {
            let lit = bench.pane == Pane::Pack && at == bench.cursor;
            Row { line, lit }
        })
        .collect()
}

/// Returns the last word of the name of a tool: what it is, its picture showing what of.
fn word(name: &str) -> String {
    name.rsplit(' ').next().unwrap_or(name).to_string()
}

/// Returns the six slots of the hotbar of `pack`, wear read at `place`.
fn slots(pack: &Pack, place: &Place) -> Vec<Slot> {
    (0..SLOTS)
        .map(|at| {
            let item = pack.bar.slots[at].and_then(|id| pack.item(id));
            Slot {
                name: item.map(|i| word(&i.name())),
                shape: item.and_then(|i| i.shape()),
                worn: item.and_then(|i| i.worn(place)).unwrap_or(0.0),
                held: at == pack.bar.held,
            }
        })
        .collect()
}

/// Returns what the screen shows for `bench` and `pack` on `ground`.
pub fn scene(bench: &Bench, pack: &Pack, ground: &Ground) -> Scene {
    let all = lines(pack, &ground.place, ground.life);
    let detail = detail(pack, &all, bench.cursor, ground);
    Scene {
        rows: rows(bench, all),
        detail,
        slots: slots(pack, &ground.place),
        burden: ground.burden,
        status: status(&ground.burden),
    }
}
