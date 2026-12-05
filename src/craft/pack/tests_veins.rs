//! Tests of the first veins: a mineral that takes a pickaxe is new once, a stone the hands break
//! never is, the toast names no vein and has a title of one line, and the book keeps what was told in the
//! save.

use super::Pack;
use super::tier::mineral_tier;
use super::veins::{fresh, struck};
use crate::craft::matter::{Mineral, Stuff};
use crate::ui::Weight;

/// Copper in the pack is a first vein until the book notes it; flint, which bare hands break, is
/// never one; the note survives the save of the pack.
#[test]
fn a_gated_mineral_is_a_first_vein_once() {
    assert!(mineral_tier(Mineral::Copper) > 0 && mineral_tier(Mineral::Flint) == 0);
    let mut pack = Pack::default();
    for mineral in [Mineral::Copper, Mineral::Flint] {
        pack.add_stack(Stuff::Mineral(mineral), mineral.material(), 2);
    }
    assert_eq!(fresh(&pack), [Mineral::Copper]);
    pack.book.veins.extend(fresh(&pack));
    assert!(fresh(&pack).is_empty());
    let saved = toml::to_string(&pack).expect("the pack is saved");
    let read: Pack = toml::from_str(&saved).expect("the pack is read");
    assert_eq!(read.book.veins, [Mineral::Copper]);
    assert!(fresh(&read).is_empty());
}

/// The toast of every first find names the mineral and no vein, since a boss leaves such stones
/// too, is good news and not rare, as the achievement of the first ore is, and fits one line.
#[test]
fn the_toast_of_a_first_find_names_no_vein() {
    assert_eq!(struck(Mineral::Copper).title, "First copper");
    for mineral in Mineral::ALL {
        let toast = struck(mineral);
        assert!(!toast.title.contains("vein"), "{}", toast.title);
        assert_eq!(toast.weight, Weight::Good);
        assert!(toast.title.chars().count() <= 28, "{}", toast.title);
    }
}
