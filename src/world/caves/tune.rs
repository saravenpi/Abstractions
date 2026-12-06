//! Tuning of the caves: where they open, which kind the ground makes and how they stream in.

/// Kelvin of annual mean air under which the ground holds ice caves.
pub const FROST: f32 = 268.0;

/// Volcano height, as a share of the highest mountains, over which the ground holds lava tubes.
pub const CONE: f32 = 0.08;

/// Inland measure under which a cliff stands over the sea.
pub const SHORE: f32 = 0.12;

/// Metres above the sea under which a coastal cliff can hold a sea cave.
pub const SHORE_TOP: f32 = 60.0;

/// Wetness, 1 being the coasts of home, over which wet ground dissolves into karst.
pub const WET: f32 = 0.45;

/// Rise over run from which a slope holds a cliff mouth (about 29 degrees).
pub const CLIFF: f32 = 0.55;

/// Rise over run from which a slope holds an arch or a crevice in bare rock (about 14 degrees).
pub const GENTLE: f32 = 0.25;

/// Rise over run from which any rock opens in a crevice (about 35 degrees).
pub const CANYON: f32 = 0.7;

/// Share of caves that are crystal grottos whatever the ground.
pub const VARIETY: f64 = 0.2;

/// Share of the 320 m cells of dry land that try for a cave.
pub const SPAWN_CHANCE: f64 = 0.5;

/// Places tried in one cell for the mouth of its cave: the steepest that suits wins.
pub const TRIES: usize = 6;

/// Share of the steepest rise the robot walks up, [`crate::space::footing::WALKABLE`], that the
/// ground of a mouth may rise at, read over [`RUN`] metres either side: the way up to the mouth stays
/// walkable, with room for the bumps of the ground between two reads. Unit: none.
pub const APPROACH: f32 = 0.75;

/// Metres either side of a place over which its slope is read.
pub const RUN: f32 = 5.0;

/// Metres the player moves before the caves around are looked for again.
pub const RESCAN_M: f64 = 8.0;

/// Built caves put in the world per frame in play: each costs entities and an upload, not geometry.
pub const SPAWNS_PER_FRAME: usize = 1;

/// Metres of air kept between the floor of any cave and the sea level: no cave floods.
pub const DRY: f32 = 1.0;

/// Passes of the quarter, half, quarter blur over the half-sizes of the rings along a cave tube: three
/// spread a change of size over about 2 m of wall on each side of a ring. A count of passes.
pub const EASE: usize = 3;

/// Share of the light the cave lights and the glowing life were tuned at that they give now. They were
/// tuned through the exposure of the day, EV100 9.7; under rock the eye opens to its limit,
/// [`crate::render::DARKEST_EV`], 4.7 stops further, so light 2 to the minus 4.7 as strong shows as
/// bright as before. A cave keeps the look it was tuned at, pools of light at its growths and nothing
/// blown out, and its life glows nearer the faint light of real bioluminescence. Unit: none.
pub const ADAPTED: f32 = 0.0385;

/// Lumens a light of a cave gives for each square metre of the half-width of the cave around it, squared:
/// about 20 lux on its walls, which the eye opened for the dark under rock shows as the dim place 500 lux
/// made through the exposure of the day. Unit: lumens per square metre.
pub const LIGHT: f32 = 6000.0 * ADAPTED;

/// Rings of the main tunnel from one light to the next: about 15 m, three times the width of a tunnel.
/// A count of rings.
pub const LIGHT_EVERY: usize = 3;

/// Reach of a light as a multiple of the half-width of the cave around it: past the walls beside it and
/// short of the next light but one. Unit: none.
pub const LIGHT_REACH: f32 = 4.0;

/// Metres a light of a cave stops short of the nearest ground: a light has no shadows and shines through
/// rock, and the ground between two reads of [`COVER_STEP`] can lie this much nearer. Unit: metres.
pub const COVER_SKIN: f32 = 1.0;

/// Metres between two reads of the ground around a light of a cave, along a ring and from one ring to
/// the next. Unit: metres.
pub const COVER_STEP: f32 = 0.75;

/// Least reach of a light of a cave: past the floor under it and the roof over it. A spot under rock
/// too thin for that has no light. Unit: metres.
pub const LIGHT_LEAST: f32 = 2.5;

/// Metres around the rock of a cave, counted from the point a dig strikes, that no dig opens: the reach
/// of the widest carve, 1.25 m, and half a metre of wall left standing.
pub const KEEP_ROCK: f32 = 1.75;

/// Metres past the hole of a mouth where no dig lowers the ground: the stones around the mouth stand up
/// to 5 m past the hole, and the widest crater reaches 1.85 m.
pub const KEEP_MOUTH: f32 = 7.0;

/// Metres over and under the entrance of a mouth within which the ground around it is kept: more than
/// the ground of the steepest slope a mouth opens in climbs over [`KEEP_MOUTH`] past its hole.
pub const KEEP_TALL: f32 = 20.0;

/// Metres from the point a carve strikes to the furthest brick column it changes or its mesher reads:
/// the widest carve with its falloff and the pad of the mesher.
pub const CARVE_SPAN: f32 = 5.0;

/// Metres past the hole of a mouth that the cells it cuts reach: half the diagonal of a 2 m cell.
pub const CUT_REACH: f32 = 1.5;

/// Radius in metres of the fillet the ground of a mouth turns down into its hole on.
pub const LIP_FILLET: f32 = 1.5;

/// Rings of the lip of a mouth from just inside its rim to its throat. A count of rings.
pub const LIP_RINGS: usize = 4;

/// Metres past the cells a hole cuts over which the ground around a mouth turns from bare rock to
/// the ground of the place.
pub const LIP_BLEND: f32 = 1.5;

/// Metres from a carve within which a mouth it could plug opens: the footprint of the carve, three
/// brick columns either way, and the widest hole.
pub const PLUG_SCAN: f32 = 40.0;

/// Most lights of a cave that cast shadows at once: the ones nearest the camera. Each costs a cube of
/// shadow maps. A count of lights.
pub const SHADOWED: usize = 3;

/// Metres from the camera past which a light of a cave casts no shadow, however few lights are nearer.
pub const SHADOW_REACH: f32 = 40.0;

/// Seconds a light of a cave takes to hand its light to its twin with shadows, or back. Unit: seconds.
pub const SHADOW_FADE: f32 = 0.6;

/// Most degrees between the faces that meet at a corner of the rock of a cave for the corner to blend them
/// into one smooth normal: the walls of a tube bend about 11 degrees from one side to the next, and a rock
/// laid on a wall stands out sharper. Unit: degrees.
pub const CREASE: f32 = 40.0;

/// Most share of scree on the floor of a cave, laid over its bare rock. Unit: none.
pub const SCREE: f32 = 0.6;

/// Vertical part of the normal of the rock between which a floor starts and ends taking its scree: from
/// a slope of about 60 degrees to one of about 25. Unit: none.
pub const SCREE_FLOOR: (f32, f32) = (0.5, 0.9);

/// Luminance of the brightest face of glowing cave flora at full glow, scaled by the camera exposure like
/// every lit thing, so a glowing cap is a bright patch that keeps its shading and never one flat colour.
/// About 30 times what the cave light gives the rock around it, 6 cd/m2 seen by the eye opened for the
/// dark as 160 were through the exposure of the day. Unit: candela per square metre.
pub const GLOW_NITS: f32 = 160.0 * ADAPTED;

/// The grain of the patterns of the living flora, see `caves/flesh.wesl`: speckles per metre on a cap,
/// lamellae per turn under a cap, fibres per turn round a stem or a root, and the metres the tip of a
/// strand of full swing moves in the draught. Units: per metre, per turn, per turn, metres per metre.
pub const GRAIN: [f32; 4] = [9.0, 160.0, 40.0, 1.0];
/// Share of its mass a mineral node keeps under which it is drawn broken, its crystals snapped to stumps.
/// Unit: none.
pub const BROKEN_LEFT: f32 = 0.5;
