//! Tests of the shield heard: it cracks once as its last charge goes, and stays silent while it
//! holds, while it is already empty and when it is taken off.

use super::super::kind::{Kind, Matter};
use super::super::shield::broke;
use crate::condition::Shield;

/// Returns a shield of 100 J of capacity holding `now` joules.
fn shield(now: f32) -> Shield {
    Shield {
        now,
        max: 100.0,
        delay: 0.0,
    }
}

/// The blow that empties the shield sounds a broken guard in the voice of a crystal; a shield
/// that still holds, one already empty and one taken off make no sound.
#[test]
fn a_shield_cracks_as_its_last_charge_goes() {
    let strike = broke(40.0, &shield(0.0)).expect("an emptied shield is heard");
    assert_eq!(
        (strike.kind, strike.matter),
        (Kind::Stagger, Matter::Crystal)
    );
    assert_eq!(broke(40.0, &shield(10.0)), None);
    assert_eq!(broke(0.0, &shield(0.0)), None);
    assert_eq!(broke(40.0, &Shield::default()), None);
}
