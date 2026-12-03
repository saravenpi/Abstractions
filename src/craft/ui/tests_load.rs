//! Tests of the load row of the pack: it says what the robot carries against its limit, warns
//! near the limit, says "Too heavy" past it, and fits its block at the longest it reads.

use super::blocks::PACK;
use super::load::{LOAD_METER, carried};
use super::tests_fit::wide;
use crate::craft::pack::Burden;
use crate::ui::{Role, theme};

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

/// The longest words, past the limit on a light world, and the meter fit across the pack block.
#[test]
fn the_load_row_fits_its_block() {
    let (words, _) = carried(&Burden::of(250.0, 1.0));
    assert!(
        words.starts_with("Too heavy: 250.0 of 245.") && words.len() == 28,
        "{words}"
    );
    let row = 2.0 * theme::INSET + wide(words.len(), Role::Small.size()) + LOAD_METER + theme::S2;
    assert!(row <= PACK, "{row} > {PACK}");
}
