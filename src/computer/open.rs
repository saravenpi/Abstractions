//! Opening and closing the map screen: its key opens it everywhere, and the key of the board
//! computer opens it while seated in the ship.
//!
//! While the screen is open the keyboard and the mouse belong to it. The ship and the player
//! look at [`Computer`], or at `screens::in_control`, and let go of their controls, but the
//! throttle and the autopilot keep the ship flying; the pause menu does not open. The player
//! module frees the pointer.

use bevy::ecs::system::SystemParam;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use super::atlas::Atlas;
use super::board::Board;
use crate::audio::AudioCue;
use crate::menus::Menu;
use crate::screens::{Screen, WarmUp};
use crate::settings::{Persistent, Settings};
use crate::space::{Anchor, Location, Travel};
use crate::universe::Universe;

/// Whether the map screen is open. The game keeps running under it.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Computer {
    /// The screen is hidden.
    #[default]
    Closed,
    /// The screen is shown.
    Open,
}

/// What decides whether the computer opens or closes.
#[derive(SystemParam)]
struct Seat<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    settings: Res<'w, Persistent<Settings>>,
    screen: Res<'w, State<Screen>>,
    menu: Res<'w, State<Menu>>,
    warm: Option<Res<'w, State<WarmUp>>>,
    location: Option<Res<'w, Location>>,
    bench: Option<Res<'w, State<crate::craft::ui::Workshop>>>,
    chest: Option<Res<'w, State<crate::craft::chest::ChestScreen>>>,
}

/// Whether the player is in the world with no menu open, and seated in the ship.
pub(super) type Where = (bool, bool);

/// Which keys were pressed this frame: the map key, the key of the board computer, Escape.
pub(super) type Pressed = (bool, bool, bool);

impl Seat<'_> {
    /// Returns whether the player is in the world past the boot screen with no menu open, and
    /// whether they are seated in the ship.
    fn place(&self) -> Where {
        let hidden = self
            .warm
            .as_deref()
            .is_some_and(|warm| *warm.get() == WarmUp::Hidden);
        let menu = *self.menu.get() == Menu::None;
        let bench = self
            .bench
            .as_deref()
            .is_some_and(|b| *b.get() == crate::craft::ui::Workshop::Open);
        let chest = self
            .chest
            .as_deref()
            .is_some_and(|c| *c.get() == crate::craft::chest::ChestScreen::Open);
        let playing = *self.screen.get() == Screen::Gameplay && menu && !hidden && !bench && !chest;
        let seated = self.location.as_deref().map(|location| location.travel);
        (playing, playing && seated == Some(Travel::InShip))
    }

    /// Returns whether the map key, the key of the board computer and Escape were pressed.
    fn pressed(&self) -> Pressed {
        let keys = self.settings.controls.keys;
        (
            self.keys.just_pressed(keys.map),
            self.keys.just_pressed(keys.computer),
            self.keys.just_pressed(KeyCode::Escape),
        )
    }
}

/// Returns the state the screen moves to, if any: it opens on the map key anywhere in the
/// world and on the key of the board computer while seated, and closes on either key, on
/// Escape, or when the world or a menu takes the screen.
pub(super) fn next_state(
    open: bool,
    (playing, seated): Where,
    (map, tab, escape): Pressed,
) -> Option<Computer> {
    match open {
        true if !playing || map || tab || escape => Some(Computer::Closed),
        false if playing && (map || (tab && seated)) => Some(Computer::Open),
        _ => None,
    }
}

/// What the map screen tells the key that closes it.
type Told<'w> = (Res<'w, Board>, Option<Res<'w, crate::map::Desk>>);

/// Opens and closes the map. Closing on a key sounds a cancel; Escape already does. It runs only
/// while nothing is typed, see [`crate::map::not_typing`], or once the game is left: while a
/// search is typed or a pin named, every key types, and the screen stays. Escape with a search left over clears it
/// first. While the map has a level to go back to, Escape goes back first, and the map does it.
///
/// The state changes on the next frame. The pause menu opens only while the map is closed, so
/// the Escape that closes the screen does not also pause the game.
fn toggle(
    seat: Seat,
    state: Res<State<Computer>>,
    mut next: ResMut<NextState<Computer>>,
    (board, desk): Told,
    mut cues: MessageWriter<AudioCue>,
) {
    let open = *state.get() == Computer::Open;
    let (map, tab, escape) = seat.pressed();
    let back = open && desk.is_some_and(|desk| desk.can_go_back());
    let pressed = (map, tab, escape && board.filter.is_empty() && !back);
    let Some(wanted) = next_state(open, seat.place(), pressed) else {
        return;
    };
    next.set(wanted);
    if (pressed.0 || pressed.1) && !pressed.2 {
        cues.write(match wanted {
            Computer::Open => AudioCue::UiConfirm,
            Computer::Closed => AudioCue::UiCancel,
        });
    }
}

/// Drops the keyboard focus held by a row of the closed screen.
fn leave(mut focus: ResMut<InputFocus>) {
    focus.clear();
}

/// Run condition: the screen is open and the world it reads from exists.
pub(super) fn ready(
    state: Res<State<Computer>>,
    universe: Option<Res<Universe>>,
    anchor: Option<Res<Anchor>>,
    location: Option<Res<Location>>,
    atlas: Option<Res<Atlas>>,
) -> bool {
    let world = universe.is_some() && anchor.is_some() && location.is_some() && atlas.is_some();
    *state.get() == Computer::Open && world
}

/// Registers the open state and its systems.
pub(super) fn plugin(app: &mut App) {
    app.init_state::<Computer>()
        .add_systems(
            Update,
            toggle
                .before(super::Input)
                .run_if(crate::map::not_typing.or_else(not(in_state(Screen::Gameplay)))),
        )
        .add_systems(OnExit(Computer::Open), leave);
}
