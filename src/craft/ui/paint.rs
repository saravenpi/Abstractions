//! Draws the open screen from the bench and the pack: the worn slots, the pack grid, the Craft tab
//! and the Recipes guide, 3D previews and hotbar slots.

use bevy::prelude::*;

use super::bench::{Bench, Pane};
use super::here::Here;
use super::keys::{Bind, PACK_BINDS};
use super::load::load_bar;
use super::scene::{Ground, Scene, scene};
use super::view::{Holder, Tabbed, Words};
use super::{
    catalog_panel, catalog_ui, figure, grid_detail, guide, keep, legend, shelf, slots, tiles,
};
use crate::craft::build::Place;
use crate::craft::build::station::{AWAY, Station};
use crate::craft::pack::{Burden, Pack};
use crate::ui::{Icon, Role, Tone, action, notice_row, text, theme};
use crate::universe::PlanetRecord;

/// Spawns action buttons cleanly inside a horizontal strip alongside an optional note.
fn actions(parent: &mut ChildSpawnerCommands, binds: &[Bind], note: &str) {
    for bind in binds {
        let button = action(bind.icon, bind.label, bind.code, Tone::Plain);
        parent.spawn((bind.press, button));
    }
    if !note.is_empty() {
        let words = text(note, Role::Small, theme::TEXT);
        parent.spawn(notice_row(Icon::Info, (words, TextLayout::no_wrap())));
    }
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

/// Spawns what a holder of the Craft tab or the guide shows under `parent`: the recipe catalog.
/// The guide ends its panel with where to make the recipe, not with Make.
fn workshop(parent: &mut ChildSpawnerCommands, holder: Holder, seen: Seen<'_>) {
    let (_, pack, bench, place, (station, record)) = seen;
    let on_guide = bench.pane == Pane::Recipes;
    match holder {
        Holder::Categories => pills(parent, bench, station),
        Holder::Recipes => shelf::recipe_list(parent, pack, (bench, station)),
        Holder::Recipe => catalog_panel::recipe_head(parent, pack, (bench, station)),
        Holder::Needs => {
            catalog_panel::recipe_needs(parent, (pack, bench, station), (record, place))
        }
        Holder::Craft if on_guide => guide::deeds(parent, pack, (bench, station)),
        Holder::Craft => catalog_panel::catalog_deeds(parent, pack, (bench, station)),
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
        Holder::PackDeeds => actions(parent, &PACK_BINDS, &bench.note),
        Holder::Slots => slots::slots_from_pack(parent, pack, bench, place),
        Holder::Legend => {
            parent.spawn(legend::row(legend::of(bench.pane)));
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
    mut words: Query<&mut Text, With<Words>>,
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
    for mut said in &mut words {
        said.0.clone_from(&shown.status);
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

/// Shows the pane of the open tab, the guide on the pane of Craft.
pub(super) fn show_tab(bench: Res<Bench>, mut panes: Query<(&Tabbed, &mut Node)>) {
    for (Tabbed(pane), node) in &mut panes {
        show(node, *pane == bench.pane.drawn_on());
    }
}
