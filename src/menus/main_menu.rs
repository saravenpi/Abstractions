//! Main menu shown over the title screen, on the page skeleton every menu shares.

use bevy::input_focus::AutoFocus;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::board::{entries_board, plate};
use super::recall::{Entry, LastEntry};
use super::update::{check_item, offer};
use super::{Menu, Nav};
use crate::saves::{SaveDir, Starter, WorldEntry, list};
use crate::ui::{
    Icon, Line, Role, Tone, hints, icon, item, item_with, label, legend, page_body, page_foot,
    page_frame, page_head, theme,
};

/// Resumes the world stored in this component.
#[derive(Component)]
struct Continue(WorldEntry);

/// The entries below Continue, in order: icon, label and what each does. The update check and
/// Quit come after them.
const ENTRIES: [(Icon, &str, Nav); 4] = [
    (Icon::Planet, "Worlds", Nav::To(Menu::Worlds)),
    (Icon::Plus, "New world", Nav::To(Menu::NewGame)),
    (Icon::Users, "Multiplayer", Nav::To(Menu::Multiplayer)),
    (Icon::Settings, "Settings", Nav::To(Menu::Settings)),
];

/// The keys of the menu, shown in its footer.
const HINTS: [(&str, &str); 2] = [("Choose", "Up Down"), ("Open", "Enter")];

/// Position of the "Check for updates" entry. Quit is the one after it.
const CHECK: usize = ENTRIES.len() + 1;

/// The Continue item: its icon, its label and the muted name of the world it resumes, on one
/// line of body text.
fn continue_item(name: &str) -> impl Bundle {
    let node = Node {
        column_gap: px(theme::GAP_S),
        overflow: Overflow::clip(),
        ..default()
    };
    let pieces = children![
        icon(Icon::Play, Tone::Plain),
        label("Continue", Role::Body, Tone::Plain),
        label(name, Role::Small, Tone::Muted),
    ];
    item_with(0, (Line(Role::Body), node, pieces))
}

/// The name of the game, big and bare in the bottom right corner of the content zone, over the
/// title picture.
fn game_name() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        right: px(0.0),
        bottom: px(0.0),
        ..default()
    };
    (
        node,
        Line(Role::Title),
        children![label("Abstractions", Role::Title, theme::TEXT)],
    )
}

/// Spawns the page root with the version of the game in its heading zone, and returns the
/// root. It has no veil: the title picture behind it shows at full light.
fn open(commands: &mut Commands) -> Entity {
    let version = label(
        format!("Version {}", env!("CARGO_PKG_VERSION")),
        Role::Small,
        theme::TEXT_2,
    );
    let root = (DespawnOnExit(Menu::Main), page_frame(Color::NONE));
    let root = commands.spawn(root).id();
    commands.spawn((page_head(children![version]), ChildOf(root)));
    root
}

/// Spawns `entry` as entry `index` of the column `items`, and returns it with its index.
fn add(
    commands: &mut Commands,
    items: Entity,
    index: usize,
    entry: impl Bundle,
) -> (usize, Entity) {
    let spawned = commands.spawn((entry, Entry(index), ChildOf(items)));
    (index, spawned.id())
}

/// Spawns the entries on the panel `items` and returns each with its index. The line about a
/// newer release sits above them, hidden until there is one, and never takes the focus.
fn fill(commands: &mut Commands, items: Entity, dir: &SaveDir) -> Vec<(usize, Entity)> {
    commands.spawn((offer(), ChildOf(items)));
    let mut entries = Vec::new();
    if let Some(entry) = list(&dir.0).into_iter().next() {
        let resume = (continue_item(&entry.save.name), Continue(entry));
        entries.push(add(commands, items, 0, resume));
    }
    for (index, (symbol, name, nav)) in ENTRIES.into_iter().enumerate() {
        let entry = (item(symbol, name, Tone::Plain), nav);
        entries.push(add(commands, items, index + 1, entry));
    }
    entries.push(add(commands, items, CHECK, check_item()));
    let quit = (item(Icon::Power, "Quit", Tone::Plain), Nav::Quit);
    entries.push(add(commands, items, CHECK + 1, quit));
    entries
}

/// Spawns the main menu on the page skeleton: the version in the heading zone, the
/// entries in the content zone and the keys in the footer zone. The entry used last takes the
/// focus.
fn spawn(mut commands: Commands, dir: Res<SaveDir>, last: Res<LastEntry>) {
    let root = open(&mut commands);
    let body = (page_body(FlexDirection::Column), ChildOf(root));
    let body = commands.spawn(body).id();
    let items = commands.spawn((entries_board(), ChildOf(body))).id();
    commands.spawn((game_name(), ChildOf(body)));
    let keys = (plate(theme::ROW_HEIGHT), children![legend(hints(&HINTS))]);
    commands.spawn((page_foot(children![keys]), ChildOf(root)));
    let entries = fill(&mut commands, items, &dir);
    let wanted = last.of(Menu::Main, entries[0].0);
    let found = entries.iter().find(|(index, _)| *index == wanted);
    commands
        .entity(found.unwrap_or(&entries[0]).1)
        .insert(AutoFocus);
}

/// Resumes the most recent world.
fn on_activate(event: On<Activate>, resumes: Query<&Continue>, mut starter: Starter) {
    if let Ok(resume) = resumes.get(event.entity) {
        starter.start(resume.0.clone());
    }
}

/// Registers the main menu systems.
pub(super) fn plugin(app: &mut App) {
    app.add_observer(on_activate)
        .add_systems(OnEnter(Menu::Main), spawn);
}
