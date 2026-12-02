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
    Icon, Tone, hints, icon, item, item_with, label, legend, page_body, page_foot, page_frame,
    page_head, page_title, theme, words,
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

/// The Continue item: its icon, its label and the muted name of the world it resumes. The two
/// texts differ in size and stand on one baseline; the icon is centred on them.
fn continue_item(name: &str) -> impl Bundle {
    item_with(
        0,
        (
            Node {
                align_items: AlignItems::Center,
                column_gap: px(theme::GAP_S),
                overflow: Overflow::clip(),
                ..default()
            },
            children![
                icon(Icon::Play, Tone::Plain),
                (
                    words(),
                    children![
                        label("Continue", theme::FONT_BODY, Tone::Plain),
                        label(name, theme::FONT_SMALL, Tone::Muted),
                    ],
                ),
            ],
        ),
    )
}

/// Spawns the page root with its heading and returns the root. It has no veil: the title
/// picture behind it shows at full light.
fn open(commands: &mut Commands) -> Entity {
    let name = (
        plate(theme::LINE_HEADING),
        children![page_title("Abstractions")],
    );
    let root = (DespawnOnExit(Menu::Main), page_frame(Color::NONE));
    let root = commands.spawn(root).id();
    commands.spawn((page_head(children![name]), ChildOf(root)));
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

/// Spawns the main menu on the page skeleton: the name of the game in the heading zone, the
/// entries in the content zone and the keys in the footer zone. The entry used last takes the
/// focus.
fn spawn(mut commands: Commands, dir: Res<SaveDir>, last: Res<LastEntry>) {
    let root = open(&mut commands);
    let body = (page_body(FlexDirection::Column), ChildOf(root));
    let body = commands.spawn(body).id();
    let items = commands.spawn((entries_board(), ChildOf(body))).id();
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
