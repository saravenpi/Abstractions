//! The baseline rule, held on every screen the menu tests can open: the words of one line
//! stand on one baseline. Every node of the world is walked, so the title screen behind a
//! menu, the HUD and the board computer are held too. The rule itself is `ui::off_baseline`.

use bevy::prelude::*;

use super::computer::seated;
use super::fit_screens::SCREENS;
use super::flow::open;
use super::{app, tap};
use crate::menus::Menu;
use crate::menus::options::{SettingsTab, Tab};
use crate::ui::off_baseline;

/// Returns one line for each row of the world whose words do not stand on one baseline.
fn apart(app: &mut App) -> Vec<String> {
    let mut nodes = app.world_mut().query_filtered::<Entity, With<Node>>();
    let found: Vec<Entity> = nodes.iter(app.world()).collect();
    off_baseline(app.world(), &found)
}

/// No row of any menu, of any tab of the settings or of the title screen behind them centres
/// texts of different sizes: they stand on one baseline, as a `ui::words` row puts them.
#[test]
fn every_menu_keeps_its_words_on_one_baseline() {
    let mut app = app("lines");
    for menu in SCREENS {
        open(&mut app, menu);
        let said = apart(&mut app);
        assert!(said.is_empty(), "{menu:?}: {said:#?}");
    }
    open(&mut app, Menu::Settings);
    for tab in Tab::ALL {
        app.world_mut().resource_mut::<SettingsTab>().0 = tab;
        app.update();
        let said = apart(&mut app);
        assert!(said.is_empty(), "{tab:?}: {said:#?}");
    }
}

/// The HUD of a player seated in the ship and the board computer open over it keep the words
/// of each line on one baseline.
#[test]
fn the_hud_and_the_computer_keep_their_words_on_one_baseline() {
    let mut app = seated("lines-seated");
    let said = apart(&mut app);
    assert!(said.is_empty(), "the HUD: {said:#?}");
    tap(&mut app, KeyCode::Tab);
    for _ in 0..40 {
        app.update();
    }
    let said = apart(&mut app);
    assert!(said.is_empty(), "the computer: {said:#?}");
}
