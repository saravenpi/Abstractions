//! The commands of a development build, each run on a bare world where its effect can be read:
//! the help, stones, the arsenal, the starter tools, a full repair, sample toasts, the gallery,
//! the way home without a base, and the debug overlay.

use bevy::prelude::*;

use super::super::commands::{ALL, run};
use crate::condition::{Condition, Part};
use crate::craft::Pack;
use crate::craft::matter::{Mineral, Stuff};
use crate::debug::{Overlay, ToggleOverlay};
use crate::menus::{Menu, Trail};
use crate::ui::Toast;

/// /help lists every command, says what one does, and an unknown command points to it.
#[test]
fn help_lists_and_explains() {
    let mut world = World::new();
    let list = run(&mut world, "help").unwrap();
    for command in &ALL {
        assert!(
            list.contains(&format!("/{} ", command.name))
                || list.contains(&format!("/{}.", command.name))
        );
    }
    assert!(
        run(&mut world, "help give")
            .unwrap()
            .starts_with("/give <mineral> <units>")
    );
    assert!(run(&mut world, "nothing").unwrap_err().contains("/help"));
}

/// /give puts the stones named in the pack, ten by default, and refuses a stone that does not
/// exist or a count that is not a number.
#[test]
fn give_fills_the_pack() {
    let mut world = World::new();
    world.init_resource::<Pack>();
    assert!(run(&mut world, "give Copper 5").is_ok());
    assert!(run(&mut world, "give basalt").is_ok());
    let pack = world.resource::<Pack>();
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Copper)), 5);
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Basalt)), 10);
    assert!(run(&mut world, "give gold").is_err());
    assert!(run(&mut world, "give copper lots").is_err());
}

/// /arsenal fills an empty pack, and /tools holds a javelin, a club, then empty hands.
#[test]
fn arsenal_and_tools_fill_the_hands() {
    let mut world = World::new();
    world.init_resource::<Pack>();
    run(&mut world, "arsenal").unwrap();
    assert!(!world.resource::<Pack>().bare());
    *world.resource_mut::<Pack>() = Pack::default();
    assert!(run(&mut world, "tools").unwrap().contains("javelin"));
    assert!(run(&mut world, "tools").unwrap().contains("club"));
    assert_eq!(world.resource::<Pack>().items.len(), 2);
    assert_eq!(run(&mut world, "tools").unwrap(), "Empty hands.");
}

/// /heal makes a hurt robot whole.
#[test]
fn heal_makes_the_robot_whole() {
    let mut world = World::new();
    world.init_resource::<Condition>();
    world
        .resource_mut::<Condition>()
        .hurt(Part::ALL[0], 500.0, true);
    assert_ne!(*world.resource::<Condition>(), Condition::default());
    run(&mut world, "heal").unwrap();
    assert_eq!(*world.resource::<Condition>(), Condition::default());
}

/// /toast writes one sample toast of each weight, or the one named.
#[test]
fn toast_writes_samples() {
    let mut world = World::new();
    world.init_resource::<Messages<Toast>>();
    run(&mut world, "toast").unwrap();
    assert_eq!(world.resource::<Messages<Toast>>().len(), 4);
    run(&mut world, "toast warn").unwrap();
    assert_eq!(world.resource::<Messages<Toast>>().len(), 5);
    assert!(run(&mut world, "toast loud").is_err());
}

/// /gallery opens the gallery one level under the pause menu.
#[test]
fn gallery_opens_under_the_pause_menu() {
    let mut world = World::new();
    world.init_resource::<Trail>();
    world.init_resource::<NextState<Menu>>();
    run(&mut world, "gallery").unwrap();
    assert_eq!(world.resource::<Trail>().0, [Menu::Pause]);
    assert!(matches!(
        *world.resource::<NextState<Menu>>(),
        NextState::Pending(Menu::Gallery)
    ));
}

/// /home says why without a base.
#[test]
fn home_says_why_not() {
    let mut world = World::new();
    assert!(
        run(&mut world, "home")
            .unwrap_err()
            .contains("no home base")
    );
}

/// /debug asks the overlay to flip and says which way it goes; without the overlay it says so.
#[test]
fn debug_toggles_the_overlay() {
    let mut world = World::new();
    assert!(run(&mut world, "debug").is_err());
    world.init_resource::<Messages<ToggleOverlay>>();
    world.init_resource::<Overlay>();
    assert_eq!(run(&mut world, "debug").unwrap(), "Debug overlay on.");
    assert_eq!(world.resource::<Messages<ToggleOverlay>>().len(), 1);
    world.resource_mut::<Overlay>().shown = true;
    assert_eq!(run(&mut world, "debug").unwrap(), "Debug overlay off.");
}
