//! The details of the chosen slot of the chest screen, as the pack screen shows them: the item,
//! where it lies and its facts, then the buttons that send it to the other side and split its
//! stack. With no slot chosen they say how to choose one.

use abstractions_net::chest::PlacedProp;
use bevy::prelude::*;

use super::ui::ChestPress;
use super::ui_keep::Seen;
use super::{ChestCursor, codec};
use crate::craft::pack::{Pack, SlotEntry};
use crate::craft::ui::chest_page::{chosen, inspect_entry, whereabouts};
use crate::ui::{Icon, Skin, empty_state, pointer_button, theme};

/// Returns the item in slot `at` of the open chest `prop` or of `pack`, the pack that holds it and
/// where it lies. An item of the chest is read into `scratch`, as the pack would hold it.
fn item<'a>(
    at: ChestCursor,
    (prop, pack): (Option<&PlacedProp>, &'a Pack),
    scratch: &'a mut Pack,
) -> Option<(&'a Pack, SlotEntry, String)> {
    match at {
        ChestCursor::Chest(idx) => {
            let stored = prop
                .and_then(|p| p.slots.get(idx))
                .and_then(Option::as_ref)?;
            let entry = codec::decode_to_pack(stored, scratch)?;
            Some((&*scratch, entry, "in the chest".to_string()))
        }
        ChestCursor::Pack(idx) => {
            chosen(pack, Some(idx)).map(|(at, entry)| (pack, entry, whereabouts(at)))
        }
    }
}

/// Returns the words of the button that sends the item in slot `at` to the other side.
pub(super) fn across(at: ChestCursor) -> &'static str {
    match at {
        ChestCursor::Chest(_) => "To pack",
        ChestCursor::Pack(_) => "To chest",
    }
}

/// Spawns under `parent` the buttons of the item in slot `at`: Send, and Split for a stack of
/// more than one.
fn deeds(parent: &mut ChildSpawnerCommands, at: ChestCursor, split: bool) {
    let row = Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(theme::S2),
        row_gap: px(theme::S2),
        margin: UiRect::top(px(theme::S2)),
        ..default()
    };
    parent.spawn(row).with_children(|row| {
        row.spawn((
            ChestPress::Send,
            pointer_button(Icon::Send, across(at), Skin::Primary),
        ));
        if split {
            row.spawn((
                ChestPress::Split,
                pointer_button(Icon::Cut, "Split", Skin::Glass),
            ));
        }
    });
}

/// Spawns under `parent` the details of the chosen slot of `seen` and its buttons, or how to
/// choose a slot while none is chosen or the chosen one is empty.
pub(super) fn detail(parent: &mut ChildSpawnerCommands, (prop, pack, place, selected): Seen<'_>) {
    let Some(at) = selected else {
        let why = "Click an item in the chest or the pack to see it here.";
        parent.spawn(empty_state(Icon::Pack, "Nothing chosen", why));
        return;
    };
    let mut scratch = Pack::default();
    let Some((holder, entry, found)) = item(at, (prop, pack), &mut scratch) else {
        let why = "The item left this slot. Click another in the chest or the pack.";
        parent.spawn(empty_state(Icon::Pack, "This slot is empty", why));
        return;
    };
    inspect_entry(parent, holder, entry, (place, &found));
    let split = matches!(entry, SlotEntry::Stack { count, .. } if count > 1);
    deeds(parent, at, split);
}
