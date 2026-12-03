//! Pause page: the entries, and the controls of where the player is. It freezes physics while
//! open in single player. In a session the world goes on, the
//! entries follow the session and the menu is built again when the session changes.

use avian3d::prelude::*;
use bevy::ecs::system::SystemParam;
use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::options::controls_here;
use super::pause_hud::{
    controls_column, corner_text, entries_column, foot, head, show_saved, state_line,
};
use super::recall::{Entry, LastEntry};
use super::{Menu, Nav};
use crate::net::{CloseLan, LeaveSession, OpenToLan, Session, in_session};
use crate::saves::ActiveWorld;
use crate::screens::Screen;
use crate::settings::{Labels, Persistent, Settings};
use crate::space::{Location, Travel};
use crate::ui::{Blurred, Icon, Tone, item, page_body, page_frame, theme};
use crate::world::WorldSeed;

/// A pause entry that talks to the network.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Online {
    /// Open the world to the local network.
    OpenToLan,
    /// Stop hosting on the local network.
    CloseLan,
    /// Leave the server for the title screen.
    Disconnect,
}

/// What one pause entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Does {
    /// Navigate, as every menu entry does.
    Go(Nav),
    /// Ask the network.
    Net(Online),
}

/// Marks the root of the pause menu.
#[derive(Component)]
struct PauseRoot;

/// Returns the pause entries for `session`, in order: icon, label and what each does. Joined to
/// a server there is nothing to save, since the server saves. Joined or hosting, the players
/// who share the session are an entry away.
pub(super) fn entries(session: &Session) -> Vec<(Icon, &'static str, Does)> {
    let resume = (Icon::Play, "Resume", Does::Go(Nav::Resume));
    let to = |menu: Menu| Does::Go(Nav::To(menu));
    let players = (Icon::Users, "Players", to(Menu::Players));
    let settings = (Icon::Settings, "Settings", to(Menu::Settings));
    let (listed, lan) = match session {
        Session::Joined { .. } => {
            return vec![
                resume,
                players,
                settings,
                (Icon::LogOut, "Disconnect", Does::Net(Online::Disconnect)),
                (Icon::Power, "Quit the game", Does::Go(Nav::Quit)),
            ];
        }
        Session::Hosting { .. } => (
            vec![resume, players, settings],
            (Icon::Close, "Close LAN", Does::Net(Online::CloseLan)),
        ),
        _ => (
            vec![resume, settings],
            (Icon::Wifi, "Open to LAN", Does::Net(Online::OpenToLan)),
        ),
    };
    let to_menu = (
        Icon::LogOut,
        "Save and quit to menu",
        Does::Go(Nav::ToTitle),
    );
    let quit = (Icon::Power, "Save and quit the game", Does::Go(Nav::Quit));
    [listed, vec![lan, to_menu, quit]].concat()
}

/// What the pause page reads besides the session: the world, where the player is, and the
/// keys as the settings and the keyboard layout print them.
#[derive(SystemParam)]
struct Around<'w> {
    seed: Option<Res<'w, WorldSeed>>,
    active: Option<Res<'w, ActiveWorld>>,
    location: Option<Res<'w, Location>>,
    settings: Res<'w, Persistent<Settings>>,
    labels: Labels<'w>,
}

/// Spawns the pause page over the blurred game: the entries on the left, under the line that
/// names the world or the session, and on the right the controls of where the player is, on
/// foot or in the ship. The entry used last takes the focus. A pause page already open is
/// replaced.
fn spawn(
    mut commands: Commands,
    session: Res<Session>,
    around: Around,
    last: Res<LastEntry>,
    open: Query<Entity, With<PauseRoot>>,
) {
    for root in &open {
        commands.entity(root).despawn();
    }
    let frame = (page_frame(theme::SCRIM), Blurred);
    let root = (PauseRoot, DespawnOnExit(Menu::Pause), frame);
    let root = commands.spawn(root).id();
    commands.spawn((head(), ChildOf(root)));
    let body = (page_body(FlexDirection::Row), ChildOf(root));
    let body = commands.spawn(body).id();
    commands.spawn((foot(), ChildOf(root)));
    let items = commands.spawn((entries_column(), ChildOf(body))).id();
    let corner = corner_text(&session, around.active.as_deref(), around.seed.as_deref());
    if !corner.is_empty() {
        commands.spawn((state_line(corner), ChildOf(items)));
    }
    let seated = around.location.as_deref().map(|at| at.travel) == Some(Travel::InShip);
    let keys = controls_here(seated, &around.settings, &around.labels.get());
    commands.spawn((controls_column(keys), ChildOf(body)));
    add_entries(&mut commands, items, &session, last.of(Menu::Pause, 0));
}

/// Spawns the entries of `session` in the column `items` and focuses entry `wanted`, or the
/// last one when there are fewer.
fn add_entries(commands: &mut Commands, items: Entity, session: &Session, wanted: usize) {
    let listed = entries(session);
    let wanted = wanted.min(listed.len() - 1);
    for (index, (symbol, name, does)) in listed.into_iter().enumerate() {
        let entry = (item(symbol, name, Tone::Plain), Entry(index));
        let mut spawned = commands.spawn((entry, ChildOf(items)));
        match does {
            Does::Go(nav) => spawned.insert(nav),
            Does::Net(online) => spawned.insert(online),
        };
        if index == wanted {
            spawned.insert(AutoFocus);
        }
    }
}

/// The requests the pause entries send.
type Wires<'w> = (
    MessageWriter<'w, OpenToLan>,
    MessageWriter<'w, CloseLan>,
    MessageWriter<'w, LeaveSession>,
);

/// Sends the request of an activated network entry. Disconnecting also leaves for the title.
fn on_online(
    event: On<Activate>,
    onlines: Query<&Online>,
    (mut open, mut close, mut leave): Wires,
    mut screen: ResMut<NextState<Screen>>,
) {
    match onlines.get(event.entity) {
        Ok(Online::OpenToLan) => {
            open.write(OpenToLan);
        }
        Ok(Online::CloseLan) => {
            close.write(CloseLan);
        }
        Ok(Online::Disconnect) => {
            leave.write(LeaveSession);
            screen.set(Screen::Title);
        }
        Err(_) => {}
    }
}

/// Freezes physics.
fn freeze(mut time: ResMut<Time<Physics>>) {
    time.pause();
}

/// Resumes physics.
fn thaw(mut time: ResMut<Time<Physics>>) {
    time.unpause();
}

/// Registers the pause menu systems. Escape closes the menu through the shared navigation.
/// Physics freezes only out of a session, and follows the session while the menu is open.
pub(super) fn plugin(app: &mut App) {
    let follow = (
        spawn,
        freeze.run_if(not(in_session)),
        thaw.run_if(in_session),
    );
    app.add_observer(on_online)
        .add_systems(
            OnEnter(Menu::Pause),
            (spawn, freeze.run_if(not(in_session))),
        )
        .add_systems(OnEnter(Menu::None), thaw)
        .add_systems(OnExit(Screen::Gameplay), thaw)
        .add_systems(
            Update,
            (
                show_saved,
                follow.run_if(resource_exists_and_changed::<Session>),
            )
                .run_if(in_state(Menu::Pause)),
        );
}
