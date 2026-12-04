//! Tests of item recipes: their size on the wire and the stats they rebuild.

use abstractions_net::wire::{decode, encode};

use super::rig::earth;
use super::*;
use crate::craft::arms::FORMS;
use crate::craft::matter::Mineral;

/// Every weapon of the catalogue stored as a recipe survives the wire byte for byte in at most 72
/// bytes, and rebuilds the same tool, its stats recomputed from the bytes.
#[test]
fn recipes_round_trip_small() {
    for form in FORMS {
        let (mut recipe, materials) = form.made(Mineral::Flint);
        let made = form.build(Mineral::Flint).expect("the form builds");
        recipe.wear.hit();
        let bytes = encode(&recipe).expect("it encodes");
        let (back, used): (Recipe, usize) =
            decode(&bytes, 1024).expect("it decodes").expect("whole");
        assert_eq!((back.clone(), used), (recipe.clone(), bytes.len()));
        assert!(bytes.len() <= 72, "{} bytes", bytes.len());
        let lookup = |s: &crate::craft::matter::Stuff| {
            let at = recipe.stuff.iter().position(|kept| kept == s)?;
            materials.get(at).copied()
        };
        let rebuilt = back.build(lookup).expect("its stuff is known");
        assert_eq!(rebuilt, made, "{:?}", form.figure);
        assert_eq!(swing(&rebuilt, &earth()), swing(&made, &earth()));
    }
}
