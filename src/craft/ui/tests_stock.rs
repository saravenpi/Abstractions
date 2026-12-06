//! Tests of the list of the Pack tab: one row a filled slot, grouped, narrowed by the group tabs
//! and by the search, and a group that hides the chosen row lets go of it.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::super::Workshop;
use super::super::bench::Bench;
use super::super::click::Press;
use super::super::deeds::Deed;
use super::{Group, entries, slots};
use crate::craft::build::Place;
use crate::craft::ground::Shed;
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::{BAR_SLOTS, Pack, SlotEntry};

/// The place of the tests: the gravity and the air of home.
const HOME: Place = Place {
    gravity: 9.81,
    air: 1.225,
};

/// Returns a stack of `count` of `stuff`.
fn stack(stuff: Stuff, count: u16) -> Option<SlotEntry> {
    let material = match stuff {
        Stuff::Wood(wood) => wood.material(),
        _ => Mineral::Basalt.material(),
    };
    Some(SlotEntry::Stack {
        stuff,
        material,
        count,
    })
}

/// A pack with planks in hotbar slot 2, bullets and basalt in the grid, and logs after them.
fn pack() -> Pack {
    let mut pack = Pack::default();
    pack.grid[1] = stack(Stuff::Wood(WoodKind::Plank), 40);
    pack.grid[BAR_SLOTS] = stack(Stuff::Bullet(Mineral::Basalt), 12);
    pack.grid[BAR_SLOTS + 1] = stack(Stuff::Mineral(Mineral::Basalt), 6);
    pack.grid[BAR_SLOTS + 3] = stack(Stuff::Wood(WoodKind::Log), 10);
    pack
}

/// Every filled slot is a row, in the order of the groups and then of the slots, so ammunition
/// comes before materials and the hotbar before the grid within a group.
#[test]
fn every_filled_slot_is_a_row_in_group_order() {
    let rows = entries(&pack(), (&HOME, None), (None, ""));
    let groups: Vec<Group> = rows.iter().map(|row| row.group).collect();
    assert_eq!(
        groups,
        [
            Group::Arms,
            Group::Materials,
            Group::Materials,
            Group::Materials
        ]
    );
    assert_eq!(slots(&rows), [BAR_SLOTS, 1, BAR_SLOTS + 1, BAR_SLOTS + 3]);
    assert_eq!(rows[0].fact, "\u{d7}12");
    assert!(rows.iter().all(|row| row.preview.is_some()));
}

/// A group tab shows that group alone, and a group with nothing in the pack shows no row.
#[test]
fn a_group_tab_narrows_the_list() {
    let arms = entries(&pack(), (&HOME, None), (Some(Group::Arms), ""));
    assert_eq!(slots(&arms), [BAR_SLOTS]);
    let tools = entries(&pack(), (&HOME, None), (Some(Group::Tools), ""));
    assert!(tools.is_empty());
}

/// The search keeps the rows whose name has every word typed, whatever the case, inside the
/// open group.
#[test]
fn the_search_narrows_the_list() {
    let all = entries(&pack(), (&HOME, None), (None, ""));
    let plank = all
        .iter()
        .find(|row| row.at == 1)
        .map(|row| row.name.clone());
    let word = plank.unwrap_or_default().to_uppercase();
    let found = entries(&pack(), (&HOME, None), (None, &word));
    assert_eq!(slots(&found), [1]);
    let none = entries(&pack(), (&HOME, None), (Some(Group::Arms), &word));
    assert!(none.is_empty());
}

/// Returns the chosen slot after choosing `at` and pressing the group tab of `group`.
fn chosen_after(at: usize, group: Group) -> Option<usize> {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .init_state::<Workshop>()
        .insert_resource(pack())
        .init_resource::<Bench>()
        .init_resource::<Shed>()
        .init_resource::<ButtonInput<KeyCode>>();
    let ran = app.world_mut().run_system_once(move |mut deed: Deed| {
        deed.bench.selected_slot = Some(at);
        deed.press(Press::Group(Some(group)));
        deed.bench.selected_slot
    });
    ran.expect("the deed ran")
}

/// A group tab keeps the chosen slot while its row stays in the list, and lets go of it once the
/// group hides the row, so the details never show what the list does not.
#[test]
fn a_group_that_hides_the_choice_lets_go_of_it() {
    let basalt = BAR_SLOTS + 1;
    assert_eq!(chosen_after(basalt, Group::Materials), Some(basalt));
    assert_eq!(chosen_after(basalt, Group::Arms), None);
}
