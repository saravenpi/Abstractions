//! What a cell of the pack shows on the pack screen besides its picture: what is left in its slot
//! while the pointer holds part of it, and the words of its tooltip under the pointer. The chest
//! screen names its slots in the same words.

use super::bench::Held;
use super::drag::Spot;
use crate::craft::build::Place;
use crate::craft::pack::{Pack, SlotEntry, called};
use crate::ui::units::mass;

/// Returns what slot `at` of `pack` shows while the pointer holds `held`: what is left once the
/// held count is taken out, and nothing when all of it is held.
pub fn left(pack: &Pack, at: usize, held: Option<Held>) -> Option<SlotEntry> {
    let entry = pack.grid.get(at).copied().flatten()?;
    let here = held.filter(|held| held.from == Spot::Pack(at));
    let taken = here.map_or(0, |held| held.count);
    entry.part(entry.units().saturating_sub(taken))
}

/// Returns `words` with its first letter in capitals.
pub(super) fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// Returns the words of the tooltip of `entry` used at `place`: its name with a capital, then one
/// short detail.
pub fn tip(pack: &Pack, entry: &SlotEntry, place: &Place) -> String {
    capital(&words(pack, entry, place))
}

/// Returns the name of `entry` used at `place` and one short detail, as the names are written.
fn words(pack: &Pack, entry: &SlotEntry, place: &Place) -> String {
    let percent = |share: f32| (share * 100.0).round() as u32;
    match *entry {
        SlotEntry::Tool(id) => pack.item(id).map_or_else(String::new, |item| {
            let left = percent(1.0 - item.worn(place).0);
            format!("{}, {left}% left", item.name())
        }),
        SlotEntry::Gun(id) => pack.gun(id).map_or_else(String::new, |gun| {
            let most = gun.kind.stats().capacity;
            format!("{}, {}/{most} rounds", gun.name(), gun.loaded)
        }),
        SlotEntry::Armor(id) => pack.armor(id).map_or_else(String::new, |armor| {
            format!("{}, {}% defense", armor.name(), percent(armor.defense()))
        }),
        SlotEntry::Stack { stuff, count, .. } => {
            let kg = f64::from(f32::from(count) * stuff.unit_mass());
            format!("{} x{count}, {}", called(&stuff), mass(kg))
        }
    }
}
