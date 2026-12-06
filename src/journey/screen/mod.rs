//! The journey screen over the blurred game, laid out like the Workshop: the current quest step
//! and how far the quests are across the top, then a glass shelf on the left whose list alone
//! scrolls, and a glass panel on the right, always in view, with its actions pinned at its
//! bottom.
//!
//! ```text
//! +- goal ------------------------------------------------------------------------+
//! | [route] Step 3 of 15: Stone in hand        Quests [###-------] 2 of 15  [Skip X] |
//! |         Look at a rock and hold left click                                      |
//! +---------------------------------------------------------------------------------+
//! +- shelf ---------------------+   +- panel ---------------------------------------+
//! | [Quests <-] [Achievements ->]|   | [#] Stone in hand            (fixed)          |
//! | +- scrolls --------------+   |   | +- scrolls --------------------------------+  |
//! | | SURVIVE        5 of 15 |   |   | | What to do, Goal, So far, Needs, Opens    |  |
//! | | [#] Awake         Done |   |   | +-------------------------------------------+  |
//! | | [#] Logs  Needs Armed  |   |   | [Current step C] [Hide tracker H]  (fixed)    |
//! | +------------------------+   |   +-----------------------------------------------+
//! +------------------------------+
//! ```
//!
//! - [`order`] says what each list holds and in which order; [`words`] says how an entry stands.
//! - [`shape`] holds the shapes: the tile of an entry and the glass columns.
//! - [`goal`], [`shelf`], [`detail`] and [`foot`] write the goal, the list, and the panel.
//! - [`page`] spawns the empty page; [`paint`] fills it again when it changes.
//! - [`open`] opens and closes the screen; [`hands`] reads its keys and its clicks.

pub mod detail;
pub mod foot;
pub mod goal;
pub mod hands;
pub mod open;
pub mod order;
pub mod page;
pub mod paint;
pub mod shape;
pub mod shelf;
pub mod words;

#[cfg(test)]
mod rig;
#[cfg(test)]
mod tests_keys;
#[cfg(test)]
mod tests_order;
#[cfg(test)]
mod tests_screen;
#[cfg(test)]
mod tests_shape;
#[cfg(test)]
mod tests_view;

use bevy::prelude::*;

/// Whether the journey screen is open. The game keeps running under it.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Journey {
    /// The screen is hidden.
    #[default]
    Closed,
    /// The screen is shown.
    Open,
}

/// Run condition: the journey screen is open.
pub fn shown(state: Option<Res<State<Journey>>>) -> bool {
    state.is_some_and(|state| *state.get() == Journey::Open)
}

/// The two lists of the shelf.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum List {
    /// The steps of the quests, in order.
    #[default]
    Quests,
    /// Every achievement of the tree, grouped by branch.
    Achievements,
}

/// What the open screen shows: the open list and the entry chosen in each list. A change
/// draws the page again.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct View {
    /// The list the shelf shows.
    pub list: List,
    /// The place of the chosen step in the quests.
    pub quest: usize,
    /// The place of the chosen achievement in the list of achievements.
    pub node: usize,
}

impl View {
    /// Returns the place of the chosen entry in the open list.
    pub const fn chosen(&self) -> usize {
        match self.list {
            List::Quests => self.quest,
            List::Achievements => self.node,
        }
    }

    /// Returns the view with `place` chosen in the open list.
    pub const fn choose(self, place: usize) -> Self {
        match self.list {
            List::Quests => Self {
                quest: place,
                ..self
            },
            List::Achievements => Self {
                node: place,
                ..self
            },
        }
    }
}

/// Registers the journey screen.
pub(super) fn plugin(app: &mut App) {
    let open = (
        hands::choose,
        hands::switch,
        hands::acts,
        paint::redraw.run_if(paint::stale),
    );
    let toggle = crate::screens::playing.pipe(open::toggle);
    app.init_state::<Journey>()
        .init_resource::<View>()
        .add_systems(OnEnter(Journey::Open), open::enter)
        .add_observer(hands::pick)
        .add_systems(
            Update,
            (
                toggle
                    .run_if(in_state(crate::screens::Screen::Gameplay).or_else(shown))
                    .run_if(not(crate::ui::typing)),
                open.chain().run_if(in_state(Journey::Open)),
            ),
        );
}
