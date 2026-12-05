//! Tests of the recipes of special rounds: one for every round a gun fires, from things the world
//! gives, a craft that turns a gland and powder into poison bullets, and one that tips piercing
//! bullets with bone.

use super::catalog::{BlueprintOutput, IngredientNeed, catalog};
use super::catalog_ammo::ROUNDS;
use super::catalog_craft::craft_blueprint;
use crate::craft::gun::{KINDS, LOADS, Load, fits};
use crate::craft::matter::{ChargeKind, Class, Grade, Mineral, Stuff, Treatments, WoodKind};
use crate::craft::pack::Pack;
use crate::life::TissueKind;
use crate::life::body::PartKind;

/// Every tissue kind.
const TISSUES: [TissueKind; 8] = [
    TissueKind::Bone,
    TissueKind::Hide,
    TissueKind::Shell,
    TissueKind::Gel,
    TissueKind::Crystal,
    TissueKind::Fibre,
    TissueKind::Resin,
    TissueKind::Gland,
];

/// The shapes of part a carcass is cut into that decide a class.
const SHAPES: [PartKind; 4] = [
    PartKind::Torso,
    PartKind::Head,
    PartKind::Horn,
    PartKind::Plate,
];

/// Returns true when the workshop makes `stuff` from some recipe.
fn made(stuff: Stuff) -> bool {
    catalog().iter().any(|b| match b.output {
        BlueprintOutput::Stack { stuff: out, .. } => out == stuff,
        BlueprintOutput::ChosenBullet(_) => matches!(stuff, Stuff::Bullet(_)),
        _ => false,
    })
}

/// Returns true when a carcass gives a part of `class` when it is cut.
fn carved(class: Class) -> bool {
    let given = |kind: TissueKind| {
        SHAPES
            .iter()
            .any(|part| Class::taken(kind, *part) == Some(class))
    };
    TISSUES.into_iter().any(given)
}

/// Returns true when the player can get what `need` asks for: a stone or a log from the world, a
/// part from a carcass, or something the workshop makes.
fn obtainable(need: &IngredientNeed) -> bool {
    match *need {
        IngredientNeed::Exact(Stuff::Mineral(m)) => !m.where_found().is_empty(),
        IngredientNeed::Exact(Stuff::Wood(WoodKind::Log)) => true,
        IngredientNeed::Exact(stuff) => made(stuff),
        IngredientNeed::AnyPart { classes, .. } => classes.iter().all(|c| carved(*c)),
        IngredientNeed::AnyMineral { allowed, .. } => !allowed.is_empty(),
        IngredientNeed::AnyCharge => made(Stuff::Charge(ChargeKind::SparkPowder)),
        IngredientNeed::ChosenMineral | IngredientNeed::AnyHide => true,
    }
}

/// Every special round a gun fires has a recipe, and every recipe makes one of them.
#[test]
fn every_kind_has_a_recipe() {
    for kind in KINDS {
        let ammo = kind.stats().ammo;
        for load in LOADS
            .into_iter()
            .filter(|l| *l != Load::Plain && fits(kind, *l))
        {
            assert!(
                made(Stuff::Round(ammo, load)),
                "no recipe for {load:?} {ammo:?}"
            );
        }
    }
    for blueprint in ROUNDS {
        let BlueprintOutput::Stack {
            stuff: Stuff::Round(ammo, load),
            ..
        } = blueprint.output
        else {
            panic!("{} makes no round", blueprint.id);
        };
        assert!(
            KINDS
                .iter()
                .any(|k| k.stats().ammo == ammo && fits(*k, load)),
            "{}",
            blueprint.id
        );
    }
}

/// Every ingredient of every round can be had: from the ground, a tree, a carcass or the workshop.
#[test]
fn recipes_use_items_that_can_be_obtained() {
    for blueprint in ROUNDS {
        for input in blueprint.inputs {
            assert!(
                obtainable(&input.need),
                "{}: {:?}",
                blueprint.id,
                input.need
            );
        }
    }
    assert!(carved(Class::Gland), "a gland is drawn out of a carcass");
}

/// A gland, a malachite bead and a powder make six poison bullets, which take a slot of their own.
#[test]
fn a_gland_and_powder_make_poison_bullets() {
    let mut pack = Pack::default();
    let gland = Stuff::Tissue {
        planet: 1,
        species: 2,
        tissue: 0,
        class: Class::Gland,
        grade: Grade::Good,
        treated: Treatments::default(),
    };
    pack.add_stack(gland, Class::Gland.anchor(), 1);
    let powder = Stuff::Charge(ChargeKind::SparkPowder);
    pack.add_stack(powder, powder.material(None).expect("powder"), 1);
    let bead = Stuff::Mineral(Mineral::Malachite);
    pack.add_stack(bead, Mineral::Malachite.material(), 1);
    let recipe = ROUNDS
        .iter()
        .find(|b| b.id == "poison_bullets")
        .expect("recipe");
    craft_blueprint(recipe, &mut pack, Mineral::Basalt, 1).expect("crafted");
    let made = Stuff::Round(crate::craft::gun::Ammo::Bullet, Load::Poison);
    assert_eq!(pack.count_of(&made), 6);
    assert_eq!(pack.count_of(&gland), 0);
    assert_eq!(pack.count_of(&bead), 0);
    assert_eq!(Load::Poison.core(), Some(Mineral::Malachite));
}

/// A bone, a flint core and a powder make six piercing bullets: bone tips a round as horn does.
#[test]
fn a_bone_tips_piercing_bullets() {
    let mut pack = Pack::default();
    let bone = Stuff::Tissue {
        planet: 1,
        species: 2,
        tissue: 0,
        class: Class::Bone,
        grade: Grade::Good,
        treated: Treatments::default(),
    };
    pack.add_stack(bone, Class::Bone.anchor(), 1);
    let powder = Stuff::Charge(ChargeKind::SparkPowder);
    pack.add_stack(powder, powder.material(None).expect("powder"), 1);
    let core = Stuff::Mineral(Mineral::Flint);
    pack.add_stack(core, Mineral::Flint.material(), 1);
    let recipe = ROUNDS
        .iter()
        .find(|b| b.id == "piercing_bullets")
        .expect("recipe");
    craft_blueprint(recipe, &mut pack, Mineral::Basalt, 1).expect("crafted");
    let made = Stuff::Round(crate::craft::gun::Ammo::Bullet, Load::Piercing);
    assert_eq!(pack.count_of(&made), 6);
    assert_eq!(pack.count_of(&bone), 0);
}
