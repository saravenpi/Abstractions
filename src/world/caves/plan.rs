//! Deterministic procedural cave network planner keyed by planet seed and 320 m surface cells.

use bevy::prelude::*;

pub use super::layout::{build_plan, caves_near};
use crate::universe::PlanetClass;
use crate::universe::hash::{Rng, child};
use crate::world::globe::Chart;
use crate::world::{CHUNK_SIZE, SEA_LEVEL, Terrain};

/// Width of one cave spatial cell in chart metres (divides `BLOCK = 3840 m` and `CHUNK_SIZE = 64 m`).
pub const CAVE_CELL: f32 = 320.0;

/// Minimum surface height above sea level for a cave entrance.
const MIN_SURFACE_Y: f32 = 8.0;

/// Share of dry land cells that spawn a cave entrance.
const SPAWN_CHANCE: f64 = 0.40;

/// Metres the hole cut in the ground reaches past the entrance radius: room for the ramp down.
const HOLE_MARGIN: f32 = 1.5;

/// Salt mixed into planet seed for cave generation.
const CAVE_SALT: u64 = 0xCA7E_5EED_91A3_4B21;

/// Subterranean theme assigned to a cave from its planet class and seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CaveBiome {
    /// Hanging glowing leaf vines, ceiling moss mats, and cyan/emerald glow.
    BioluminescentGrotto,
    /// Giant glowing mineral crystal clusters, pale refracted light, and sharp stalactites.
    CrystalSpire,
    /// Smooth root-carved caverns, giant glowing fungal caps, and amber/teal bioluminescence.
    MycelialDepths,
}

/// Stable identifier of one procedural cave on a planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CaveId {
    /// Cube face index, or 0 on a flat chart.
    pub face: u8,
    /// Cell X index counted from the middle of the chart.
    pub cell_x: i32,
    /// Cell Z index counted from the middle of the chart.
    pub cell_z: i32,
}

/// Surface entrance portal metadata for fast hole carving and streaming checks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CavePortal {
    /// Stable cave identifier.
    pub id: CaveId,
    /// Entrance center in the caller's chart coordinates.
    pub entry_xz: Vec2,
    /// Ground height at the entrance center in metres above sea level.
    pub entry_y: f32,
    /// Entrance opening radius in metres (`3.6..5.2`).
    pub entry_radius: f32,
    /// Visual and ecological cave theme.
    pub biome: CaveBiome,
    /// Deterministic seed of this cave.
    pub seed: u64,
}

impl CavePortal {
    /// Returns the radius in metres of the hole the mouth cuts in the ground.
    pub fn hole(&self) -> f32 {
        self.entry_radius + HOLE_MARGIN
    }

    /// Returns true when the mouth cuts cell `(i, j)`, both its triangles, out of a grid of `step`
    /// chart units whose low corner is `origin`: the centre of the cell lies in the hole. The ground
    /// mesh, the ground collider and the wall of the mouth all cut by this one rule. Whole cells
    /// make the rim a staircase that only ever turns one way around the entrance.
    pub fn cuts(&self, origin: Vec2, step: f32, (i, j): (usize, usize)) -> bool {
        let centre = origin + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * step;
        centre.distance(self.entry_xz) < self.hole()
    }

    /// Returns true when grid vertex `at`, a chart position, may be a corner of a cut cell: a
    /// dig leaves its height alone, so the rim of the hole keeps the shape the wall is joined to.
    pub fn pins(&self, at: Vec2, step: f32) -> bool {
        at.distance(self.entry_xz) < self.hole() + step
    }
}

/// One elliptical cross-section station along a cave tunnel or chamber spine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpineNode {
    /// Center position in the cave's tangent frame (Y is metres above sea level).
    pub pos: Vec3,
    /// Horizontal half-width in metres.
    pub rx: f32,
    /// Vertical half-height in metres.
    pub ry: f32,
}

/// Side alcove branching off the main cavern chamber.
#[derive(Debug, Clone, PartialEq)]
pub struct CaveAlcove {
    /// Spine nodes from chamber wall to alcove tip.
    pub spine: Vec<SpineNode>,
}

/// Full deterministic layout of one cave: portal, main tunnel/chamber spine, and side alcoves.
#[derive(Debug, Clone, PartialEq)]
pub struct CavePlan {
    /// Stable cave identifier.
    pub id: CaveId,
    /// Deterministic seed of this cave.
    pub seed: u64,
    /// Cave biome theme.
    pub biome: CaveBiome,
    /// Entrance center in caller's chart coordinates.
    pub entry_xz: Vec2,
    /// Entrance ground height in metres above sea level.
    pub entry_y: f32,
    /// Entrance portal radius in metres.
    pub entry_radius: f32,
    /// Main descending tunnel and grand cavern chamber spine.
    pub main_spine: Vec<SpineNode>,
    /// One or two side crystal alcoves branching off the main chamber.
    pub alcoves: Vec<CaveAlcove>,
    /// Center of the main cavern chamber in cave frame coordinates.
    pub chamber_center: Vec3,
    /// Walkable floor Y of the main cavern chamber.
    pub chamber_floor_y: f32,
    /// Ceiling Y of the main cavern chamber.
    pub chamber_ceiling_y: f32,
    /// Horizontal radius of the main cavern chamber.
    pub chamber_radius: f32,
}

impl CavePlan {
    /// Returns the radius in metres of the hole the mouth cuts in the ground.
    pub fn hole(&self) -> f32 {
        self.entry_radius + HOLE_MARGIN
    }

    /// Returns the unit direction, in the plane of the cave frame, from the entrance to the tunnel.
    pub fn forward(&self) -> Vec2 {
        let first = self.main_spine[0].pos;
        Vec2::new(first.x, first.z).normalize_or(Vec2::X)
    }
}

/// Returns the cave portal in 320 m spatial `cell` of `terrain`, or nothing when the cell has no cave.
pub fn portal_in_cell(terrain: &Terrain, cell: IVec2) -> Option<CavePortal> {
    let globe = terrain.globe();
    let home = globe.has_ground().then(|| terrain.home(cell, CAVE_CELL))?;
    let face = match terrain.chart() {
        Chart::Face { face, .. } => face as u8 + 1,
        _ => 0,
    };
    let key =
        (u64::from(face) << 56) ^ ((home.id.x as u32 as u64) << 28) ^ (home.id.y as u32 as u64);
    let seed = child(terrain.seed() ^ CAVE_SALT, key);
    let mut rng = Rng::new(seed);
    let (cx, cz) = (rng.below(5) as i32, rng.below(5) as i32);
    if rng.unit() > SPAWN_CHANCE || (face == 0 && home.id == IVec2::ZERO && cx == 0 && cz == 0) {
        return None;
    }
    let entry_radius = 3.6 + rng.unit() as f32 * 1.6;
    let off = Vec2::new(
        cx as f32 * CHUNK_SIZE + 20.0 + rng.unit() as f32 * 24.0,
        cz as f32 * CHUNK_SIZE + 20.0 + rng.unit() as f32 * 24.0,
    );
    let local = home.cell.as_vec2() * CAVE_CELL + off;
    let entry_y = home.view.height(local.x, local.y);
    let pos = home.view.embed(local.x, entry_y, local.y);
    let ok = entry_y > SEA_LEVEL + MIN_SURFACE_Y
        && !home.view.pond_at(local.x, local.y)
        && !home.view.river_at(local.x, local.y)
        && !globe.on_pad(pos, 24.0)
        && !globe.reserve().is_some_and(|r| r.covers(pos, 32.0));
    let biome = match (globe.record().class, rng.below(3)) {
        (PlanetClass::Ice | PlanetClass::Barren | PlanetClass::Lava, 0 | 1)
        | (PlanetClass::Desert, 1) => CaveBiome::CrystalSpire,
        (PlanetClass::Island | PlanetClass::Ocean, 0) | (_, 0) => CaveBiome::BioluminescentGrotto,
        (_, 1) => CaveBiome::CrystalSpire,
        _ => CaveBiome::MycelialDepths,
    };
    ok.then_some(CavePortal {
        id: CaveId {
            face,
            cell_x: home.id.x,
            cell_z: home.id.y,
        },
        entry_xz: local + home.offset,
        entry_y,
        entry_radius,
        biome,
        seed,
    })
}

/// Fast O(1) lookup returning the cave portal containing `chart_xz`, if any.
pub fn cave_portal_at(terrain: &Terrain, chart_xz: Vec2) -> Option<CavePortal> {
    let cell = (chart_xz / CAVE_CELL).floor().as_ivec2();
    let portal = portal_in_cell(terrain, cell)?;
    (portal.entry_xz.distance(chart_xz) <= portal.entry_radius).then_some(portal)
}

/// Fast O(1) lookup returning the cave portal lying inside 64 m chunk `coord`, if any.
pub fn portal_in_chunk(terrain: &Terrain, coord: IVec2) -> Option<CavePortal> {
    let min = coord.as_vec2() * CHUNK_SIZE;
    let cell = ((min + Vec2::splat(CHUNK_SIZE * 0.5)) / CAVE_CELL)
        .floor()
        .as_ivec2();
    let portal = portal_in_cell(terrain, cell)?;
    let inside = portal.entry_xz.x >= min.x
        && portal.entry_xz.x < min.x + CHUNK_SIZE
        && portal.entry_xz.y >= min.y
        && portal.entry_xz.y < min.y + CHUNK_SIZE;
    inside.then_some(portal)
}
