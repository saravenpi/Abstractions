//! Tests of the stamina in the robot condition corner: a rested robot shows nothing, spent
//! stamina shows its meter alone, a winded robot says so, and the corner fades in and out.

use bevy::prelude::*;

use super::fade::{Gate, Quiet};
use super::frame::View;
use super::robot_hud::{Piece, shows, widget};
use crate::condition::{Condition, Part, Shield, Stamina};

/// Rested stamina shows nothing; spent, the corner shows its meter; run out, it says "Winded".
#[test]
fn stamina_shows_only_while_not_full() {
    let whole = View::read(&Condition::default(), Shield::default(), None);
    let rested = whole.with_stamina(&Stamina::default());
    assert!(!rested.shown() && rested.stamina.is_none());
    let mut spent = Stamina::default();
    assert!(spent.spend(40.0));
    let tired = whole.with_stamina(&spent);
    assert!(tired.shown() && tired.stamina.is_some_and(|s| (s - 0.6).abs() < 1e-5));
    assert_eq!(tired.stamina_line(), "");
    assert!(spent.spend(100.0));
    assert_eq!(whole.with_stamina(&spent).stamina_line(), "Winded");
}

/// Spent stamina on a whole body shows the stamina meter alone: no figure, no shield line and no
/// armor line. A hurt part brings the figure back beside it.
#[test]
fn spent_stamina_alone_shows_its_meter_alone() {
    let mut spent = Stamina::default();
    assert!(spent.spend(40.0));
    let tired = View::read(&Condition::default(), Shield::default(), None).with_stamina(&spent);
    assert!(tired.shown() && !tired.hurt());
    assert_eq!(shows(&tired, Piece::StaminaRow), Some(true));
    for piece in [
        Piece::Figure,
        Piece::HealthRow,
        Piece::HealthBar,
        Piece::ShieldRow,
        Piece::Armor,
        Piece::Cost(0),
    ] {
        assert_eq!(shows(&tired, piece), Some(false), "{piece:?}");
    }
    assert_eq!(shows(&tired, Piece::Root), Some(true));
    let rested = View::read(&Condition::default(), Shield::default(), None);
    assert_eq!(
        shows(&rested, Piece::Root),
        None,
        "a quiet corner fades out"
    );
    let mut body = Condition::default();
    body.hurt(Part::Torso, 240.0, true);
    let hurt = View::read(&body, Shield::default(), None).with_stamina(&spent);
    assert_eq!(shows(&hurt, Piece::Figure), Some(true));
}

/// The corner starts quiet under its gate, so it fades in when it has something to say.
#[test]
fn the_corner_fades_through_its_gate() {
    let mut world = World::new();
    world.spawn(widget());
    let mut roots = world.query::<(&Piece, &Quiet, &Gate)>();
    let (piece, quiet, gate) = roots.single(&world).expect("one quiet root");
    assert_eq!(*piece, Piece::Root);
    assert_eq!(*quiet, Quiet(true));
    assert_eq!(gate.alpha, 0.0);
}
