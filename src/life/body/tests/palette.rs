//! Tests of the natural palette: whatever colour its tissue has, a hide is an earth tone inside the
//! natural ranges of saturation and value, a heavy animal is duller than a light one, the lower legs
//! and the head are the colour of the body, horn and plates are keratin, and a species shows strong
//! colour in one accent at most.

use bevy::math::Vec3;

use super::fine::quadruped;
use super::rig::{bone, spot, value};
use crate::life::body::PartKind;
use crate::life::body::fine::zone::{Bone, Genes, MEAN_AGE, Spot, colour, hsv, natural, shown};
use crate::life::body::fine::{Cover, Look, tissue, wear};
use crate::life::{Guild, Reaction, Species};

/// Tissue colours a planet may give, linear RGB: candy pink, mint, salmon, baby blue, magenta, teal,
/// cobalt, moss, ochre, crimson, violet, ivory, charcoal and yellow.
const TOYS: [[f32; 3]; 14] = [
    [0.9, 0.45, 0.6],
    [0.5, 0.9, 0.7],
    [0.95, 0.5, 0.4],
    [0.5, 0.7, 0.95],
    [0.8, 0.1, 0.6],
    [0.1, 0.48, 0.48],
    [0.16, 0.24, 0.68],
    [0.24, 0.44, 0.16],
    [0.72, 0.5, 0.16],
    [0.65, 0.11, 0.13],
    [0.46, 0.18, 0.58],
    [0.84, 0.8, 0.68],
    [0.18, 0.18, 0.21],
    [0.95, 0.8, 0.05],
];

/// Least and most display value of a hide, and the most on an animal of 100 kg or more.
const VALUES: (f32, f32, f32) = (0.2, 0.82, 0.72);

/// Display values no hide takes, from and to: those of open ground and grass.
const GROUND: (f32, f32) = (0.43, 0.61);

/// Most display saturation of a pale hide, which is cream, sand or grey and never a naked pink.
const PALE: f32 = 0.18;

/// Most display saturation of the hide of an animal of 100 kg or more.
const DULL: f32 = 0.36;

/// Most display saturation of horn and plates.
const KERATIN: f32 = 0.28;

/// Least share of the value of the flank a lower leg or a face keeps.
const SOCK: f32 = 0.6;

/// Slack of a comparison, for the rounding of a colour turned to hue and back.
const SLACK: f32 = 0.01;

/// Returns a quadruped number `index` of `mass` kilograms whose three tissues take the colours of
/// [`TOYS`] from `pick` on.
pub(super) fn toy(index: u16, mass: f32, pick: usize) -> Species {
    let mut species = quadruped(Guild::Grazer);
    species.id.index = index;
    species.history.mass = mass;
    for (at, tissue) in species.tissues.iter_mut().enumerate() {
        tissue.colour = TOYS[(pick + 5 * at) % TOYS.len()];
    }
    species
}

/// Returns true when a hide of display hue `hue` in degrees and saturation `sat` is an earth tone:
/// rust to olive, a rufous brown, or a grey.
fn earthy(hue: f32, sat: f32) -> bool {
    sat < 0.03 || hue <= 121.0 || hue >= 349.0
}

/// Returns the colour of a species of `genes` on the side of `bone`, `along` it, where no scar
/// lies, on an animal too young for scars, when the tissue there is `wears`: its colour and its
/// covering.
fn side(genes: &Genes, bone: &Bone, along: f32, wears: ([f32; 3], Cover)) -> [f32; 3] {
    let spot = Spot {
        at: Vec3::new(0.3, 9.0, 9.0),
        normal: Vec3::X,
        part: 0,
        along,
    };
    colour(genes, bone, &spot, wears, 0.0)
}

#[test]
fn a_hide_is_an_earth_tone_in_the_natural_ranges_and_duller_when_heavy() {
    for (pick, raw) in TOYS.into_iter().enumerate() {
        for index in 0..12 {
            for mass in [0.2, 5.0, 80.0, 150.0, 3000.0] {
                let species = toy(index, mass, pick);
                let ground = Genes::of(&Look::of(&species)).ground;
                let [hue, sat, val] = hsv(shown(ground));
                let name = format!("{raw:?} at {mass} kg gives {ground:?}");
                assert!(sat <= hsv(shown(raw))[1] + SLACK, "{name}: more colour");
                assert!(val >= VALUES.0 - SLACK && val <= VALUES.1 + SLACK, "{name}");
                assert!(earthy(hue, sat), "{name}: hue {hue} at {sat}");
                let calm = val <= VALUES.2 + SLACK && sat <= DULL + SLACK;
                assert!(mass < 100.0 || calm, "{name}: value {val}, {sat}");
                assert!(!(GROUND.0..=GROUND.1).contains(&val), "{name}: the ground");
                assert!(
                    val < GROUND.1 || sat <= PALE + SLACK,
                    "{name}: a pale {sat}"
                );
            }
        }
        let [bold, dull] =
            [1.0, 0.0].map(|vivid| hsv(shown(natural(raw, vivid, Some((20.0, 0.5)))))[1]);
        assert!(dull <= bold + SLACK, "{raw:?} is bolder when heavy");
    }
}

#[test]
fn the_lower_legs_and_the_head_are_the_colour_of_the_body() {
    for (index, cold) in [(1, 210.0), (2, 250.0), (3, 275.0), (4, 300.0), (5, 210.0)] {
        let mut species = toy(index, 80.0, usize::from(index));
        species.tolerance.cold = cold;
        let mut genes = Genes::of(&Look::of(&species));
        genes.mark = genes.ground;
        let fur = (genes.ground, Cover::Fur);
        let flank = side(&genes, &bone(PartKind::Torso, None), 0.5, fur);
        let parts = [
            (PartKind::Foot, 0.5),
            (PartKind::Shin, 0.9),
            (PartKind::Head, 0.5),
        ];
        for (kind, along) in parts {
            let point = side(&genes, &bone(kind, None), along, fur);
            let shares = [0, 1, 2].map(|c| point[c] / flank[c].max(1e-4));
            let spread =
                shares[0].max(shares[1]).max(shares[2]) - shares[0].min(shares[1]).min(shares[2]);
            assert!(spread < SLACK, "{kind:?} has another hue: {shares:?}");
            let share = value(point) / value(flank);
            assert!(
                (SOCK..=1.0 + 1e-4).contains(&share),
                "{kind:?} has {share} of the value of the flank at {cold} K"
            );
        }
    }
}

#[test]
fn horns_and_plates_are_keratin_whatever_their_tissue() {
    let (horn, plate) = (bone(PartKind::Horn, None), bone(PartKind::Plate, None));
    for (pick, own) in TOYS.into_iter().enumerate() {
        let mut species = toy(pick as u16, 80.0, pick + 3);
        let calm = Genes::of(&Look::of(&species));
        species.tissues[2].reaction = Reaction::Venom;
        let armed = Genes::of(&Look::of(&species));
        let places = [(&horn, 0.0), (&horn, 1.0), (&plate, 0.5)];
        for (genes, (bone, along)) in [&calm, &armed]
            .into_iter()
            .flat_map(|g| places.map(|p| (g, p)))
        {
            let tone = side(genes, bone, along, (own, Cover::Horn));
            let (kind, sat) = (bone.kind, hsv(shown(tone))[1]);
            assert!(sat <= KERATIN + SLACK, "{kind:?} of {own:?}: {tone:?}");
        }
    }
}

/// Checks that no part of `species` but an eye or wet tissue shows more colour than its hide, its
/// tissues as earth tones or keratin, once its one accent is taken away.
fn plain_without_its_accent(species: &Species) {
    let look = Look::of(species);
    let mut genes = Genes::of(&look);
    genes.accent = genes.ground;
    let earths = species.tissues.iter();
    let band = Some(genes.family);
    let earths = earths.map(|t| hsv(shown(natural(t.colour, genes.vivid, band)))[1]);
    let most = earths.fold(KERATIN, f32::max);
    let normals = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z];
    for (index, part) in species.body.parts.iter().enumerate() {
        let cover = wear(species, index).expect("every part has a tissue");
        if matches!(cover, Cover::Eye | Cover::Slick) {
            continue;
        }
        let own = tissue(species, part)
            .expect("every part has a tissue")
            .colour;
        let bone = Bone::of(&species.body, index);
        for (normal, along) in normals.into_iter().flat_map(|n| [(n, 0.1), (n, 0.9)]) {
            let at = spot(species, index, (Vec3::ZERO, normal), along);
            let tone = colour(&genes, &bone, &at, (own, cover), MEAN_AGE);
            let (kind, sat) = (part.kind, hsv(shown(tone))[1]);
            assert!(sat <= most + SLACK, "{kind:?} {cover:?}: {tone:?}");
        }
    }
}

#[test]
fn a_species_keeps_at_most_one_accent() {
    for pick in 0..TOYS.len() {
        for (index, mass) in [(1, 0.3), (2, 8.0), (3, 80.0), (4, 900.0)] {
            let mut species = toy(index + pick as u16, mass, pick);
            plain_without_its_accent(&species);
            species.tissues[2].reaction = Reaction::Venom;
            let genes = Genes::of(&Look::of(&species));
            assert_eq!(genes.accent, species.tissues[2].colour, "venom warns");
            plain_without_its_accent(&species);
        }
    }
}
