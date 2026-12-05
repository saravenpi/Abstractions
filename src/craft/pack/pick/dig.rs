//! Terrain digging and underground mineral vein harvesting, boosted by Crush pickaxes.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::limit::{kept, refusal, sealed};
use super::mode::{Shaping, thud};
use super::tier::{Breaker, breaker, mineral_tier, tool_tier};
use super::tunnel::{sunk, tunnel};
use super::{Foraged, HarvestTarget, striker};
use crate::audio::{Body, Impact, Outer};
use crate::craft::build::Place;
use crate::craft::ground::Spill;
use crate::craft::matter::Mineral;
use crate::craft::pack::Notice;
use crate::craft::pack::tune::{NOTICE, PIECE_SPEED};
use crate::craft::wield::Held;
use crate::effects::Fling;
use crate::home::Base;
use crate::space::{Anchor, Location, up};
use crate::universe::PlanetRecord;
use crate::world::Terrain;
use crate::world::digs::{DIG_DEPTH, DIG_RADIUS, DigStamp, Digs, TerrainDug};
use crate::world::rocks::vein_mineral;
use crate::world::vox::tune::START_DEPTH;
use crate::world::vox::{Vox, worn_words};

/// Returns `(dig_depth, ore_chunks)` for what the robot breaks rock with: a pickaxe or a hammer digs
/// deeper and yields more.
pub fn dig_power(breaker: Breaker) -> (f32, u16) {
    match breaker {
        Breaker::Pick | Breaker::Hammer => (0.85, 2),
        Breaker::Other => (0.60, 1),
        Breaker::Hands => (DIG_DEPTH, 1),
    }
}

/// Samples the underground mineral vein struck at `(pos_m, total_depth)`, falling back to surface rock.
pub fn dug_mineral(record: &PlanetRecord, seed: u64, pos_m: DVec3, total_depth: f32) -> Mineral {
    vein_mineral(record, seed, pos_m, total_depth)
        .or_else(|| Mineral::SURFACE.into_iter().find(|m| m.lies_on(record)))
        .unwrap_or(Mineral::Basalt)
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

/// Digs the ground at `at`: a deep dig carves a voxel region, any other stamps one crater, whose
/// direction is rounded to the `f32` the network carries so every player holds the same stamp. Ground
/// dug to its cap refuses the dig and says why, and so does a deep dig beside a cave mouth. Samples
/// the ore vein at the dug point and spills its chunks on the ground as a heap.
pub(super) fn dig_ground(
    at: Vec3,
    (terrain, location, held, anchor): (&Terrain, &Location, &Held, &Anchor),
    (spills, digs, vox): (&mut MessageWriter<Spill>, &mut Digs, Option<&mut Vox>),
    (dug_tx, sounds, flings, notice): (
        &mut MessageWriter<TerrainDug>,
        &mut MessageWriter<Impact>,
        &mut MessageWriter<Fling>,
        &mut Notice,
    ),
) {
    let (depth, want_chunks) = dig_power(breaker(held));
    let pos_m = anchor.to_frame(at);
    let dir = pos_m.normalize_or(DVec3::Y);
    let globe = terrain.globe();
    let place = Place::on(globe.gravity(), globe.record());
    let deep = digs
        .depth_at(location.body, dir, globe.radius())
        .max(sunk(globe, pos_m));
    let mineral = dug_mineral(
        globe.record(),
        globe.seed(),
        pos_m - dir * f64::from(depth),
        deep + depth,
    );
    let near_mouth = || sealed(terrain, pos_m, deep + depth > START_DEPTH).map(str::to_string);
    let barred = refusal(deep, tool_tier(held), mineral_tier(mineral)).or_else(near_mouth);
    if let Some(line) = barred {
        reject_dig(at, (mineral, line), striker(held, &place), sounds, notice);
        return;
    }
    let dig = (location.body, pos_m, depth);
    let carved = vox.map_or(Ok(false), |vox| tunnel(globe, dig, deep, vox, digs));
    if let Err(why) = carved {
        let line = worn_words(why).to_string();
        reject_dig(at, (mineral, line), striker(held, &place), sounds, notice);
        return;
    }
    if carved != Ok(true) {
        let stamp = DigStamp {
            planet: location.body,
            dir: dir.as_vec3().as_dvec3().to_array(),
            radius: DIG_RADIUS,
            depth,
        };
        digs.push(stamp);
        dug_tx.write(TerrainDug(stamp));
    }
    spills.write(Spill {
        at,
        stack: super::ore(mineral, want_chunks),
    });
    sounds.write(thud(at, mineral, striker(held, &place)));
    for clod in dig_clods(mineral, at, up(anchor, at)) {
        flings.write(clod);
    }
}

/// What the depth under the crosshair reads: the dig marks, the world, where the robot is and the
/// anchor of render space, each missing while no world is loaded.
pub(crate) type Below<'w> = (
    Option<Res<'w, Digs>>,
    Option<Res<'w, Terrain>>,
    Option<Res<'w, Location>>,
    Option<Res<'w, Anchor>>,
);

/// Returns how deep the ground at `at`, a point in render space, is dug, in centimetres, or
/// nothing while no world is loaded.
pub(crate) fn dug_cm(at: Vec3, (digs, terrain, location, anchor): &Below) -> Option<u32> {
    let (digs, terrain) = (digs.as_ref()?, terrain.as_ref()?);
    let (location, anchor) = (location.as_ref()?, anchor.as_ref()?);
    let dir = anchor.to_frame(at).normalize_or(DVec3::Y);
    let depth = digs.depth_at(location.body, dir, terrain.globe().radius());
    Some((depth.max(0.0) * 100.0).round() as u32)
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
/// level mode makes its shaped dig, anything else digs freeform.
pub(crate) fn handle_dig(
    mut foraged: MessageReader<Foraged>,
    (terrain, location, held, anchor): (Res<Terrain>, Res<Location>, Res<Held>, Res<Anchor>),
    (mut spills, mut digs, mut vox): (MessageWriter<Spill>, ResMut<Digs>, Option<ResMut<Vox>>),
    (mut dug_tx, mut sounds, mut flings, mut notice): (
        MessageWriter<TerrainDug>,
        MessageWriter<Impact>,
        MessageWriter<Fling>,
        ResMut<Notice>,
    ),
    (mut shaping, base): (Shaping, Option<Res<Base>>),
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
                shaping.dig(
                    ev.at,
                    scene,
                    (&mut spills, &*digs, vox.as_deref_mut()),
                    told,
                );
                continue;
            }
            dig_ground(
                ev.at,
                scene,
                (&mut spills, &mut digs, vox.as_deref_mut()),
                (&mut dug_tx, &mut sounds, &mut flings, &mut notice),
            );
        }
    }
}
