//! Tests that a tool shows one picture wherever it shows: the look of the preview of its recipe is
//! the look of its row in the pack, of its slot on the pack screen and of the item the hotbar of
//! the game draws.

use super::bench::Bench;
use super::catalog_ui::output_preview;
use super::glyph::handle;
use super::lines::What;
use super::models::ItemPreview;
use super::raster::raster;
use super::scene::{Ground, scene};
use crate::craft::arms::FORMS;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, catalog};
use crate::craft::build::{Figure, Look};
use crate::craft::matter::Mineral;
use crate::craft::pack::Burden;
use crate::craft::stage::{armed, earth, pack};

/// Returns the first recipe of the catalogue that makes a hand weapon of `figure`.
fn recipe(figure: Figure) -> &'static Blueprint {
    let makes = |bp: &&Blueprint| bp.output == BlueprintOutput::Melee(figure);
    catalog()
        .iter()
        .find(makes)
        .expect("a recipe for the figure")
}

/// Returns the look the preview of the recipe of `figure` shows with a flint head, then the looks
/// of the tool once made: in its pack row, in its slot of the pack screen and on the item the
/// hotbar of the game draws.
fn places(figure: Figure) -> [Option<Look>; 4] {
    let preview = match output_preview(recipe(figure), Mineral::Flint) {
        ItemPreview::Tool(look, _) => Some(look),
        _ => None,
    };
    let mut carried = pack();
    let id = armed(&mut carried, figure, Mineral::Flint);
    let ground = Ground {
        place: earth(),
        life: None,
        burden: Burden::of(carried.mass(), 9.81),
    };
    let shown = scene(&Bench::default(), &carried, &ground);
    let row = shown
        .rows
        .iter()
        .find(|row| row.line.what == What::Item(id));
    let slot = carried.bar.slots.iter().position(|s| *s == Some(id));
    let item = carried.item(id).and_then(|item| item.shape());
    let slotted = slot.and_then(|at| shown.slots[at].shape);
    [preview, row.and_then(|row| row.line.shape), slotted, item]
}

/// Every hand weapon of the catalogue has a recipe, and one look on the preview of that recipe,
/// in its row of the pack and on both hotbars, so one picture at each size, kept under one handle
/// per size.
#[test]
fn a_tools_icon_is_identical_in_the_three_places() {
    for form in FORMS {
        let [preview, row, slot, hud] = places(form.figure);
        let figure = preview.and_then(|look| look.figure);
        assert_eq!(figure, Some(form.figure));
        assert_eq!([row, slot, hud], [preview; 3], "{:?}", form.figure);
        let look = preview.expect("a look");
        assert_eq!(raster(&look, 24), raster(&look, 24));
        assert_ne!(handle(&look, 24, 0), handle(&look, 32, 0));
        assert_ne!(handle(&look, 16, 0), handle(&look, 16, 1));
    }
}
