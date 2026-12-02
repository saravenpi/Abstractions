//! Tests of the largest animals of assembled lives: they never come to a carcass as visitors, so
//! one of them is drawn once, in its own herd.

use bevy::math::DVec3;

use super::tests::lives;
use crate::life::{Guild, hunt};

/// On many worlds the largest animal is a scavenger or a rotter, yet no carcass ever counts its
/// species among its visitors. Before, a scavenging boss came to every carcass up to three times,
/// one more every 25 seconds, each a copy of the one boss of the planet standing at the same spot.
#[test]
fn bosses_never_visit_carcasses() {
    let (mut worlds, mut scavenging) = (0usize, 0usize);
    for (_, _, life) in lives(300) {
        let bosses: Vec<u16> = life
            .species
            .iter()
            .filter(|s| s.boss)
            .map(|s| s.id.index)
            .collect();
        if bosses.is_empty() {
            continue;
        }
        worlds += 1;
        scavenging += life
            .species
            .iter()
            .filter(|s| s.boss && matches!(s.role.guild, Guild::Scavenger | Guild::Decomposer))
            .count();
        let carcass = hunt::slain(&life, (1, 0, bosses[0]), DVec3::X, 0.0);
        let visiting: Vec<_> = bosses
            .iter()
            .filter(|b| carcass.visitors.contains(b))
            .collect();
        assert!(visiting.is_empty(), "bosses {visiting:?} visit carcasses");
    }
    println!("{scavenging} scavenging bosses on {worlds} worlds with bosses");
    assert!(worlds > 20, "only {worlds} worlds with bosses");
    assert!(
        scavenging > 0,
        "no scavenging boss: the check proves nothing"
    );
}
