//! Draws the open screen from the bench and the pack: the worn slots, the pack grid, the Craft tab
//! and the Recipes guide, 3D previews, hotbar slots, and tool solver cards.

use bevy::prelude::*;

use super::bench::{Bench, Pane};
use super::catalog_view::RecipesOnly;
use super::click::Press;
use super::here::Here;
use super::keys::{Bind, MAKE_BINDS, PACK_BINDS};
use super::scene::{Ground, Scene, scene};
use super::view::{Holder, Tabbed, ToolsOnly, Words};
use super::{
    cards, catalog_panel, catalog_ui, figure, grid_detail, guide, intent, keep, legend,
    shelf, slots, tiles,
};
use crate::craft::build::Place;
use crate::craft::build::station::{AWAY, Station};
use crate::craft::pack::{Burden, Pack};
use crate::ui::units::fixed;
use crate::ui::{Icon, Role, Tone, action, meter, notice_row, text, theme};
use crate::universe::PlanetRecord;

/// Spawns action buttons cleanly inside a horizontal strip alongside an optional note.
fn actions(parent: &mut ChildSpawnerCommands, binds: &[Bind], shown: bool, note: &str) {
    for bind in binds.iter().filter(|_| shown) {
        let tone = match bind.press {
            Press::Make => Tone::Accent,
            _ => Tone::Plain,
        };
        parent.spawn((bind.press, action(bind.icon, bind.label, bind.code, tone)));
    }
    if !note.is_empty() {
        let words = text(note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, (words, TextLayout::no_wrap())));
    }
}

/// Spawns the carry-load summary bar under `parent`: label, meter and carried over capacity.
fn load_bar(parent: &mut ChildSpawnerCommands, burden: &Burden) {
    let share = if burden.capacity > f32::EPSILON {
        (burden.load / burden.capacity).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let color = if burden.load > burden.capacity {
        theme::WARN
    } else {
        theme::TEXT
    };
    let words = format!(
        "{} / {} kg",
        fixed(burden.load, 1),
        fixed(burden.capacity, 1)
    );
    parent.spawn((
        text("Load", Role::Small, theme::TEXT_2),
        TextLayout::no_wrap(),
    ));
    parent.spawn(meter(theme::span(3), share));
    parent.spawn((text(words, Role::Small, color), TextLayout::no_wrap()));
}

/// What a holder is filled from: the scene, the pack, the bench, the place and the station in
/// reach.
type Seen<'a> = (
    &'a Scene,
    &'a Pack,
    &'a Bench,
    &'a Place,
    (Option<Station>, Option<&'a PlanetRecord>),
);

/// Spawns the category pills of the open tab under `parent`, then on the guide the line that says
/// what it lists, and on Craft the line that says why only hand recipes show when no `station`
/// is in reach.
fn pills(parent: &mut ChildSpawnerCommands, bench: &Bench, station: Option<Station>) {
    let listing = bench.listing(station);
    catalog_ui::categories(parent, bench.category, listing.categories());
    let line = match (bench.pane, station) {
        (Pane::Recipes, _) => Some(guide::GUIDE_LINE),
        (_, None) => Some(AWAY),
        _ => None,
    };
    if let Some(line) = line {
        let words = text(line, Role::Small, theme::TEXT_2);
        parent.spawn(notice_row(Icon::Info, words));
    }
}

/// Spawns what a holder of the Craft tab or the guide shows of `shown` under `parent`: the tools
/// part under the Tools category, the recipe catalog under any other, each left empty while
/// hidden. The guide ends its panel with where to make the recipe, not with Make.
fn workshop(parent: &mut ChildSpawnerCommands, holder: Holder, seen: Seen<'_>) {
    let (shown, pack, bench, _, (station, record)) = seen;
    let tools = guide::tools_shown(bench);
    let on_guide = bench.pane == Pane::Recipes;
    match holder {
        Holder::Categories => pills(parent, bench, station),
        Holder::Intents => tiles::intents(parent, bench.intent),
        Holder::Cards if tools => cards::cards(parent, &shown.tools, bench.intent),
        Holder::Deeds if tools => actions(parent, &MAKE_BINDS, shown.tools.is_ok(), &bench.note),
        Holder::Recipes if !tools => shelf::recipe_list(parent, pack, (bench, station)),
        Holder::Recipe if !tools => catalog_panel::recipe_head(parent, pack, (bench, station)),
        Holder::Needs if !tools => {
            catalog_panel::recipe_needs(parent, (pack, bench, station), record);
        }
        Holder::Craft if on_guide => guide::deeds(parent, pack, (bench, station)),
        Holder::Craft if !tools => catalog_panel::catalog_deeds(parent, pack, (bench, station)),
        _ => {}
    }
}

/// Spawns what `holder` shows of `shown` under `parent`.
fn fill(parent: &mut ChildSpawnerCommands, holder: Holder, seen: Seen<'_>) {
    let (shown, pack, bench, place, (station, _)) = seen;
    let at = bench.selected_slot;
    match holder {
        Holder::Tabs => tiles::tabs(parent, bench.pane, station),
        Holder::Load => load_bar(parent, &shown.burden),
        Holder::Worn => figure::worn(parent, pack, bench.held),
        Holder::List => keep::pack_grid(parent, pack, bench, place),
        Holder::Detail => grid_detail::inspect_slot(parent, pack, at, place, shown.detail.as_ref()),
        Holder::PackDeeds => actions(parent, &PACK_BINDS, true, &bench.note),
        Holder::Slots => slots::slots_from_pack(parent, pack, bench, place),
        Holder::Legend => {
            parent.spawn(legend::row(legend::of(bench.pane, bench.category)));
        }
        _ => workshop(parent, holder, seen),
    }
}

/// Redraws the screen when the bench or the pack changes. A holder of cells is built again only
/// when the shape of the pack changed: [`keep::restyle`] draws its cells again in place.
pub(super) fn draw(
    (bench, pack, burden): (Res<Bench>, Res<Pack>, Res<Burden>),
    here: Here,
    holders: Query<(Entity, &Holder, Option<&keep::Built>)>,
    mut words: Query<(&mut Text, &Words)>,
    mut commands: Commands,
) {
    let place = here.place();
    let record = here.planet().map(|planet| planet.record);
    let ground = Ground {
        place,
        life: here.life(),
        burden: *burden,
    };
    let shown = scene(&bench, &pack, &ground);
    for (mut said, which) in &mut words {
        said.0 = match which {
            Words::Status => shown.status.clone(),
            Words::Explain => intent::line(bench.intent).to_string(),
        };
    }
    for (entity, holder, built) in &holders {
        let shape = keep::shape(*holder, &pack);
        if shape.is_some() && built.copied() == shape {
            continue;
        }
        let mut held = commands.entity(entity);
        if let Some(shape) = shape {
            held.insert(shape);
        }
        held.despawn_children();
        let seen = (
            &shown,
            &*pack,
            &*bench,
            &place,
            (here.station(), record.as_ref()),
        );
        held.with_children(|parent| fill(parent, *holder, seen));
    }
}

/// Sets the display of `node` to shown when `on`, hidden otherwise, and marks it changed only
/// when that changes it.
fn show(mut node: Mut<Node>, on: bool) {
    let display = [Display::None, Display::Flex][usize::from(on)];
    if node.display != display {
        node.display = display;
    }
}

/// Shows the pane of the open tab, the guide on the pane of Craft, and there the tools part under
/// the Tools category or the recipe catalog under any other.
pub(super) fn show_tab(
    bench: Res<Bench>,
    mut panes: Query<(&Tabbed, &mut Node)>,
    mut tools_only: Query<&mut Node, (With<ToolsOnly>, Without<Tabbed>, Without<RecipesOnly>)>,
    mut recipes_only: Query<&mut Node, (With<RecipesOnly>, Without<Tabbed>, Without<ToolsOnly>)>,
) {
    for (Tabbed(pane), node) in &mut panes {
        show(node, *pane == bench.pane.drawn_on());
    }
    let tools = guide::tools_shown(&bench);
    tools_only.iter_mut().for_each(|node| show(node, tools));
    recipes_only.iter_mut().for_each(|node| show(node, !tools));
}
