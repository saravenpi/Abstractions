//! Tests of the outline a guild gives a body: of one build and one mass, a hunter carries its head
//! lower against its trunk on a shorter neck than a grazer, and its waist is shallower and narrower
//! against its chest.

use super::{PLANET, kind, world};
use crate::life::body::{Body, PartKind, Station, build, frames};
use crate::life::{Guild, Habitat, Plan};

/// Seeds the outlines are averaged over.
const SEEDS: u64 = 16;

/// Returns the plain quadruped, skeletal archetype 0, of `guild` at 80 kg on a home-like world,
/// built from `seed`.
fn grown(guild: Guild, seed: u64) -> Body {
    let (role, history) = kind(guild, Habitat::Ground, 80.0);
    build(
        (PLANET, seed),
        (Plan::Skeletal, 0),
        &role,
        &history,
        &world(1.0, 1.0, 288.0),
    )
}

/// Returns how high the head of `body` sits over the middle of its torso, over the torso height.
fn carried(body: &Body) -> f32 {
    let at = frames(&body.parts);
    let head = body.parts.iter().position(|p| p.kind == PartKind::Head);
    let head = head.expect("a quadruped has a head");
    (at[head].0.y - at[0].0.y) / body.parts[0].size.y
}

/// Returns the length of the neck of `body` over the length of its torso.
fn neck(body: &Body) -> f32 {
    let chain = body.neck.as_ref().expect("a quadruped has a neck");
    chain.lengths.iter().sum::<f32>() / body.parts[0].size.z
}

/// Returns the depth and the half width of the waist of the lofted trunk of `body`, its stations
/// between the middle and the hips, over those of its chest, the stations ahead of the middle.
fn waist(body: &Body) -> (f32, f32) {
    let loft = body.trunk.as_ref().expect("a quadruped has a lofted trunk");
    let (chest, flank): (Vec<&Station>, Vec<&Station>) =
        loft.stations.iter().partition(|s| s.along < 0.0);
    let flank = flank.into_iter().filter(|s| s.along < 0.6);
    let most = |f: fn(&&Station) -> f32| chest.iter().map(f).fold(0.0, f32::max);
    let (deep, wide) = flank.fold((f32::MAX, f32::MAX), |(d, w), s| {
        (d.min(s.top - s.bottom), w.min(s.wide))
    });
    (deep / most(|s| s.top - s.bottom), wide / most(|s| s.wide))
}

/// Returns the mean over [`SEEDS`] seeds of `read` on the quadruped of `guild`.
fn mean(guild: Guild, read: impl Fn(&Body) -> f32) -> f32 {
    (0..SEEDS)
        .map(|seed| read(&grown(guild, seed)))
        .sum::<f32>()
        / SEEDS as f32
}

/// A hunter reads as a predator from its outline: of the same build and mass as a grazer, its head is
/// carried lower against its trunk on a shorter neck, and its waist is tucked shallower and narrower
/// against its chest.
#[test]
fn a_hunter_carries_its_head_low_on_a_short_neck_over_a_lean_waist() {
    let (hunter, grazer) = (Guild::Hunter, Guild::Grazer);
    let (low, high) = (mean(hunter, carried), mean(grazer, carried));
    assert!(
        low < high - 0.1,
        "head at {low} on a hunter, {high} on a grazer"
    );
    let (short, long) = (mean(hunter, neck), mean(grazer, neck));
    assert!(
        short < 0.85 * long,
        "neck {short} on a hunter, {long} on a grazer"
    );
    let (lean, full) = (mean(hunter, |b| waist(b).0), mean(grazer, |b| waist(b).0));
    assert!(
        lean < 0.9 * full,
        "waist {lean} deep on a hunter, {full} on a grazer"
    );
    let (lean, full) = (mean(hunter, |b| waist(b).1), mean(grazer, |b| waist(b).1));
    assert!(
        lean < 0.95 * full,
        "waist {lean} wide on a hunter, {full} on a grazer"
    );
}
