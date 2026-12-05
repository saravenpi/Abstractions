//! Tests of necks and the masses of heads: the neck meets the head behind and below its middle, as
//! the atlas meets the occipital condyles, a neck is broad at the chest, waisted and flared again at
//! the head, and the skull of a hunter has a brow ridge, cheekbones wider than its muzzle, a jaw
//! with a sharp angle and a squarer muzzle than its cranium.

use super::{PLANET, kind, world};
use crate::life::body::head::Face;
use crate::life::body::{Body, PartKind, build, frames};
use crate::life::{Guild, Habitat, Plan};

/// Last skeletal archetype with a vertebrate build: the deer. Every one has a neck.
const VERTEBRATES: u8 = 12;

/// Guilds the necks are checked on.
const GUILDS: [Guild; 4] = [
    Guild::Grazer,
    Guild::Browser,
    Guild::Hunter,
    Guild::Frugivore,
];

/// Returns skeletal archetype `archetype` that eats as `guild` and weighs `mass` kilograms, drawn
/// with `seed` on a home-like world.
fn grown(archetype: u8, guild: Guild, mass: f32, seed: u64) -> Body {
    let (role, history) = kind(guild, Habitat::Ground, mass);
    let form = (Plan::Skeletal, archetype);
    build(
        (PLANET, seed),
        form,
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    )
}

/// Calls `check` on every vertebrate archetype of every guild of [`GUILDS`] at a few masses and
/// seeds, with a name for its failures.
fn every(mut check: impl FnMut(&Body, &str)) {
    for archetype in 0..=VERTEBRATES {
        for (guild, mass, seed) in GUILDS
            .into_iter()
            .flat_map(|g| [(g, 8.0, 1), (g, 80.0, 2), (g, 900.0, 3)])
        {
            let body = grown(archetype, guild, mass, seed);
            check(&body, &format!("archetype {archetype} {guild:?} {mass} kg"));
        }
    }
}

/// The neck of every vertebrate reaches its head from behind and below its middle: the head hangs
/// forward of and over the end of the neck, which enters it through the back and the underside of
/// the skull, never through its middle from straight behind or through its top.
#[test]
fn the_neck_meets_the_head_behind_and_below_its_middle() {
    let mut heads = 0;
    every(|body, name| {
        let index = body.parts.iter().position(|p| p.kind == PartKind::Head);
        let index = index.expect("a vertebrate has a head");
        let parent = body.parts[index].parent.map(usize::from);
        let link = parent.expect("a head hangs on a part");
        assert_eq!(body.parts[link].kind, PartKind::Neck, "{name}: no neck");
        let at = frames(&body.parts);
        let (centre, turn) = at[index];
        let from = turn.inverse() * (at[link].0 - centre);
        assert!(from.z > 0.0, "{name}: the neck comes from in front, {from}");
        assert!(
            from.y < -0.15 * from.length(),
            "{name}: the neck comes from level or above, {from}"
        );
        heads += 1;
    });
    assert!(heads > 100, "only {heads} heads");
}

/// A neck of two links or more is broad where it leaves the chest, narrower at its waist and
/// flared again where it meets the head; the plain quadruped has room for a waisted neck.
#[test]
fn a_neck_is_broad_at_both_ends_and_waisted() {
    let mut necks = 0;
    every(|body, name| {
        let chain = body.neck.as_ref().expect("a vertebrate has a neck");
        let links: Vec<_> = chain
            .parts
            .iter()
            .map(|&i| body.parts[usize::from(i)])
            .collect();
        if links.len() < 2 {
            return;
        }
        let waist = links[1..].iter().map(|l| l.size.x).fold(f32::MAX, f32::min);
        let last = links[links.len() - 1];
        let (root, tip) = (links[0].size.x, last.size.x * last.taper);
        assert!(root > 1.05 * waist, "{name}: chest {root}, waist {waist}");
        assert!(tip > 1.02 * waist, "{name}: head end {tip}, waist {waist}");
        necks += 1;
    });
    assert!(necks > 100, "only {necks} waisted necks");
    for guild in GUILDS {
        let body = grown(0, guild, 80.0, 4);
        let links = body.neck.as_ref().map_or(0, |c| c.parts.len());
        assert!(links >= 2, "{guild:?} quadruped: a neck of {links} links");
    }
}

/// The skull of a hunter has its masses: a brow ridge over the line of its forehead, cheekbones
/// wider than its muzzle, a lower jaw that rises sharply behind its angle, and a muzzle squarer in
/// section than its cranium.
#[test]
fn a_hunter_skull_has_brow_cheekbones_jaw_angle_and_a_square_muzzle() {
    for (archetype, seed) in (0..=VERTEBRATES).flat_map(|a| (0..4).map(move |s| (a, s))) {
        let body = grown(archetype, Guild::Hunter, 80.0, seed);
        let head = body.parts.iter().find(|p| p.kind == PartKind::Head);
        let face = Face::read(head.expect("a vertebrate has a head").taper, Guild::Hunter);
        let name = format!("archetype {archetype} seed {seed}");
        let brow = face.muzzle + 0.05;
        let mut plain = face;
        plain.relief.brow = 0.0;
        assert!(
            face.crown(brow) > plain.crown(brow),
            "{name}: no brow ridge"
        );
        let cheek = face.muzzle + 0.6 * (face.hinge() - face.muzzle);
        let (broad, snout) = (face.wide(cheek), face.wide(0.05));
        assert!(
            broad > 1.05 * snout,
            "{name}: cheekbones {broad}, muzzle {snout}"
        );
        let angle = face.hinge();
        let behind = angle + 0.4 * (1.0 - angle);
        assert!(face.chin(angle) < -0.99, "{name}: no jaw angle");
        assert!(face.chin(behind) > -0.51, "{name}: a jaw with no angle");
        assert!(face.power(0.0) > face.power(1.0), "{name}: a round muzzle");
    }
}
