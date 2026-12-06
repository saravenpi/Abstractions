//! Tests of the spread of body shapes over the big game of many planets: no one silhouette makes up
//! most of the animals a player sees, long necks are rare, and torsos come in many outlines.
//!
//! Before, every skeletal torso was a ball, six of the eight skeletal archetypes raised a neck at
//! least half as long as the torso, a browsing grazer always grew the titan's neck, and a slime, a
//! jelly or a crystal too heavy for its plan was rebuilt as skeletal archetype 0 or 1, the two
//! long-necked quadrupeds. Read off the code, about a third of the big walkers had a neck of three
//! quarters of their torso or more, and every one had a ball for a torso.

use std::collections::BTreeMap;

use crate::life::body::{Body, Locomotion, Part, PartKind, ShapeKind};
use crate::life::web::tests::lives;
use crate::life::{Guild, Rung, Species};

/// Least mass in kilograms of big game: the animals a player sees and tells apart from afar.
const BIG: f32 = 20.0;

/// Neck length over torso length from which a neck reads as long.
const LONG_NECK: f32 = 0.75;

/// Hip height over torso length under which a body reads as low.
const LOW: f32 = 0.5;

/// Hip height over torso length from which a body stands tall. A trunk carries its shoulders and its
/// hips at least 0.9 hip heights apart, on sockets 0.76 of its length apart, so no four-legged trunk
/// is shorter than 1.18 hip heights: the tallest stand at 0.84 of their length.
const TALL: f32 = 0.8;

/// Torso width over torso length from which a body reads as heavy.
const WIDE: f32 = 0.58;

/// Torso length over torso height from which a round torso reads as a barrel.
const BARREL: f32 = 2.6;

/// The silhouette of a walker, as a player reads it from afar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Look {
    /// A neck as long as most of the torso: the giraffe the owner saw everywhere.
    LongNeck,
    /// Two legs.
    Biped,
    /// Six legs or more.
    Many,
    /// A shell over the back.
    Shelled,
    /// A boxy, humped or wide torso.
    Heavy,
    /// Hips low under a long body.
    Low,
    /// Hips high over a short body.
    Tall,
    /// None of these.
    Plain,
}

/// The outline of a torso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Outline {
    /// A ball.
    Round,
    /// A long low ball.
    Barrel,
    /// A box.
    Box,
    /// A ball with narrowing hips.
    Teardrop,
    /// A ball with a hump.
    Humped,
    /// A shell over the back.
    Shelled,
    /// A chain of segments.
    Chain,
}

/// Returns the length of the torso of `body` along its axis, and the length of its neck.
fn lengths(body: &Body) -> (f32, f32) {
    let torso = &body.parts[0];
    let long = if torso.shape.hangs() {
        torso.size.y
    } else {
        torso.size.z
    };
    let neck = body.neck.as_ref().map_or(0.0, |c| c.lengths.iter().sum());
    (long.max(1e-4), neck)
}

/// Returns whether a part grows from the torso of `body` as `kind` and `shape`.
fn grows(body: &Body, kind: PartKind, shape: ShapeKind) -> bool {
    let on = |p: &&Part| p.parent == Some(0);
    body.parts
        .iter()
        .filter(on)
        .any(|p| p.kind == kind && p.shape == shape)
}

/// Returns the silhouette of the walking `body`.
pub(super) fn look(body: &Body) -> Look {
    let (long, neck) = lengths(body);
    let torso = &body.parts[0];
    let heavy = torso.shape == ShapeKind::Block
        || grows(body, PartKind::Torso, ShapeKind::Ball)
        || torso.size.x >= WIDE * long;
    match body.legs.len() {
        2 => Look::Biped,
        n if n >= 6 => Look::Many,
        _ if neck >= LONG_NECK * long => Look::LongNeck,
        _ if grows(body, PartKind::Plate, ShapeKind::Ball) => Look::Shelled,
        _ if heavy => Look::Heavy,
        _ if body.height < LOW * long => Look::Low,
        _ if body.height >= TALL * long => Look::Tall,
        _ => Look::Plain,
    }
}

/// Returns the outline of the torso of `body`.
pub(super) fn outline(body: &Body) -> Outline {
    let torso = &body.parts[0];
    match torso.shape {
        _ if grows(body, PartKind::Plate, ShapeKind::Ball) => Outline::Shelled,
        ShapeKind::Taper => Outline::Chain,
        ShapeKind::Block => Outline::Box,
        _ if grows(body, PartKind::Pelvis, ShapeKind::Taper) => Outline::Teardrop,
        _ if grows(body, PartKind::Torso, ShapeKind::Ball) => Outline::Humped,
        _ if torso.size.z >= BARREL * torso.size.y => Outline::Barrel,
        _ => Outline::Round,
    }
}

/// Returns the share of each key among `keys`.
fn shares<K: Ord>(keys: impl Iterator<Item = K>) -> BTreeMap<K, f32> {
    let mut counts = BTreeMap::new();
    let mut total = 0.0;
    for key in keys {
        *counts.entry(key).or_insert(0.0) += 1.0;
        total += 1.0;
    }
    counts.values_mut().for_each(|c| *c /= f32::max(total, 1.0));
    counts
}

/// Returns the walkers of at least [`BIG`] kilograms on the worlds of skeletal and old life of the
/// first 300 systems around home.
fn big_game() -> Vec<Species> {
    let lush = lives(300)
        .into_iter()
        .filter(|(_, _, life)| life.rung >= Rung::Skeletal);
    let walks = |s: &Species| {
        s.role.guild != Guild::Producer
            && s.body.locomotion == Locomotion::Walk
            && s.history.mass >= BIG
    };
    lush.flat_map(|(_, _, life)| life.species.into_iter().filter(walks))
        .collect()
}

/// Prints the shares of silhouettes, outlines, leg counts, plans and stances of `game`, and returns
/// the shares of its silhouettes and of its outlines.
fn printed(game: &[Species]) -> (BTreeMap<Look, f32>, BTreeMap<Outline, f32>) {
    let looks = shares(game.iter().map(|s| look(&s.body)));
    let outlines = shares(game.iter().map(|s| outline(&s.body)));
    let legs = shares(game.iter().map(|s| s.body.legs.len()));
    let plans = shares(game.iter().map(|s| format!("{:?}", s.plan)));
    let hips = |s: &Species| (4.0 * s.body.height / lengths(&s.body).0) as u32;
    let stance = shares(game.iter().map(hips));
    println!(
        "{} big walkers\nlooks {looks:?}\noutlines {outlines:?}",
        game.len()
    );
    println!("legs {legs:?}\nplans {plans:?}\nhip over torso in quarters {stance:?}");
    (looks, outlines)
}

/// Big game comes in many shapes: no silhouette makes up more than a third of it, long necks a
/// fifth at most, a plain ball torso half at most, and every other silhouette and outline shows up.
#[test]
fn big_game_comes_in_many_shapes() {
    let game = big_game();
    assert!(game.len() >= 60, "only {} big walkers", game.len());
    let (looks, outlines) = printed(&game);
    let share = |look: Look| looks.get(&look).copied().unwrap_or(0.0);
    let most = looks.values().copied().fold(0.0, f32::max);
    assert!(
        most <= 0.34,
        "one silhouette is {most} of the big game: {looks:?}"
    );
    assert!(share(Look::LongNeck) <= 0.2, "long necks: {looks:?}");
    let seen = [
        Look::Biped,
        Look::Many,
        Look::Shelled,
        Look::Heavy,
        Look::Low,
        Look::Tall,
    ];
    assert!(seen.iter().all(|&l| share(l) >= 0.02), "{looks:?}");
    let drawn = |o: Outline| outlines.get(&o).copied().unwrap_or(0.0);
    assert!(drawn(Outline::Round) <= 0.5, "round torsos: {outlines:?}");
    let kinds = [
        Outline::Barrel,
        Outline::Box,
        Outline::Teardrop,
        Outline::Humped,
        Outline::Shelled,
    ];
    assert!(kinds.iter().all(|&o| drawn(o) >= 0.01), "{outlines:?}");
}
