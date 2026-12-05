//! The tracked recipe on the HUD: its name, then one line per ingredient with what the pack has
//! of what one craft takes, and where to get the first one missing on this planet. It stands on
//! the left edge under the quest tracker, follows the rules of the HUD (no panel, the HUD
//! shadow, text in `TEXT`, a check icon on a line that is met) and shows on foot and swimming
//! only, while a recipe is tracked.

use bevy::prelude::*;

use super::context::Element;
use super::fade::{Quiet, gate};
use crate::craft::Pack;
use crate::craft::build::hint::hint;
use crate::craft::build::track::{Line, lines, tracked};
use crate::craft::matter::Mineral;
use crate::journey::hud::{TOP, WIDTH};
use crate::screens::Screen;
use crate::ui::{Icon, Role, Tone, icon, text, theme};
use crate::universe::PlanetRecord;
use crate::world::Terrain;

/// Pixels from the top of the quest tracker to the recipe tracker: room for its three lines.
const BELOW_QUEST: f32 = 96.0;

/// The ore the tracker reads an any-ore input with: the one the pack holds comes first anyway.
const CHOSEN: Mineral = Mineral::Basalt;

/// Marks the column of the recipe tracker.
#[derive(Component)]
pub(super) struct RecipeLines;

/// One line of the tracker: its words and whether it is met.
pub type Row = (String, bool);

/// Returns the column of the recipe tracker, empty and quiet until a recipe is tracked.
pub(super) fn block() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(theme::HUD_EDGE),
        top: px(TOP + BELOW_QUEST),
        width: px(WIDTH),
        flex_direction: FlexDirection::Column,
        ..default()
    };
    (
        RecipeLines,
        gate(Element::Recipe),
        Quiet(true),
        node,
        Pickable::IGNORE,
    )
}

/// Returns the first words of a hint, up to its first colon or full stop: "In veins from 0.6 m down".
fn short(words: &str) -> &str {
    let cut = words.split(": ").next().unwrap_or(words);
    cut.split(". ").next().unwrap_or(cut).trim_end_matches('.')
}

/// Returns the name of the recipe `pack` tracks and its lines, the first missing one with where
/// to get it on the world of `record`, or nothing while no recipe is tracked.
pub fn rows(pack: &Pack, record: Option<&PlanetRecord>) -> Option<(&'static str, Vec<Row>)> {
    let bp = tracked(pack)?;
    let mut hinted = false;
    let line = |line: Line| {
        let mut words = format!("{}  {} / {}", line.name, line.have, line.count);
        if !line.met() && !hinted {
            hinted = true;
            let said = hint(&line.need, CHOSEN, record);
            words = format!("{words}, {}", short(&said.words).to_lowercase());
        }
        (words, line.met())
    };
    Some((
        bp.name,
        lines(bp, pack, CHOSEN).into_iter().map(line).collect(),
    ))
}

/// Returns one line of the tracker: a check icon when it is met, and its words.
fn row((words, met): Row) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let mark = Node {
        display: [Display::None, Display::Flex][usize::from(met)],
        ..default()
    };
    let check = (mark, children![icon(Icon::Check, Tone::Plain)]);
    (
        node,
        children![check, text(words, Role::Small, theme::TEXT)],
    )
}

/// Returns the line that names the tracked recipe: the icon of the workshop and the name.
fn title(name: &str) -> impl Bundle {
    let row = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        ..default()
    };
    let said = text(name, Role::Small, theme::TEXT);
    (row, children![icon(Icon::Workshop, Tone::Plain), said])
}

/// Writes the tracker again when the pack or the planet changes, and quiets it while no recipe
/// is tracked.
pub(super) fn fill(
    pack: Res<Pack>,
    terrain: Option<Res<Terrain>>,
    block: Single<(Entity, &mut Quiet), With<RecipeLines>>,
    mut commands: Commands,
) {
    let (root, mut quiet) = block.into_inner();
    let record = terrain.as_ref().map(|terrain| *terrain.globe().record());
    let shown = rows(&pack, record.as_ref());
    quiet.set_if_neq(Quiet(shown.is_none()));
    let mut column = commands.entity(root);
    column.despawn_children();
    let Some((name, lines)) = shown else {
        return;
    };
    column.with_children(|parent| {
        parent.spawn(title(name));
        for line in lines {
            parent.spawn(row(line));
        }
    });
}

/// Registers the recipe tracker.
pub(super) fn plugin(app: &mut App) {
    let changed =
        resource_exists_and_changed::<Pack>.or_else(resource_exists_and_changed::<Terrain>);
    let fill = fill.run_if(resource_exists::<Pack>).run_if(changed);
    app.add_systems(Update, fill.run_if(in_state(Screen::Gameplay)));
}
