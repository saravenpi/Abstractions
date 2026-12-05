//! Tests of the coverings of a body: fur grows its shells within budget, scales lie in rows and bare
//! skin folds, no covering is one flat colour, the near and the far look agree in colour, and the same
//! species gets the same look twice.

use super::census::census;
use super::fine::quadruped;
use crate::life::body::fine::{Cover, PLAIN, bare, far, layer, skin, wear};
use crate::life::body::{PartKind, ShapeKind};
use crate::life::{Guild, Species};

/// Triangles one more ring adds to the skin of a limb, which has 14 corners around.
const RING: usize = 28;

/// Least spread of the brightness of a covering, as a share of its mean, for it not to be flat.
const FLOOR: f32 = 0.05;

/// Most the mean brightness of the far look may differ from that of the near one, as a share of it.
const AGREE: f32 = 0.2;

/// Returns a grazing quadruped whose hide grows `cover`: fur in the cold, bare skin on a giant, scales
/// in dry country.
fn dressed(cover: Cover) -> Species {
    let mut species = quadruped(Guild::Grazer);
    match cover {
        Cover::Fur => species.tolerance.cold = 240.0,
        Cover::Skin => species.history.mass = 4000.0,
        _ => species.tolerance.dry = 0.1,
    }
    species
}

/// Returns the number of the first part of `species` of `kind`.
fn part(species: &Species, kind: PartKind) -> usize {
    let found = species.body.parts.iter().position(|p| p.kind == kind);
    found.expect("a quadruped has the part")
}

/// Returns the mean brightness of `colours` and the spread of their brightness as a share of it.
fn spread(colours: &[[f32; 3]]) -> (f32, f32) {
    let light: Vec<f32> = colours
        .iter()
        .map(|c| c.iter().sum::<f32>() / 3.0)
        .collect();
    let mean = light.iter().sum::<f32>() / light.len().max(1) as f32;
    let square = |l: &f32| (l - mean) * (l - mean);
    let variance = light.iter().map(square).sum::<f32>() / light.len().max(1) as f32;
    (mean, variance.sqrt() / mean.max(1e-6))
}

/// Returns the colours of the faces of the far look of part `index` of `species`.
fn afar(species: &Species, index: usize) -> Vec<[f32; 3]> {
    let soup = far(species, index).expect("the part has a tissue");
    soup.faces.iter().map(|f| f.colour).collect()
}

#[test]
fn fur_grows_its_shells_on_the_trunk_and_spares_the_face() {
    let species = dressed(Cover::Fur);
    let torso = part(&species, PartKind::Torso);
    assert_eq!(wear(&species, torso), Some(Cover::Fur));
    let (full, plain) = (
        skin(&species, torso).unwrap(),
        bare(&species, torso).unwrap(),
    );
    assert_eq!(full.points.len(), 4 * plain.points.len(), "three shells");
    assert_eq!(full.triangles(), 4 * plain.triangles());
    assert_eq!(full.furred, full.points.len());
    assert_eq!(plain.furred, 0);
    let top = layer(1.0);
    assert!(full.uvs.iter().all(|uv| (0.0..=top).contains(&uv[1])));
    let reach = 0.3 * species.body.length;
    let base = plain.points.len();
    for (corner, p) in full.points.iter().enumerate() {
        let off = p.distance(full.points[corner % base]);
        assert!(off <= reach, "a strand {off} m long");
        assert!(corner < base || off > 0.0, "a shell on the skin");
    }
    let head = skin(&species, part(&species, PartKind::Head)).unwrap();
    assert!(head.furred > 0 && head.furred < head.points.len());
    assert!(head.uvs[head.furred..].iter().all(|uv| uv[1] == PLAIN));
}

#[test]
fn scales_lie_in_rows_and_bare_skin_folds_at_the_joints() {
    let (furred, scaled, skinned) = (
        dressed(Cover::Fur),
        dressed(Cover::Scales),
        dressed(Cover::Skin),
    );
    let torso = part(&furred, PartKind::Torso);
    assert_eq!(wear(&scaled, torso), Some(Cover::Scales));
    assert_eq!(wear(&skinned, torso), Some(Cover::Skin));
    let smooth = bare(&furred, torso).unwrap().triangles();
    let rows = skin(&scaled, torso).unwrap().triangles();
    assert!(
        2 * rows >= 3 * smooth,
        "{rows} triangles for {smooth} smooth"
    );
    assert!(rows <= 2 * smooth);
    let thigh = part(&furred, PartKind::Thigh);
    assert_eq!(furred.body.parts[thigh].shape, ShapeKind::Taper);
    let smooth = bare(&furred, thigh).unwrap().triangles();
    let folded = skin(&skinned, thigh).unwrap().triangles();
    assert_eq!(folded, smooth + 4 * RING, "two folds of two more rings");
}

#[test]
fn no_covering_is_one_flat_colour() {
    for cover in [Cover::Fur, Cover::Scales, Cover::Skin] {
        let species = dressed(cover);
        let torso = part(&species, PartKind::Torso);
        let near = skin(&species, torso).unwrap();
        let (_, near) = spread(&near.colours);
        let (_, far) = spread(&afar(&species, torso));
        assert!(near > FLOOR, "{cover:?} is flat near: {near}");
        assert!(far > FLOOR, "{cover:?} is flat from afar: {far}");
    }
}

#[test]
fn the_near_and_the_far_look_agree_in_colour_and_come_out_the_same_twice() {
    for cover in [Cover::Fur, Cover::Scales, Cover::Skin] {
        let species = dressed(cover);
        for index in 0..species.body.parts.len() {
            assert_eq!(skin(&species, index), skin(&species, index));
            assert_eq!(afar(&species, index), afar(&species, index));
            let kind = species.body.parts[index].kind;
            if !matches!(kind, PartKind::Torso | PartKind::Thigh | PartKind::Neck) {
                continue;
            }
            let (near, _) = spread(&bare(&species, index).unwrap().colours);
            let (far, _) = spread(&afar(&species, index));
            let off = (near - far).abs() / near;
            let made = census(&species, index);
            assert!(
                off < AGREE,
                "{cover:?} {kind:?}: {near} near, {far} afar\n{made}"
            );
        }
    }
}
