//! Tests of the stamina in the robot condition corner: a rested robot shows nothing, spent
//! stamina shows its meter, and a winded robot says so.

use super::frame::View;
use crate::condition::{Condition, Shield, Stamina};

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
