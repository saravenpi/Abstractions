//! Tests of the load row of the pack: it says what the robot carries against its limit, warns
//! near the limit and says "Too heavy" past it. `tests_fit` checks that its longest words fit the
//! bar on top.

use super::load::carried;
use crate::craft::pack::Burden;

/// The words name the load and the limit under the gravity underfoot; the row warns from nine
/// tenths of the limit and says "Too heavy" past it.
#[test]
fn the_load_reads_against_the_limit() {
    let light = carried(&Burden::of(10.0, 9.81));
    assert_eq!(light, ("Carried 10.0 of 25.0 kg".to_string(), false));
    let near = carried(&Burden::of(23.0, 9.81));
    assert_eq!(near, ("Carried 23.0 of 25.0 kg".to_string(), true));
    let over = carried(&Burden::of(26.6, 9.81));
    assert_eq!(over, ("Too heavy: 26.6 of 25.0 kg".to_string(), true));
    let hurt = carried(&Burden::of(20.0, 9.81).strained(0.5));
    assert_eq!(hurt, ("Too heavy: 20.0 of 12.5 kg".to_string(), true));
}

/// The longest words, past the limit on a light world, are the 28 characters the bar keeps room
/// for.
#[test]
fn the_longest_load_is_the_one_the_bar_fits() {
    let (words, _) = carried(&Burden::of(250.0, 1.0));
    assert!(
        words.starts_with("Too heavy: 250.0 of 245.") && words.len() == 28,
        "{words}"
    );
}
