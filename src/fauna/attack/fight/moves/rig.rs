//! Hand-built species for the tests of the moves: a quadruped hunter, a long low slitherer, a
//! six-legged grazer, a flyer, a grazer with a long tail, a horned grazer and a 2 t boss, each a torso
//! with a head, legs by pairs, a tail and horns as asked, of blocks laid along the body frame: +Y up,
//! -Z ahead, the origin on the ground under the root.

use bevy::math::{Quat, Vec3};

use crate::life::body::Locomotion::{Fly, Slither, Walk};
use crate::life::body::{
    Body, Chain, Feature, FeatureKind, Knee, Leg, Locomotion, Part, PartKind, ShapeKind,
};
use crate::life::herd::fixtures::{role, species};
use crate::life::{Activity, Guild, Habitat, Species};

/// What a test body is built from.
#[derive(Debug, Clone, Copy)]
pub struct Build {
    /// How it moves.
    pub locomotion: Locomotion,
    /// Nose to rump in metres.
    pub length: f32,
    /// Hip height in metres.
    pub height: f32,
    /// Pairs of legs.
    pub pairs: u8,
    /// Length of its tail in metres, 0 for none.
    pub tail: f32,
    /// True when it has horns.
    pub horns: bool,
    /// How it eats.
    pub guild: Guild,
    /// Mass in kilograms.
    pub mass: f32,
    /// True for the largest animal of its planet.
    pub boss: bool,
}

/// The test bodies by name: how each moves, its length and hip height, its pairs of legs, its tail
/// and horns, its guild, its mass and whether it is a boss.
type Row = (
    &'static str,
    Locomotion,
    (f32, f32),
    u8,
    (f32, bool),
    (Guild, f32, bool),
);

/// Every test body.
#[rustfmt::skip]
const ZOO: [Row; 7] = [
    ("quadruped", Walk, (2.0, 1.0), 2, (0.4, false), (Guild::Hunter, 150.0, false)),
    ("long low", Slither, (3.0, 0.2), 0, (0.0, false), (Guild::Hunter, 60.0, false)),
    ("six-legged", Walk, (1.5, 0.5), 3, (0.0, false), (Guild::Grazer, 80.0, false)),
    ("flyer", Fly, (1.0, 0.3), 0, (0.0, false), (Guild::Hunter, 5.0, false)),
    ("tailed", Walk, (2.5, 1.0), 2, (1.5, false), (Guild::Grazer, 300.0, false)),
    ("horned", Walk, (2.2, 1.2), 2, (0.3, true), (Guild::Grazer, 600.0, false)),
    ("boss", Walk, (6.0, 2.0), 2, (2.0, false), (Guild::Hunter, 2100.0, true)),
];

/// Adds to `body` a block of `kind` hanging from `parent` at `socket`, `size` big, and returns its
/// index.
fn add(body: &mut Body, kind: PartKind, (parent, socket): (Option<u8>, Vec3), size: Vec3) -> u8 {
    body.parts.push(Part {
        kind,
        parent,
        socket,
        rest: Quat::IDENTITY,
        shape: ShapeKind::Block,
        size,
        taper: 1.0,
        tissue: 0,
        side: 0,
    });
    (body.parts.len() - 1) as u8
}

/// Adds to `body` the leg of `build` of pair `rank` on `side`: a thigh and a shin of half the hip
/// height, the pairs spread along the torso, front first, each foot standing under its hip.
fn leg(body: &mut Body, build: &Build, (rank, side): (u8, i8)) {
    let half = 0.5 * build.height;
    let z = build.length * (f32::from(rank) / f32::from(build.pairs.max(1)) - 0.4);
    let x = 0.15 * f32::from(side);
    let (hip, knee) = (Vec3::new(x, -0.5 * half, z), Vec3::NEG_Y * half);
    let (thick, thin) = (Vec3::new(0.08, half, 0.08), Vec3::new(0.06, half, 0.06));
    let thigh = add(body, PartKind::Thigh, (Some(0), hip), thick);
    let shin = add(body, PartKind::Shin, (Some(thigh), knee), thin);
    body.legs.push(Leg {
        bones: vec![thigh, shin],
        lengths: vec![half; 2],
        rest: Vec3::new(x, 0.0, z),
        knee: Knee::Forward,
        side,
        rank,
    });
}

/// Adds to `body` a tail of four parts `metres` long in all, running back from the rump of a body
/// `length` metres long.
fn tail(body: &mut Body, length: f32, metres: f32) {
    let step = 0.25 * metres;
    let size = Vec3::new(0.1, 0.1, step);
    let mut parts = Vec::new();
    let (mut parent, mut socket) = (0u8, Vec3::Z * 0.5 * length);
    for _ in 0..4 {
        parent = add(body, PartKind::Tail, (Some(parent), socket), size);
        parts.push(parent);
        socket = Vec3::Z * step;
    }
    let lengths = vec![step; 4];
    body.tail = Some(Chain {
        parts,
        lengths,
        limit: 0.6,
    });
    let kind = FeatureKind::Tail;
    body.features.push(Feature {
        kind,
        size: metres,
        tissue: 0,
    });
}

/// Adds horns to the head of `body`.
fn horns(body: &mut Body) {
    add(
        body,
        PartKind::Horn,
        (Some(1), Vec3::new(0.0, 0.1, -0.1)),
        Vec3::splat(0.1),
    );
    let kind = FeatureKind::Horn;
    body.features.push(Feature {
        kind,
        size: 0.3,
        tissue: 0,
    });
}

/// Returns the torso of `build` with its head on it, `length` long and standing `height` high.
fn bare(build: &Build, (length, height): (f32, f32)) -> Body {
    let mut body = Body {
        parts: Vec::new(),
        legs: Vec::new(),
        spine: None,
        neck: None,
        tail: None,
        tentacles: Vec::new(),
        wings: None,
        locomotion: build.locomotion,
        length,
        height,
        features: Vec::new(),
        masses: Vec::new(),
        focal: None,
        trunk: None,
    };
    let torso = Vec3::new(0.3 * length, 0.4 * height, 0.8 * length);
    add(&mut body, PartKind::Torso, (None, Vec3::Y * height), torso);
    let (head, skull) = (
        Vec3::new(0.0, 0.1 * length, -0.45 * length),
        Vec3::splat(0.15 * length),
    );
    add(&mut body, PartKind::Head, (Some(0), head), skull);
    body
}

/// Returns the body of `build`.
pub fn body(build: &Build) -> Body {
    let mut body = bare(build, (build.length, build.height));
    for rank in 0..build.pairs {
        leg(&mut body, build, (rank, -1));
        leg(&mut body, build, (rank, 1));
    }
    if build.tail > 0.0 {
        tail(&mut body, build.length, build.tail);
    }
    if build.horns {
        horns(&mut body);
    }
    body
}

/// Returns a species of `build`.
pub fn beast(build: Build) -> Species {
    let kind = role(build.guild, Habitat::Ground, Activity::Day, 2.0);
    let mut grown = species(1, kind, build.mass);
    grown.body = body(&build);
    grown.history.mass = build.mass;
    grown.boss = build.boss;
    grown
}

/// Returns every test body by name.
pub fn zoo() -> Vec<(&'static str, Build)> {
    let made =
        |&(name, locomotion, (length, height), pairs, (tail, horns), (guild, mass, boss)): &Row| {
            let build = Build {
                locomotion,
                length,
                height,
                pairs,
                tail,
                horns,
                guild,
                mass,
                boss,
            };
            (name, build)
        };
    ZOO.iter().map(made).collect()
}
