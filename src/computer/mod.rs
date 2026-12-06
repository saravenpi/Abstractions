//! The board computer: the atlas of discovered systems and galaxies, the course and fast
//! travel, the rows of each level of the map and the pieces a chart is drawn with. The map
//! screen itself is `crate::map::screen`.

mod arrow;
mod atlas;
mod board;
mod chart;
mod coast;
mod course;
mod detail;
mod empty;
mod facts;
mod feel;
mod format;
mod giant;
mod go;
mod groups;
mod hand;
mod home;
mod labels;
mod lens;
mod locate;
mod map;
mod moons;
mod odds;
mod open;
mod orbits;
mod reveal;
mod route;
mod rows;
mod scale;
mod scene;
mod season;
mod show;
pub(crate) mod sift;
mod stones;
mod tab;
mod track;
mod trip;
mod words;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_card;
#[cfg(test)]
mod tests_climate;
#[cfg(test)]
mod tests_close;
#[cfg(test)]
mod tests_detail;
#[cfg(test)]
mod tests_feel;
#[cfg(test)]
pub(crate) mod tests_fit;
#[cfg(test)]
mod tests_giant;
#[cfg(test)]
mod tests_go;
#[cfg(test)]
mod tests_hand;
#[cfg(test)]
mod tests_home;
#[cfg(test)]
mod tests_homeward;
#[cfg(test)]
mod tests_labels;
#[cfg(test)]
mod tests_lens;
#[cfg(test)]
mod tests_moons;
#[cfg(test)]
mod tests_nav;
#[cfg(test)]
mod tests_odds;
#[cfg(test)]
mod tests_panel;
#[cfg(test)]
pub(crate) mod tests_rig;
#[cfg(test)]
mod tests_rows;
#[cfg(test)]
mod tests_scale;
#[cfg(test)]
mod tests_sift;
#[cfg(test)]
mod tests_stones;
#[cfg(test)]
mod tests_tables;
#[cfg(test)]
mod tests_trip;
#[cfg(test)]
mod tests_words;

pub use crate::ui::Typing;
pub use crate::ui::units::distance;
pub use arrow::{arrow, bearing};
pub use atlas::Atlas;
pub use board::{Board, VISIBLE_ROWS};
pub use chart::{Dot, FILL, GRID, chart, flat, mark, span};
pub use coast::{KEY_SPEED, keyed};
pub use course::{
    Ask, FLY_HOME, HERE, NO_PLACE, Press, arrival, card_line, hud_line, press, running, status_line,
};
pub use detail::{Card, Row, card};
pub use empty::empty;
pub use facts::planet as record;
pub use go::Go;
pub use hand::{
    DOUBLE_CLICK, Hand, KEY_ZOOM, PIXELS_PER_NOTCH, REACH, RESET_KEY, SLOP, ZOOM_STEP, swipe,
    to_map, turn, zoom_keys,
};
pub use home::{arranged, beacon, homes, homeward, pinned, tab_of, toward};
pub use labels::{MOST_LABELS, Plea, place, room, scale_bar};
pub use lens::{Lens, MAX_ZOOM};
pub use locate::{body_point, here, ship_position, target_position, whereabouts};
pub use map::{SIZE, body, frame, label_at, ring, side, spot};
pub use moons::{MOON_STEP, MOON_ZOOM, host, is_moon, seen};
pub use odds::Odds;
pub use open::Computer;
pub use orbits::{circle, satellites};
pub use reveal::{HOME_NEIGHBOURS, REVEAL_CELLS, REVEAL_LY};
pub use route::{
    Block, Cancel, Destination, Engage, HOME_LABEL, Homeward, Keys, RouteStatus, Target,
};
pub use rows::{Line, View};
pub use scale::ship_dot;
pub use scene::Scene;
pub use season::{climate_line, direction};
pub use sift::{Sort, type_into};
pub use tab::Tab;
pub use track::Known;
pub use trip::{pace, same_galaxy, trip_seconds};
pub use words::temperature;

use bevy::prelude::*;

/// The systems that read the keyboard, the wheel and the pointer of the open screen.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Input;

/// Registers what the computer knows and how it learns it, without its screen: the
/// destination, the route status, the chart and the discovery systems.
pub(super) fn logic(app: &mut App) {
    app.init_resource::<Destination>()
        .init_resource::<RouteStatus>()
        .init_resource::<Board>()
        .init_resource::<Known>()
        .add_plugins(track::plugin);
}

/// Registers the computer resources and systems.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Typing>()
        .add_plugins((logic, open::plugin, hand::plugin, show::plugin));
}
