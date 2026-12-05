//! Tests of the deeds of the animals: species met count without the plants, each cut counts,
//! a boss counts once, and opening the field guide is read.

use bevy::prelude::*;

use super::fauna::{boss, cuts, guide, met};
use super::rig::{app, level};
use crate::craft::harvest::{Cut, Harvest};
use crate::craft::matter::Grade;
use crate::fauna::BossSlain;
use crate::fauna::guide::Seen;
use crate::journey::deed::Deed;
use crate::life::{self, Guild, Life};
use crate::universe::Universe;

/// Returns the life of the first living home planet with two animal species or more.
fn living() -> Life {
    let home = |seed: u64| {
        let universe = Universe::new(seed);
        let body = universe.home();
        life::of(&universe.planet(body), &universe.system(body.star).star)
    };
    let animals = |life: &Life| {
        let animal = |species: &&life::Species| species.role.guild != Guild::Producer;
        life.species.iter().filter(animal).count()
    };
    let found = (0..64).filter_map(home).find(|life| animals(life) >= 2);
    found.expect("a home planet with animals")
}

/// Returns a cut of the first part of the first species.
fn cut() -> Harvest {
    Harvest(Cut {
        species: 0,
        part: 0,
        kill: Grade::Good,
    })
}

/// Plants seen do not count as animals met; each animal species seen counts once.
#[test]
fn only_animals_count_as_met() {
    let life = living();
    let mut seen = Seen::default();
    for species in &life.species {
        if species.role.guild == Guild::Producer {
            seen.mark(species.id);
        }
    }
    assert_eq!(met(&life, &seen), 0);
    let animal = |species: &&life::Species| species.role.guild != Guild::Producer;
    let animals: Vec<_> = life.species.iter().filter(animal).collect();
    seen.mark(animals[0].id);
    seen.mark(animals[0].id);
    assert_eq!(met(&life, &seen), 1);
    seen.mark(animals[1].id);
    assert_eq!(met(&life, &seen), 2);
}

/// Every cut counts, and a frame without a cut adds nothing.
#[test]
fn each_cut_counts() {
    let mut app = app();
    app.add_message::<Harvest>()
        .add_systems(Update, cuts.run_if(on_message::<Harvest>));
    app.world_mut().write_message(cut());
    app.world_mut().write_message(cut());
    app.update();
    assert_eq!(level(&app, Deed::Cuts), 2);
    app.update();
    app.update();
    app.update();
    assert_eq!(level(&app, Deed::Cuts), 2);
    app.world_mut().write_message(cut());
    app.update();
    assert_eq!(level(&app, Deed::Cuts), 3);
}

/// A boss that dies raises the boss deed to one, however many die.
#[test]
fn a_boss_slain_counts_once() {
    let mut app = app();
    app.add_message::<BossSlain>().add_systems(Update, boss);
    app.update();
    assert_eq!(level(&app, Deed::Boss), 0);
    for _ in 0..2 {
        app.world_mut().write_message(BossSlain {
            species: 0,
            name: "Titan".to_string(),
            planet: 7,
            loot: true,
        });
    }
    app.update();
    assert_eq!(level(&app, Deed::Boss), 1);
}

/// The system that runs when the field guide opens raises its deed.
#[test]
fn opening_the_guide_is_read() {
    let mut app = app();
    app.add_systems(Update, guide);
    app.update();
    assert_eq!(level(&app, Deed::Guide), 1);
}
