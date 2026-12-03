//! Tests of the shelter of the habitat: no animal starts an attack on a robot inside it, whatever its
//! stance, and one that attacks or stands its ground starts one on a robot outside.

use super::senses::Stance;
use super::shelter::strikes;

/// Every stance an animal takes.
const STANCES: [Stance; 5] = [
    Stance::Calm,
    Stance::Wary,
    Stance::Flee,
    Stance::Threaten,
    Stance::Attack,
];

/// No stance starts an attack on a robot indoors; only attacking and standing its ground start one on a
/// robot outside.
#[test]
fn no_attack_starts_on_a_robot_indoors() {
    for stance in STANCES {
        assert!(!strikes(stance, true), "{stance:?} struck a robot indoors");
        let fights = matches!(stance, Stance::Attack | Stance::Threaten);
        assert_eq!(strikes(stance, false), fights, "{stance:?} outdoors");
    }
}
