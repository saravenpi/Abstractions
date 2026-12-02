//! The one selection of the map screen: a place of the list or a pin, never both. Picking a
//! pin lets go of the place and picking a place lets go of the pin, and the details of the
//! side panel show the card of the one that is left.

use bevy::prelude::*;

use super::places::Places;
use super::side::{PinCard, PinTitle};
use crate::computer::{MapView, PlaceCard};

/// Returns what stays selected, a pin and whether a place is, after a change from `before` to
/// `now`: a pin newly selected lets go of the place, and a place newly picked lets go of the pin.
pub fn kept(before: (Option<usize>, bool), now: (Option<usize>, bool)) -> (Option<usize>, bool) {
    let (pin, place) = now;
    if pin.is_some() && pin != before.0 {
        return (pin, false);
    }
    if place && !before.1 {
        return (None, true);
    }
    now
}

/// Keeps one selection: see [`kept`].
pub(super) fn one(
    mut places: ResMut<Places>,
    mut view: ResMut<MapView>,
    mut last: Local<(Option<usize>, bool)>,
) {
    let now = (places.selected, view.picked);
    let wanted = kept(*last, now);
    if wanted.0 != now.0 {
        places.selected = wanted.0;
    }
    if wanted.1 != now.1 {
        (view.picked, view.marked) = (false, false);
    }
    *last = wanted;
}

/// The blocks of the details: the card of a pin and the parts of the card of a place.
type Blocks<'w, 's> =
    Query<'w, 's, (&'static mut Node, Has<PinCard>), Or<(With<PinCard>, With<PlaceCard>)>>;

/// Shows the card of the selected pin with its name, or else the card of the place, when the
/// pins change or the screen was just spawned.
pub(super) fn cards(
    places: Res<Places>,
    fresh: Query<(), Added<PinCard>>,
    mut blocks: Blocks,
    mut titles: Query<&mut Text, With<PinTitle>>,
) {
    if !(places.is_changed() || !fresh.is_empty()) {
        return;
    }
    let pin = places.selected.and_then(|index| places.pins.get(index));
    for (mut node, card) in &mut blocks {
        let display = [Display::None, Display::Flex][usize::from(card == pin.is_some())];
        if node.display != display {
            node.display = display;
        }
    }
    for mut text in &mut titles {
        if let Some(pin) = pin.filter(|pin| text.0 != pin.name) {
            text.0 = pin.name.clone();
        }
    }
}

#[cfg(test)]
#[path = "choice_tests.rs"]
mod tests;
