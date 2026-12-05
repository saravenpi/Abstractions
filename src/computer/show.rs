//! Building the rows of the level the map shows: the table of a system, of the stars of a
//! galaxy or of the galaxies, kept in [`Board`] for the map screen to list and to draw.

use bevy::prelude::*;

use super::board::Board;
use super::home::{arranged, beacon, homes, pinned};
use super::open::ready;
use super::scene::Scene;
use super::tab::Tab;

/// Seconds between two refreshes of what changes while flying: the distances of the system tab.
const REFRESH: f32 = 0.5;

/// Builds the rows when the tab asks for them, when the chart of known systems is finished,
/// when the ship enters or leaves a system or a galaxy, and twice a second on the system tab.
/// The row of home is pinned first while the ship is away from it.
fn rebuild(time: Res<Time>, scene: Scene, mut board: ResMut<Board>, mut since: Local<f32>) {
    *since += time.delta_secs();
    let moving = board.tab == Tab::System && *since >= REFRESH;
    let here = scene.here();
    if !(board.stale || moving || scene.charted() || here != board.here) {
        return;
    }
    *since = 0.0;
    let (heading, lines) = scene.table(board.tab, board.inside);
    let pin = pinned(board.tab, here, &scene.universe);
    let lines = arranged(lines, pin, &board.filter, board.sort);
    board.ship = scene.ship();
    board.here = here;
    board.home = homes(&scene.universe);
    board.beacon = beacon(&scene.universe, here, scene.clock.seconds);
    board.worlds = scene.worlds(&lines);
    board.fill(heading, lines);
}

/// Registers the system that builds the rows.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, rebuild.after(super::Input).run_if(ready));
}
