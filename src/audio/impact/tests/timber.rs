//! Tests of a tree that falls heard: only the blow that fells it sounds, heavier and louder than a
//! chop, and lower for a taller tree.

use bevy::prelude::*;

use super::super::kind::{Kind, Matter};
use super::super::timber::{fall, felling};
use crate::craft::pack::{Foraged, HarvestTarget};
use crate::world::rocks::Plant;
use crate::world::trees::{Felled, Tree, TreeId};

/// Returns a swing that struck an oak 6 m tall with the id 7.
fn swing() -> Foraged {
    let tree = Tree {
        id: TreeId(7),
        plant: Plant::Oak,
        scale: 1.0,
        at: Vec3::ZERO,
        top: Vec3::Y * 6.0,
        mid: Vec3::Y * 3.0,
        radius: 0.3,
        hits: 0,
    };
    Foraged {
        target: HarvestTarget::Tree(tree),
        at: Vec3::X,
    }
}

/// A blow on a standing tree adds nothing; the blow that fells it sounds as a crushing chop in
/// wood at full level, bigger for a taller tree; a blow on the ground never does.
#[test]
fn only_the_blow_that_fells_a_tree_sounds_its_fall() {
    let mut felled = Felled::default();
    assert_eq!(felling(&swing(), &felled), None);
    felled.mark_gone(TreeId(7));
    let strike = felling(&swing(), &felled).expect("a felled tree is heard");
    assert_eq!((strike.kind, strike.matter), (Kind::Chop, Matter::Wood));
    assert_eq!((strike.heft, strike.level), (2, 1.0));
    assert!(strike.size > 1.0 && fall(20.0).size > strike.size);
    let ground = Foraged {
        target: HarvestTarget::Ground,
        ..swing()
    };
    assert_eq!(felling(&ground, &felled), None);
}
