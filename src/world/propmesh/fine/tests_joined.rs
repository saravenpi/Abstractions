//! Checks that every part of every near look holds on: each bough, branch, twig, cap, leaf card, petal,
//! flower heart and fruit touches or sinks into another part, and the whole plant reaches the ground, even
//! a sloped one. It uses the parts, the gap and the ground of the check of the far looks.

use bevy::prelude::*;

use super::home::of_home;
use super::recipe::{Recipe, of_look};
use super::rig::tree;
use super::sheet::Sheet;
use super::tests::{HOMES, recipes};
use super::{Fine, grow};
use crate::universe::hash::Rng;
use crate::world::propmesh::VARIANTS;
use crate::world::propmesh::grown::tests::looks;
use crate::world::propmesh::grown::tests_joined::{drawn, floating, parts};
use crate::world::propmesh::grown::{AGES, Look};

/// Architectures that have a near look: trees, rosettes and stalks.
const NEAR: [u8; 3] = [0, 1, 5];

/// Species drawn per architecture and age. A near look has ten times the triangles of a far one, so this
/// draws a tenth of the species the check of the far looks does.
const DRAWN: usize = 20;

/// Returns the triangles of `sheet`.
fn triangles(sheet: &Sheet) -> Vec<[Vec3; 3]> {
    let corner = |i: u32| Vec3::from(sheet.points[i as usize]);
    let all = sheet.corners.as_chunks::<3>().0.iter();
    all.map(|c| [corner(c[0]), corner(c[1]), corner(c[2])])
        .collect()
}

/// Returns the bounds of every part of the near look of `recipe` that floats. Its wood comes first and is
/// solid, so a part may sit inside it. Its leaf cards are thin sheets with no inside, so a part holds on to
/// one only by touching it.
fn loose(recipe: Recipe) -> Vec<(Vec3, Vec3)> {
    let Fine { wood, leaf } = grow(recipe);
    let mut all = parts(&triangles(&wood), true);
    all.extend(parts(&triangles(&leaf), false));
    floating(&all)
}

/// Returns the recipes of the plants of home: every variant of each, each again in flower and in fruit at
/// once, and the dressed bush, rosette and stalk of the other checks.
fn homes() -> Vec<Recipe> {
    let plain = HOMES
        .into_iter()
        .flat_map(|plant| (0..VARIANTS).filter_map(move |v| of_home(plant, v)));
    let dressed = HOMES.into_iter().filter_map(|plant| of_home(plant, 1));
    let dressed = dressed.map(|recipe| Recipe {
        flowers: Some([0.8, 0.1, 0.3]),
        fruit: Some([0.9, 0.4, 0.0]),
        ..recipe
    });
    let others = recipes().into_iter().skip(HOMES.len());
    plain.chain(dressed).chain(others).collect()
}

/// Returns the recipes of the grown looks that have a near look: the looks the far checks sweep, [`DRAWN`]
/// drawn species per architecture and age, and tall trees of dense and open crowns at every age.
fn grown() -> Vec<Recipe> {
    let mut rng = Rng::new(0x0046_494E_4521);
    let species: Vec<Look> = NEAR
        .into_iter()
        .flat_map(|a| (0..AGES as u8).map(move |v| (a, v)))
        .flat_map(|(a, v)| (0..DRAWN).map(move |_| (a, v)))
        .map(|(a, v)| drawn(&mut rng, a, v))
        .collect();
    let tall = [8.0, 16.0, 30.0, 45.0]
        .into_iter()
        .flat_map(|h| [false, true].map(move |dense| (h, dense)))
        .flat_map(|(h, dense)| (0..AGES as u8).map(move |age| tree(h, dense, age)));
    let swept = looks().into_iter().chain(species).chain(tall);
    swept.filter_map(|look| of_look(&look)).collect()
}

/// No part of any near look floats: over the plants of home, the swept looks and 20 drawn species per
/// architecture and age, every part reaches the ground through the parts it touches.
#[test]
fn no_part_floats() {
    let bad: Vec<String> = homes()
        .into_iter()
        .chain(grown())
        .filter_map(|recipe| {
            let loose = loose(recipe);
            (!loose.is_empty()).then(|| format!("{:?}: {loose:?}\n  {recipe:?}", recipe.habit))
        })
        .collect();
    assert!(
        bad.is_empty(),
        "{} near looks float parts:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Every near look has wood, so the near wood mesh of a chunk is never empty: a rosette that stores no water,
/// has no trunk and neither flowers nor fruits used to be straps alone, and a chunk that grew nothing else
/// handed the renderer a mesh with no vertices.
#[test]
fn every_near_look_has_wood() {
    let bare: Vec<Recipe> = homes()
        .into_iter()
        .chain(grown())
        .filter(|recipe| grow(*recipe).wood.tris() == 0)
        .collect();
    assert!(bare.is_empty(), "near looks without wood: {bare:?}");
}
