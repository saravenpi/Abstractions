//! Tests of the largest animal of a planet, which has no title beyond its kind, cave-adapted
//! species, oriented spine and under-belly collision, how the largest animal fights once wounded,
//! and closest-part melee hit selection.

use bevy::camera::primitives::Aabb;
use bevy::ecs::system::SystemState;
use bevy::math::{DVec3, Vec2, Vec3};
use bevy::prelude::*;

use super::attack::{BossMind, BossSpecial};
use super::bulk::capsule;
use super::collide::math::push_from_robot;
use super::place::Spot;
use super::react::Temper;
use super::rig::planet;
use super::senses::Health;
use super::senses::stance::{Foe, Me, Stance, choose};
use super::senses::tune::ROBOT_KG;
use super::{Creature, Live, Part};
use crate::avatar::strike::sense::{Parts, first};
use crate::life::{Activity, Guild, Rung, SpeciesId};
use crate::player::BODY_RADIUS;
use crate::universe::Universe;

/// Living skeletal worlds have a largest animal that lives alone, with the health of a giant, under
/// what its mass gives any other animal, and a 120 s grudge, plus compact subterranean cave species.
#[test]
fn boss_and_cave_species_emerge_with_expected_traits() {
    let (_, _, life) = planet(true);
    let life = life.expect("living planet");
    assert!(life.rung >= Rung::Shelled);
    let boss = life.species.iter().find(|s| s.boss).expect("boss species");
    assert_eq!((boss.history.group_min, boss.history.group_max), (1, 1));
    assert!(boss.history.mass >= 7_000.0 && boss.body.length >= 8.0);
    assert!(boss.glow.is_some());
    assert!((Temper::of(boss).grudge - 120.0).abs() < 1e-4);
    let giant = Health::giant(boss.history.mass).max;
    assert!((Health::of_species(boss).max - giant).abs() < 1e-3);
    assert!(giant < Health::of(boss.history.mass).max);
    let cave = life.species.iter().find(|s| s.cave).expect("cave species");
    assert!(cave.body.height <= 3.2 && cave.role.activity == Activity::Night);
    assert!(cave.glow.is_some());
}

/// The largest animal carries no title beyond its kind: on the home planets of 40 universes its name
/// is one the naming of species gave it, its epithet is the plain one of any species of its looks and
/// its guild, and neither holds a word of legend.
#[test]
fn the_largest_animal_carries_no_title_beyond_its_kind() {
    let epic = "titan colossus dread juggernaut stalker apex devourer lord king ancient";
    let mut met = 0;
    let lives = (0..40).filter_map(|seed| {
        let universe = Universe::new(seed);
        let body = universe.home();
        crate::life::of(&universe.planet(body), &universe.system(body.star).star)
    });
    for life in lives {
        for boss in life.species.iter().filter(|s| s.boss) {
            met += 1;
            assert_eq!(boss.epithet, crate::life::names::epithet(boss));
            assert!(!boss.name.contains(' '), "{} is one word", boss.name);
            let words = format!("{} {}", boss.name, boss.epithet).to_lowercase();
            let said = |word: &&str| words.split(' ').any(|w| w == *word);
            let titled = epic.split(' ').find(said);
            assert!(titled.is_none(), "{words} holds {titled:?}");
        }
    }
    assert!(met > 0, "no home planet has a largest animal");
}

/// Boss stances never flee even at low health, and boss predators actively hunt robots.
#[test]
fn boss_stance_never_flees_and_hunts_players() {
    let robot = Foe {
        mass: ROBOT_KG,
        robot: true,
    };
    let hurt_grazer_boss = Me {
        mass: 20_000.0,
        health: 0.1,
        guild: Guild::Grazer,
        hungry: false,
        cornered: false,
        guarding: false,
        grace: false,
        provoked: false,
        boss: true,
    };
    assert_eq!(choose(1.0, &hurt_grazer_boss, &robot), Stance::Threaten);
    let predator_boss = Me {
        guild: Guild::Hunter,
        ..hurt_grazer_boss
    };
    assert_eq!(choose(0.4, &predator_boss, &robot), Stance::Attack);
}

/// The capsule a robot is pushed off runs from the drawn rump to the drawn nose: the robot is held off
/// the nose by the two radii, and is left alone a little behind the rump and beside the flank.
#[test]
fn oriented_spine_holds_a_robot_off_the_drawn_nose_only() {
    let (_, globe, life) = planet(true);
    let life = life.expect("living planet");
    let spot = Spot::at(DVec3::Y, globe.radius());
    let mut body = life.species.iter().find(|s| s.boss).unwrap().body.clone();
    (body.length, body.height) = (12.0, 1.8);
    let (radius, _) = capsule(body.length, body.height);
    let (front, back, clear) = (7.0, 3.0, radius + BODY_RADIUS);
    let shape = (&body, (front, back, radius));
    let robot = spot.planet(Vec3::new(0.0, 0.8, 0.0));
    let nose_at = Vec3::new(front + 0.5, 0.0, 0.0);
    let nose_push =
        push_from_robot(&spot, (nose_at, Vec2::NEG_X), shape, robot).expect("nose overlaps robot");
    assert!((nose_at.x + nose_push.x - (front + clear)).abs() < 1e-3);
    let rump_at = Vec3::new(-(back + clear + 0.2), 0.0, 0.0);
    assert!(
        push_from_robot(&spot, (rump_at, Vec2::NEG_X), shape, robot).is_none(),
        "a robot behind the drawn rump must not be pushed"
    );
    let flank_robot = spot.planet(Vec3::new(0.0, 0.8, clear + 0.4));
    assert!(
        push_from_robot(&spot, (Vec3::ZERO, Vec2::X), shape, flank_robot).is_none(),
        "flank outside torso radius must not push"
    );
}

/// A robot standing on the ground under the belly of a tall giant is not pushed out from under it.
#[test]
fn a_robot_passes_under_the_belly_of_a_tall_giant() {
    let (_, globe, life) = planet(true);
    let life = life.expect("living planet");
    let spot = Spot::at(DVec3::Y, globe.radius());
    let mut body = life.species.iter().find(|s| s.boss).unwrap().body.clone();
    (body.length, body.height) = (12.0, 6.0);
    let shape = (&body, (7.0, 3.0, capsule(12.0, 1.8).0));
    let robot = spot.planet(Vec3::Y * 0.9);
    assert!(
        push_from_robot(&spot, (Vec3::ZERO, Vec2::X), shape, robot).is_none(),
        "robot under tall torso underside must pass freely"
    );
}

/// An animal wounded below half its health waits less between its combos and spits 5 globs instead
/// of 3, and its attacks have plain names of what the body does, shown only while it winds up.
#[test]
fn boss_mind_phase_two_enrage_and_specials() {
    let mut mind = BossMind::new();
    assert_eq!(mind.phase, 1);
    assert_eq!(mind.globs(), 3);
    let base_cd = mind.cooldown();
    assert!(!mind.check_enrage(0.6));
    assert!(mind.check_enrage(0.49));
    assert_eq!(mind.phase, 2);
    assert_eq!(mind.globs(), 5);
    assert!(mind.cooldown() < base_cd && mind.special_cd <= mind.cooldown());
    let beat = mind.beat;
    mind.begin(BossSpecial::Stomp, Vec3::NEG_Z, beat);
    mind.beat.wind = 1.15;
    mind.timer = 0.5;
    assert_eq!(mind.winding().map(|s| s.label()), Some("Stomp"));
    mind.timer = 1.2;
    assert!(mind.winding().is_none());
    let labels = BossSpecial::ORDER.map(|s| s.label());
    assert_eq!(
        labels,
        [
            "Stomp", "Charge", "Spit", "Roar", "Quake", "Pounce", "Crush", "Kick", "Rift"
        ]
    );
}

/// Melee `sense::first` selects the closest part contact along the swing segment, not whichever
/// entity happened to iterate first.
#[test]
fn strike_sense_first_picks_closest_part() {
    let mut world = World::new();
    let root = world
        .spawn(Creature {
            species: SpeciesId {
                planet: 1,
                index: 0,
            },
            herd: 1,
            slot: 0,
        })
        .id();
    let far = world
        .spawn((
            Part,
            ChildOf(root),
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, -3.0)),
            Aabb::from_min_max(Vec3::splat(-0.4), Vec3::splat(0.4)),
        ))
        .id();
    let near = world
        .spawn((
            Part,
            ChildOf(root),
            GlobalTransform::from_translation(Vec3::new(0.0, 0.0, -1.2)),
            Aabb::from_min_max(Vec3::splat(-0.4), Vec3::splat(0.4)),
        ))
        .id();
    let mut state: SystemState<(Parts, Query<(), Live>)> = SystemState::new(&mut world);
    let (parts_q, live_q) = state.get(&world).expect("query state");
    let was = [Vec3::ZERO, Vec3::new(0.0, 0.0, -0.5)];
    let now = [Vec3::new(0.0, 0.0, -4.0), Vec3::new(0.0, 0.0, -4.5)];
    let (hit_part, hit_root, _) = first(&parts_q, &live_q, (was, now), 0.1).expect("hit part");
    assert_eq!(hit_root, root);
    assert_eq!(hit_part, near);
    assert_ne!(hit_part, far);
}
