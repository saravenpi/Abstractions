//! Tests of the near skins: every part of every body gets a whole, smooth skin within its budget, a
//! horn ends where its plain spike ends, the same species gives the same skin, and eyes look forward
//! on a hunter and to the side on a grazer.

use bevy::math::Vec3;

use super::{PLANET, every, kind, world};
use crate::life::body::fine::{Cover, cover, skin, wear};
use crate::life::body::{Body, Part, PartKind, ShapeKind, build};
use crate::life::{
    Guild, Habitat, Pattern, Plan, Reaction, Role, Species, SpeciesId, Tissue, TissueKind,
    Tolerance,
};

/// Most triangles in the near skin of one part, with the shells of its fur.
const PART_BUDGET: usize = 4_000;

/// Most triangles in the near skins of one body, with the shells of its fur.
const BODY_BUDGET: usize = 45_000;

/// One body in this many is skinned whole, to keep the test short.
const EVERY: u16 = 16;

/// Returns a tissue of `kind` with `pattern`.
fn tissue(kind: TissueKind, pattern: Pattern) -> Tissue {
    Tissue {
        kind,
        hardness: 2.0,
        toughness: 0.5,
        density: 1100.0,
        elasticity: 0.4,
        heat: 330.0,
        conductivity: 0.2,
        reaction: Reaction::Inert,
        colour: [0.6, 0.4, 0.2],
        pattern,
        gloss: 0.1,
        translucency: 0.0,
        glow: 0.0,
    }
}

/// Returns a species number `index` with `body` and `role`, of hide, bone and gland, so every part has
/// its tissue, in a mild country.
pub fn species(body: &Body, role: &Role, index: u16) -> Species {
    Species {
        id: SpeciesId { planet: 7, index },
        name: String::new(),
        epithet: String::new(),
        plan: Plan::Skeletal,
        archetype: 0,
        role: *role,
        tolerance: Tolerance {
            cold: 275.0,
            heat: 310.0,
            dry: 0.3,
            wet: 0.8,
        },
        history: kind(role.guild, role.habitat, 80.0).1,
        tissues: vec![
            tissue(TissueKind::Hide, Pattern::Stripes),
            tissue(TissueKind::Bone, Pattern::Plain),
            tissue(TissueKind::Gland, Pattern::Plain),
        ],
        signature: TissueKind::Hide,
        glow: None,
        body: body.clone(),
        prey: Vec::new(),
        boss: false,
        cave: false,
    }
}

/// Returns a quadruped that eats as `guild`.
pub fn quadruped(guild: Guild) -> Species {
    let (role, history) = kind(guild, Habitat::Ground, 80.0);
    let body = build(
        (PLANET, 11),
        (Plan::Skeletal, 0),
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    );
    species(&body, &role, 3)
}

#[test]
fn every_part_gets_a_whole_skin_within_its_budget() {
    let mut index = 0;
    every(|body, form, role| {
        index += 1;
        if index % EVERY != 0 {
            return;
        }
        let species = species(body, role, index % 97);
        let mut total = 0;
        for part in 0..body.parts.len() {
            let skin = skin(&species, part).expect("every part has a tissue");
            let corners = skin.points.len();
            let lists = [
                skin.normals.len(),
                skin.tangents.len(),
                skin.uvs.len(),
                skin.colours.len(),
            ];
            assert_eq!(lists, [corners; 4], "{form:?} part {part}");
            assert!(skin.corners.iter().all(|c| (*c as usize) < corners));
            let budget = 1..=PART_BUDGET;
            assert!(budget.contains(&skin.triangles()), "{form:?} part {part}");
            let unit = |n: &Vec3| (n.length() - 1.0).abs() < 1e-3;
            assert!(skin.normals.iter().all(unit), "{form:?} part {part}");
            let mut tones = skin.colours.iter().flatten();
            assert!(tones.all(|c| (0.0..=1.0).contains(c)));
            assert!(skin.points.iter().all(|p| p.is_finite()));
            total += skin.triangles();
        }
        assert!(total <= BODY_BUDGET, "{form:?} has {total} triangles");
    });
}

#[test]
fn a_horn_ends_where_its_plain_spike_ends_and_reaches_no_further() {
    let mut horns = 0;
    every(|body, form, role| {
        let species = species(body, role, 5);
        for (index, part) in body.parts.iter().enumerate() {
            if (part.kind, part.shape) != (PartKind::Horn, ShapeKind::Spike) {
                continue;
            }
            horns += 1;
            let skin = skin(&species, index).expect("a horn has a tissue");
            let (long, thick) = (part.size.y, part.size.x.max(part.size.z));
            let tip = Vec3::NEG_Y * long;
            let nearest = skin.points.iter().map(|p| p.distance(tip));
            assert!(
                nearest.fold(f32::MAX, f32::min) < 0.02 * long + 1e-4,
                "{form:?} horn {index} misses the tip of its spike"
            );
            let reach = skin.points.iter().map(|p| p.length());
            assert!(
                reach.fold(0.0, f32::max) <= 1.1 * long + thick,
                "{form:?} horn {index} reaches past its spike"
            );
        }
    });
    assert!(horns > 0, "no body with horns was tested");
}

/// Returns the mean direction of the pupil of the right eye of `species`, in the frame of its head.
fn pupil(species: &Species) -> Vec3 {
    let parts = &species.body.parts;
    let right = |p: &Part| p.kind == PartKind::Eye && p.side == 1;
    let index = parts.iter().position(right).expect("a quadruped has eyes");
    let skin = skin(species, index).expect("an eye is drawn");
    let dark = skin.points.iter().zip(&skin.colours);
    let dark: Vec<Vec3> = dark
        .filter(|(_, c)| c.iter().sum::<f32>() < 0.06)
        .map(|(p, _)| *p)
        .collect();
    assert!(!dark.is_empty(), "the eye has no pupil");
    let mean = dark.iter().sum::<Vec3>() / dark.len() as f32;
    let middle = skin.points.iter().sum::<Vec3>() / skin.points.len() as f32;
    (parts[index].rest * (mean - middle)).normalize()
}

#[test]
fn a_hunter_looks_forward_and_a_grazer_to_the_side() {
    let hunter = quadruped(Guild::Hunter);
    for part in 0..hunter.body.parts.len() {
        assert_eq!(skin(&hunter, part), skin(&hunter, part), "part {part}");
    }
    let hunter = pupil(&hunter);
    let grazer = pupil(&quadruped(Guild::Grazer));
    assert!(hunter.z < -0.6, "a hunter's eye looks {hunter:?}");
    assert!(grazer.x > 0.7, "a grazer's eye looks {grazer:?}");
    assert!(hunter.z < grazer.z);
}

#[test]
fn the_covering_follows_the_tissue_and_the_country() {
    let mut grazer = quadruped(Guild::Grazer);
    let bone = grazer.tissues[1];
    assert_eq!(cover(&grazer, &bone), Cover::Horn);
    grazer.tolerance.cold = 240.0;
    let hide = grazer.tissues[0];
    assert_eq!(cover(&grazer, &hide), Cover::Fur);
    grazer.tolerance.cold = 290.0;
    grazer.history.mass = 4000.0;
    assert_eq!(cover(&grazer, &hide), Cover::Skin);
    grazer.role.habitat = Habitat::Air;
    assert_eq!(cover(&grazer, &hide), Cover::Fur);
    let eye = grazer
        .body
        .parts
        .iter()
        .position(|p| p.kind == PartKind::Eye);
    grazer.tissues.truncate(2);
    assert_eq!(eye.and_then(|i| wear(&grazer, i)), Some(Cover::Eye));
    let drawn = eye.and_then(|i| skin(&grazer, i));
    assert!(
        drawn.is_some(),
        "an eye whose tissue is missing is not drawn"
    );
}
