//! Tests of the silhouette of each skeletal archetype, and a survey of the walkers of the home planets
//! of the first universes, to pick the seeds whose zoo shows the range of bodies.

use super::variety::{Look, look, outline};
use super::{PLANET, kind, world};
use crate::life::body::{Locomotion, build};
use crate::life::{self, Guild, Habitat, Plan};
use crate::universe::Universe;

/// Each named skeletal archetype draws the silhouette it is named for, over many seeds of a grazer of
/// 80 kg at home, and the titan browser keeps its long neck.
#[test]
fn each_archetype_draws_its_silhouette() {
    let (role, history) = kind(Guild::Grazer, Habitat::Ground, 80.0);
    let w = world(1.0, 1.0, 288.0);
    let named = [
        (1, Look::LongNeck),
        (2, Look::Biped),
        (3, Look::Biped),
        (5, Look::Biped),
        (6, Look::Many),
        (8, Look::Low),
        (9, Look::Low),
        (10, Look::Heavy),
        (11, Look::Shelled),
        (12, Look::Tall),
        (13, Look::Many),
        (14, Look::Many),
    ];
    for (archetype, want) in named {
        for seed in 0..16 {
            let body = build(
                (PLANET, seed),
                (Plan::Skeletal, archetype),
                &role,
                &history,
                &w,
            );
            assert_eq!(look(&body), want, "archetype {archetype} seed {seed}");
        }
    }
}

/// Prints, for the home planets of universes 0 to 20, the mass, silhouette, outline and leg count of
/// every walking animal: run it ignored and pick a seed for `PROBE_STAGES=zoo`.
#[test]
#[ignore]
fn homes() {
    for seed in 0..21 {
        let universe = Universe::new(seed);
        let home = universe.home();
        let star = universe.system(home.star).star;
        let Some(life) = life::of(&universe.planet(home), &star) else {
            continue;
        };
        let walks = |s: &&life::Species| {
            s.role.guild != Guild::Producer && s.body.locomotion == Locomotion::Walk
        };
        for s in life.species.iter().filter(walks) {
            println!(
                "seed {seed} {} {:.0} kg {:?} {:?} {} legs",
                s.name,
                s.history.mass,
                look(&s.body),
                outline(&s.body),
                s.body.legs.len()
            );
        }
    }
}
