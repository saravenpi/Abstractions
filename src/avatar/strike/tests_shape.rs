//! Shape tests of the drawn tools: each figure a build reads as, where its head lies about the
//! shaft, and the tool spawned in the world.

use bevy::prelude::*;

use super::drawn::{figure, model};
use super::show::{kit, tool};
use crate::craft::build::{Build, Figure, Form, Hands, Head, Shaft, Weight};
use crate::craft::matter::{Class, Material};
use crate::craft::model::bounds;

/// Returns a synthetic tool build configured for testing a specific figure.
fn make_build(form: Form, shaft_len: f32, head_mass: f32, weight_mass: Option<f32>) -> Build {
    let wood = Class::Wood.anchor();
    let stone = Material {
        density: 2600.0,
        ..wood
    };
    Build {
        grip: 0.12,
        shaft: Shaft {
            length: shaft_len,
            diameter: 0.032,
            material: wood,
        },
        head: Head {
            form,
            mass: head_mass,
            material: stone,
        },
        counterweight: weight_mass.map(|mass| Weight {
            mass,
            material: stone,
        }),
        binding: Some(Class::Hide.anchor()),
        hands: Hands::One,
    }
}

/// The bit of an axe reaches out to its edge side; the head of a hammer lies across the shaft, on
/// both sides of it.
#[test]
fn axe_and_hammer_extend_across_shaft() {
    let axe = make_build(Form::Edge, 0.55, 1.4, None);
    assert_eq!(figure(&axe), Figure::Axe);
    let (lo, hi) = bounds(&model(&axe, 0.0));
    assert!(hi.x > axe.shaft.diameter * 3.0 && hi.x > -lo.x);

    let hammer = make_build(Form::Mass, 0.50, 1.6, None);
    assert_eq!(figure(&hammer), Figure::Hammer);
    let (lo, hi) = bounds(&model(&hammer, 0.0));
    assert!(hi.x > 0.05 && lo.x < -0.05);
}

/// A sword and a knife end at their reach, and are thin across their flat.
#[test]
fn blade_and_knife_end_at_their_reach() {
    let sword = make_build(Form::Edge, 0.65, 0.45, Some(0.15));
    let knife = make_build(Form::Edge, 0.25, 0.18, None);
    for (build, expected) in [(sword, Figure::Blade), (knife, Figure::Knife)] {
        assert_eq!(figure(&build), expected);
        let (lo, hi) = bounds(&model(&build, 0.0));
        assert!((hi.y - build.reach()).abs() < 1e-3, "{expected:?}");
        assert!(hi.z - lo.z < hi.x - lo.x, "{expected:?}");
    }
}

/// Spears, javelins and clubs end at their reach, and the spawned tool is a real entity. A model
/// moved along its shaft ends that much farther.
#[test]
fn spear_javelin_club_and_spawner_match_reach() {
    let builds = [
        (make_build(Form::Point, 1.1, 0.25, None), Figure::Spear),
        (
            make_build(Form::Point, 1.0, 0.22, Some(0.15)),
            Figure::Javelin,
        ),
        (make_build(Form::Mass, 0.70, 0.40, None), Figure::Club),
    ];
    let mut app = App::new();
    let built_kit = kit(&mut Assets::<StandardMaterial>::default());
    for (build, expected) in builds {
        assert_eq!(figure(&build), expected);
        let top = bounds(&model(&build, 0.0)).1.y;
        assert!((top - build.reach()).abs() < 1e-3, "{expected:?}");
        assert!((bounds(&model(&build, 0.25)).1.y - top - 0.25).abs() < 1e-4);
        let commands = &mut app.world_mut().commands();
        assert!(tool(commands, &built_kit, &build, None, 0.0) != Entity::PLACEHOLDER);
    }
}

/// A heavy point reads as a pickaxe: its head reaches out across the shaft, as far on each side.
#[test]
fn a_heavy_point_is_a_pickaxe_across_the_shaft() {
    let build = make_build(Form::Point, 0.6, 1.2, None);
    assert_eq!(figure(&build), Figure::Pickaxe);
    let (lo, hi) = bounds(&model(&build, 0.0));
    assert!(hi.x - lo.x > build.shaft.diameter * 6.0);
    assert!((hi.x + lo.x).abs() < 0.01);
}
