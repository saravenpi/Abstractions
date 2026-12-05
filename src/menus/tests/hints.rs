//! Key hints by the owner's rule of 2026-12-05: a screen shows at most three keys, only for what
//! no click finds. Counted on the settings tabs (not the list of controls, which is where every
//! key is named), the multiplayer list, its form and the gallery.

use bevy::prelude::*;

use super::flow::open;
use super::{activate, app};
use crate::menus::multiplayer::Act;
use crate::menus::options::{SettingsTab, Tab};
use crate::menus::{Menu, Nav};
use crate::settings::{Persistent, Settings};
use crate::ui::{KeyName, KeyWords};

/// Most key hints a screen shows.
const MOST: usize = 3;

/// Returns whether `entity` and every node above it are laid out.
fn drawn(world: &World, entity: Entity) -> bool {
    let mut at = Some(entity);
    while let Some(entity) = at {
        let hidden = world
            .get::<Node>(entity)
            .is_some_and(|node| node.display == Display::None);
        if hidden || world.get::<Visibility>(entity) == Some(&Visibility::Hidden) {
            return false;
        }
        at = world.get::<ChildOf>(entity).map(ChildOf::parent);
    }
    true
}

/// Returns how many drawn rows of keycaps hold at least one key.
fn shown(app: &mut App) -> usize {
    let mut rows = app.world_mut().query_filtered::<Entity, With<KeyWords>>();
    let world = app.world();
    let spelled = |row: &Entity| {
        let kids = world.get::<Children>(*row);
        kids.is_some_and(|kids| kids.iter().any(|kid| world.get::<KeyName>(kid).is_some()))
    };
    rows.iter(world)
        .filter(spelled)
        .filter(|row| drawn(world, *row))
        .count()
}

/// Every settings tab but the list of controls shows no more than three keys.
#[test]
fn settings_tabs_show_few_keys() {
    let mut app = app("hints-settings");
    open(&mut app, Menu::Settings);
    for tab in Tab::ALL.into_iter().filter(|tab| *tab != Tab::Help) {
        app.world_mut().resource_mut::<SettingsTab>().0 = tab;
        app.update();
        app.update();
        let keys = shown(&mut app);
        assert!(keys <= MOST, "{tab:?}: {keys} keys");
    }
}

/// The multiplayer list shows no key, and its form only Tab, which moves between the fields.
#[test]
fn multiplayer_shows_only_the_field_key() {
    let mut app = app("hints-multiplayer");
    app.world_mut()
        .resource_mut::<Persistent<Settings>>()
        .player_name = "Ada".to_string();
    activate(&mut app, Nav::To(Menu::Multiplayer));
    assert_eq!(shown(&mut app), 0, "the list");
    activate(&mut app, Act::Add);
    assert_eq!(shown(&mut app), 1, "the form");
}

/// The gallery shows its one key hint specimen on each of its two panes, and no other key.
#[cfg(feature = "dev")]
#[test]
fn the_gallery_shows_only_its_specimens() {
    let mut app = app("hints-gallery");
    open(&mut app, Menu::Gallery);
    assert_eq!(shown(&mut app), 2);
}
