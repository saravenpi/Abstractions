//! Tests that a tool shows one picture wherever it shows: the look of the preview of its recipe is
//! the look of its row in the list of the pack and of the item the hotbar of the game draws.

use super::catalog_ui::output_preview;
use super::models::ItemPreview;
use super::stock::entries;
use crate::craft::arms::FORMS;
use crate::craft::build::catalog::{Blueprint, BlueprintOutput, catalog};
use crate::craft::build::{Figure, Look};
use crate::craft::matter::Mineral;
use crate::craft::pack::SlotEntry;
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
/// of the tool once made: in its row of the list of the pack and on the item the hotbar of the
/// game draws.
fn places(figure: Figure) -> [Option<Look>; 3] {
    let tool = |preview: Option<ItemPreview>| match preview {
        Some(ItemPreview::Tool(look, _)) => Some(look),
        _ => None,
    };
    let preview = tool(Some(output_preview(recipe(figure), Mineral::Flint)));
    let mut carried = pack();
    let id = armed(&mut carried, figure, Mineral::Flint);
    let at = carried
        .grid
        .iter()
        .position(|e| *e == Some(SlotEntry::Tool(id)));
    let list = entries(&carried, (&earth(), None), (None, ""));
    let row = list.into_iter().find(|entry| Some(entry.at) == at);
    let item = carried.item(id).and_then(|item| item.shape());
    [preview, row.and_then(|row| tool(row.preview)), item]
}

/// Every hand weapon of the catalogue has a recipe, and one look on the preview of that recipe,
/// in its row of the list of the pack and on the hotbar of the game.
#[test]
fn a_tools_icon_is_identical_in_the_three_places() {
    for form in FORMS {
        let [preview, row, hud] = places(form.figure);
        let figure = preview.and_then(|look| look.figure);
        assert_eq!(figure, Some(form.figure));
        assert_eq!([row, hud], [preview; 2], "{:?}", form.figure);
    }
}
