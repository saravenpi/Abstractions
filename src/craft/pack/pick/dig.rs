//! Opening the ground: the blow that completes the work of a pit opens it, as a lattice point carved
//! out of the dug ground or, where no region may stand, a crater of the same volume. The gates of the
//! pick, the base and the caves refuse a dig with words.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::limit::{MOUTH_WORDS, kept, refusal, sealed};
use super::mode::{Shaping, thud};
use super::power::{Bit, Drive};
use super::stance::{Stance, gated};
use super::strike::{Struck, host, struck};
use super::tier::{Breaker, mineral_tier};
use super::tune::REACH;
use super::tunnel::open;
use super::{Foraged, HarvestTarget, striker};
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::Place;
use crate::craft::matter::Mineral;
use crate::craft::pack::Notice;
use crate::craft::pack::tune::{NOTICE, PIECE_SPEED};
use crate::craft::wield::Held;
use crate::effects::Fling;
use crate::home::Base;
use crate::space::{Anchor, Location, up};
use crate::universe::PlanetRecord;
use crate::world::Terrain;
use crate::world::digs::{Digs, TerrainDug};
use crate::world::rocks::vein_mineral;
use crate::world::vox::tune::START_DEPTH;
use crate::world::vox::{Lit, Vox, worn_words};

/// Returns how far into the ground a blow of what the robot breaks rock with reads the stone it
/// breaks, in metres: a pickaxe or a hammer furthest, see [`REACH`].
pub fn reach(breaker: Breaker) -> f32 {
    match breaker {
        Breaker::Pick | Breaker::Hammer => REACH.0,
        Breaker::Other => REACH.1,
        Breaker::Hands => REACH.2,
    }
}

/// Samples the underground mineral vein struck at `(pos_m, total_depth)`, falling back to surface rock.
pub fn dug_mineral(record: &PlanetRecord, seed: u64, pos_m: DVec3, total_depth: f32) -> Mineral {
    vein_mineral(record, seed, pos_m, total_depth).unwrap_or_else(|| host(record))
}

/// Returns dirt and mineral flecks flung out of a fresh dig hole.
pub(super) fn dig_clods(mineral: Mineral, at: Vec3, up_dir: Vec3) -> [Fling; 4] {
    let (u, v) = up_dir.any_orthonormal_pair();
    let stone_tone = mineral.linear();
    std::array::from_fn(|k| {
        let a = k as f32 * 1.57 + 0.3;
        let dir = (up_dir * 0.95 + u * a.cos() + v * a.sin()).normalize_or(up_dir);
        Fling {
            at,
            velocity: dir * PIECE_SPEED * (1.0 + 0.2 * k as f32),
            radius: 0.04,
            colour: if k == 0 {
                stone_tone
            } else {
                [0.28, 0.22, 0.16]
            },
            wet: false,
            tag: None,
            ground: None,
        }
    })
}

/// Emits a deflected dig impact and the HUD words `line` that say why the dig failed.
pub(super) fn reject_dig(
    at: Vec3,
    (mineral, line): (Mineral, String),
    (tool, joules): (Body, f32),
    sounds: &mut MessageWriter<Impact>,
    notice: &mut Notice,
) {
    let mat = mineral.material();
    sounds.write(Impact {
        at,
        joules,
        cut: false,
        outer: Outer::Ground,
        struck: Body {
            stiffness: mat.stiffness,
            mass: 40.0,
        },
        tool,
        deflected: true,
    });
    *notice = Notice { line, left: NOTICE };
}

/// Returns the words that refuse a blow of `bit` on the face `hit` at planet position `pos`, or
/// nothing when it may dig: the depth gate, lifted for bare hands that dig up from soles `soles`
/// metres from the centre of the planet, see [`gated`], the tier of the stone, and a deep dig
/// `beside` a cave mouth.
fn barred(
    hit: &Struck,
    (pos, soles): (DVec3, Option<f64>),
    bit: Bit,
    beside: bool,
) -> Option<String> {
    let deep = beside && hit.deep + reach(bit.breaker) > START_DEPTH;
    let gate = gated(hit.deep, pos, bit.breaker, soles);
    let near_mouth = || deep.then(|| MOUTH_WORDS.to_string());
    refusal(gate, bit.tier, mineral_tier(hit.mineral)).or_else(near_mouth)
}

/// Opens the pit a blow at `at` broke into: a lattice point carved out of a voxel region, or, beside
/// a cave mouth, with no regions or near a cube face edge, a crater of the same volume, see [`open`].
/// A dig the gates refuse for `bit`, see [`barred`], or on ground dug to its cap, is refused with
/// the words that say why. The rubble fell with each blow, so the dig spills none.
pub(super) fn dig_ground(
    (at, soles, bit): (Vec3, Option<f64>, Bit),
    (terrain, location, held, anchor): (&Terrain, &Location, &Held, &Anchor),
    (lit, digs, vox): (Option<&Lit>, &mut Digs, Option<&mut Vox>),
    (dug_tx, sounds, flings, notice): (
        &mut MessageWriter<TerrainDug>,
        &mut MessageWriter<Impact>,
        &mut MessageWriter<Fling>,
        &mut Notice,
    ),
) {
    let (pos, globe) = (anchor.to_frame(at), terrain.globe());
    let blow = striker(held, &Place::on(globe.gravity(), globe.record()));
    let hit = struck(globe, digs, (location.body, pos), reach(bit.breaker));
    let beside = sealed(terrain, pos, true).is_some();
    let opened = match barred(&hit, (pos, soles), bit, beside) {
        Some(line) => Err(line),
        None => open(globe, (location.body, pos), (lit, &*digs, vox), !beside)
            .map_err(|why| worn_words(why).to_string()),
    };
    match opened {
        Err(line) => return reject_dig(at, (hit.mineral, line), blow, sounds, notice),
        Ok(Some(stamp)) => {
            digs.push(stamp);
            dug_tx.write(TerrainDug(stamp));
        }
        Ok(None) => {}
    }
    sounds.write(thud(at, hit.mineral, blow));
    flings.write_batch(dig_clods(hit.mineral, at, up(anchor, at)));
}

/// Refuses a dig at `at` on ground no dig opens, with the `words` that say why: the blow glances off
/// and the HUD says them.
fn refuse_kept(
    at: Vec3,
    (terrain, _, held, anchor): (&Terrain, &Location, &Held, &Anchor),
    words: &str,
    (sounds, notice): (&mut MessageWriter<Impact>, &mut Notice),
) {
    let globe = terrain.globe();
    let place = Place::on(globe.gravity(), globe.record());
    let mineral = dug_mineral(globe.record(), globe.seed(), anchor.to_frame(at), 0.0);
    let told = (mineral, words.to_string());
    reject_dig(at, told, striker(held, &place), sounds, notice);
}

/// ECS system handling `Foraged` ground dig strikes: a dig on the ground of the base, on the rock of a
/// cave or, for a dig that carves, beside a cave mouth is refused; a pick or a hammer in block or
/// level mode makes its shaped dig, anything else digs freeform, and bare hands whatever the depth
/// when they dig up from the soles of the robot. A running breaker digs as a siderite pick.
pub(crate) fn handle_dig(
    mut foraged: MessageReader<Foraged>,
    (terrain, location, held, anchor): (Res<Terrain>, Res<Location>, Res<Held>, Res<Anchor>),
    (mut digs, mut vox): (ResMut<Digs>, Option<ResMut<Vox>>),
    (mut dug_tx, mut sounds, mut flings, mut notice): (
        MessageWriter<TerrainDug>,
        MessageWriter<Impact>,
        MessageWriter<Fling>,
        ResMut<Notice>,
    ),
    (mut shaping, base, stance, drive): (Shaping, Option<Res<Base>>, Stance, Res<Drive>),
) {
    for ev in foraged.read() {
        if ev.target == HarvestTarget::Ground {
            let scene = (&*terrain, &*location, &*held, &*anchor);
            let (pos, shaped) = (anchor.to_frame(ev.at), !shaping.free(&held));
            let barred = kept(base.as_deref(), (&*terrain, location.body), pos)
                .or_else(|| sealed(&terrain, pos, shaped));
            if let Some(words) = barred {
                refuse_kept(ev.at, scene, words, (&mut sounds, &mut notice));
                continue;
            }
            if shaped {
                let told = (&mut sounds, &mut flings, &mut *notice);
                shaping.dig(ev.at, scene, (&*digs, vox.as_deref_mut()), told);
                continue;
            }
            dig_ground(
                (ev.at, stance.soles(&anchor), Bit::of(&held, &drive)),
                scene,
                (shaping.lit(), &mut digs, vox.as_deref_mut()),
                (&mut dug_tx, &mut sounds, &mut flings, &mut notice),
            );
        }
    }
}
