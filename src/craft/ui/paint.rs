//! Draws the open screen from the bench and the pack: the worn slots, the pack grid, the Craft tab
//! and the Recipes guide, 3D previews and hotbar slots.

use bevy::prelude::*;

use super::bench::{Bench, Pane};
use super::here::Here;
use super::load::load_bar;
use super::scene::{Ground, Scene, scene};
use super::view::{Count, Holder, Tabbed};
use super::view_tabs::pill_row;
use super::{
    catalog_panel, catalog_result, catalog_ui, figure, grid_detail, guide, keep, legend, shelf,
    slots, stock_rows, tiles,
};
use crate::craft::build::Place;
use crate::craft::build::station::{AWAY, Station};
use crate::craft::chest::hold::Holds;
use crate::craft::chest::{ChestWorld, stock};
use crate::craft::pack::{Burden, Pack};
use crate::ui::{Icon, Line, Role, caps, notice_row, text, theme};
use crate::universe::PlanetRecord;

/// What a holder is filled from: the scene, the pack, the bench, the place and the station in
/// reach.
type Seen<'a> = (
    &'a Scene,
    &'a Pack,
    &'a Bench,
    &'a Place,
    (Option<Station>, Option<&'a PlanetRecord>, &'a Pack),
);

/// Spawns the category pills of the open tab under `parent` in a row that wraps, on Craft under
/// where it makes things, then on its own line, which wraps, on the guide what it lists, and on
/// Craft why only hand recipes show when no `station` is in reach.
fn pills(parent: &mut ChildSpawnerCommands, bench: &Bench, station: Option<Station>) {
    let listing = bench.listing(station);
    if bench.pane == Pane::Craft {
        let head = tiles::craft_head(station);
        parent.spawn((Node::default(), Line(Role::Small), children![caps(&head)]));
    }
    parent.spawn(pill_row()).with_children(|row| {
        catalog_ui::categories(row, bench.category, listing.categories());
    });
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
    let (_, pack, bench, place, (station, record, cargo)) = seen;
    let on_guide = bench.pane == Pane::Recipes;
    match holder {
        Holder::Categories => pills(parent, bench, station),
        Holder::Recipes => shelf::recipe_list(parent, pack, (bench, station)),
        Holder::Recipe => catalog_panel::recipe_head(parent, pack, (bench, station)),
        Holder::Needs => {
            catalog_panel::recipe_needs(parent, (pack, bench, station), (cargo, record));
        }
        Holder::Makes => catalog_result::recipe_makes(parent, (pack, bench, station), place),
        Holder::Craft if on_guide => guide::deeds(parent, pack, (bench, station)),
        Holder::Craft => catalog_panel::catalog_deeds(parent, (pack, cargo), (bench, station)),
        _ => {}
    }
}

/// Spawns what `holder` shows of `shown` under `parent`.
fn fill(parent: &mut ChildSpawnerCommands, holder: Holder, seen: Seen<'_>) {
    let (shown, pack, bench, place, _) = seen;
    let at = bench.selected_slot;
    let empty = pack.grid.iter().all(Option::is_none);
    match holder {
        Holder::Tabs => tiles::tabs(parent, bench.pane),
        Holder::Load => load_bar(parent, &shown.burden),
        Holder::Groups => stock_rows::group_tabs(parent, bench.group),
        Holder::Rows => stock_rows::spawn_rows(parent, &shown.list, (at, empty)),
        Holder::Worn => figure::worn(parent, pack, bench.held),
        Holder::List => keep::pack_grid(parent, pack, bench, place),
        Holder::Detail => grid_detail::inspect_slot(parent, pack, at, place),
        Holder::PackDeeds => grid_detail::offers::spawn_deeds(parent, pack, at, &bench.note),
        Holder::Slots => slots::slots_from_pack(parent, pack, bench, place),
        Holder::Legend => {
            parent.spawn(legend::row(legend::of(bench.pane)));
        }
        _ => workshop(parent, holder, seen),
    }
}

/// Returns the cargo of the hold standing at the base under `holds` among `chests`, counted as a
/// pack that knows the recipes of `pack`: what fittings are built from. Empty with no hold there.
pub(super) fn cargo_of(holds: Option<&Holds>, chests: Option<&ChestWorld>, pack: &Pack) -> Pack {
    let docked = holds.and_then(|holds| holds.docked);
    let cargo = docked
        .zip(chests)
        .and_then(|(id, world)| stock::cargo(world, id));
    let mut cargo = cargo.unwrap_or_default();
    cargo.book.clone_from(&pack.book);
    cargo
}

/// Redraws the screen when the bench or the pack changes. A holder of cells is built again only
/// when the shape of the pack changed: [`keep::restyle`] draws its cells again in place.
pub(super) fn draw(
    (bench, pack, burden): (Res<Bench>, Res<Pack>, Res<Burden>),
    (here, holds, chests): (Here, Option<Res<Holds>>, Option<Res<ChestWorld>>),
    holders: Query<(Entity, &Holder, Option<&keep::Built>)>,
    mut words: Query<&mut Text, With<Count>>,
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
    let cargo = cargo_of(holds.as_deref(), chests.as_deref(), &pack);
    let count = |mut said: Mut<Text>| said.0.clone_from(&shown.count);
    words.iter_mut().for_each(count);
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
            (here.station(), record.as_ref(), &cargo),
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
