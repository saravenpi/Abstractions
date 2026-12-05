//! Tests of the death sequence: the timeline of the panel and the button, the pace of the world
//! alone and in a session, the words of each cause, and that nothing respawns by itself.

use std::time::Duration;

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use bevy::ui::InteractionDisabled;

use super::cause::Cause;
use super::fallen::Fallen;
use super::panel::{Again, Layer};
use super::tune::SLOW;
use crate::condition::{Condition, Part, Respawn};
use crate::screens::Screen;

/// Returns a fall `since` seconds ago, by an animal, 840 m from the base, with gear.
fn fall(since: f32) -> Fallen {
    let cause = Cause::Animal("Vorrak".to_string());
    Fallen {
        since,
        ..Fallen::new(cause, Some(840.0), true)
    }
}

/// The panel waits 1.5 s and the button 2.5 s; the veil waits half a second, then covers the
/// world by 1.5 s.
#[test]
fn the_panel_and_the_button_wait_their_turn() {
    assert!(!fall(1.4).panel() && fall(1.6).panel());
    assert!(!fall(2.4).ready() && fall(2.6).ready());
    assert_eq!(fall(0.4).veil(), 0.0);
    assert_eq!(fall(1.5).veil(), 1.0);
}

/// Alone the world eases to 30 % of its pace; in a session it never slows.
#[test]
fn the_world_slows_only_alone() {
    assert_eq!(fall(0.0).pace(true), 1.0);
    assert!((fall(1.0).pace(true) - SLOW).abs() < 1e-6);
    for since in [0.0, 0.3, 1.0, 9.0] {
        assert_eq!(fall(since).pace(false), 1.0);
    }
}

/// Each cause says why in words, and the panel says where and what was lost.
#[test]
fn each_cause_says_why() {
    assert_eq!(fall(2.0).cause.words(), "Killed by a Vorrak");
    assert_eq!(Cause::Robot.words(), "Killed by another robot");
    assert_eq!(Cause::Blast.words(), "Caught in a blast");
    assert_eq!(Cause::Crushed.words(), "Crushed");
    assert_eq!(Cause::Unknown.words(), "It took one blow too many");
    assert_eq!(fall(2.0).place_line(), "840 m from the base");
    let near = Fallen::new(Cause::Crushed, Some(9.64), false);
    assert_eq!(near.place_line(), "10 m from the base");
    assert_eq!(fall(2.0).loss_line(), "Your gear waits where it fell");
    assert_eq!(fall(2.0).button_line(), "Respawn at base");
    let away = Fallen::new(Cause::Unknown, None, false);
    assert_eq!(away.place_line(), "Away from the planet of the base");
    assert!(away.loss_line().is_empty());
    assert_eq!(away.button_line(), "Respawn");
}

/// Returns an app in a world with the death sequence, a destroyed robot, and a clock that moves
/// a tenth of a second each frame.
fn struck() -> App {
    let mut app = App::new();
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_millis(100));
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_resource(frame)
        .insert_state(Screen::Gameplay)
        .add_plugins(super::plugin);
    let mut body = Condition::default();
    body.hurt(Part::Torso, 9000.0, true);
    app.insert_resource(body);
    app
}

/// A destroyed robot starts the sequence, alone the world slows, the button comes live after
/// 2.5 s, and a minute later nothing has respawned it: only the button does.
#[test]
fn nothing_respawns_by_itself() {
    let mut app = struck();
    app.update();
    assert!(app.world().contains_resource::<Fallen>());
    (0..5).for_each(|_| app.update());
    let pace = app.world().resource::<Time<Virtual>>().relative_speed();
    assert!(pace < 1.0, "{pace}");
    (0..21).for_each(|_| app.update());
    let world = app.world_mut();
    let mut buttons = world.query_filtered::<Has<InteractionDisabled>, With<Again>>();
    assert_eq!(buttons.iter(world).collect::<Vec<_>>(), [false]);
    (0..600).for_each(|_| app.update());
    let world = app.world_mut();
    assert!(world.resource::<Condition>().ruined());
    assert!(world.contains_resource::<Fallen>());
    assert!(world.resource::<Messages<Respawn>>().is_empty());
    let mut pages = world.query::<&Layer>();
    assert!(pages.iter(world).any(|layer| *layer == Layer::Page));
}
