//! Tuning constants of the pack: what the robot's frame lifts and how a load slows it.

/// Mass the robot's frame carries under home gravity, in kilograms.
pub const CARRY: f32 = 25.0;

/// Gravity the carried mass is measured under, in metres per second squared.
pub const HOME_GRAVITY: f32 = 9.81;

/// Share of the carried mass above which walking slows, unitless.
pub const SLOW_FROM: f32 = 0.6;

/// Share of the walking speed left at a full load, unitless.
pub const SLOWEST: f32 = 0.5;

/// Mass of sinew or resin one binding takes, in kilograms.
pub const BINDING: f32 = 0.02;

/// Mass under which a stack is used up, in kilograms.
pub const CRUMB: f32 = 1.0e-4;

/// Most mass of rock one pick breaks off, in kilograms: what the robot's hands and its tool part from
/// the stone in one go. It is a tenth of what the frame carries, so a full pack takes several picks.
pub const HANDFUL: f32 = 2.5;

/// Farthest from the robot a rock can be and still be broken up, in metres.
pub const REACH: f32 = 2.5;

/// Longest ray cast from the camera to find the rock under the crosshair, in metres. It is longer
/// than [`REACH`] because the camera may stand behind the robot.
pub const SIGHT: f32 = 12.0;

/// The key that picks a stone up off the ground.
pub const PICK_KEY: bevy::input::keyboard::KeyCode = bevy::input::keyboard::KeyCode::KeyH;

/// Seconds a notice of what the robot picked up shows on the prompt line.
pub const NOTICE: f32 = 2.5;

/// Energy of a blow of the bare fist on a rock, in joules: a hard punch.
pub const FIST_JOULES: f32 = 30.0;

/// Young's modulus of the plate of the robot's hand, in gigapascals: an aluminium alloy.
pub const FIST_STIFFNESS: f32 = 70.0;

/// Mass of the robot's fist that rings against a rock, in kilograms.
pub const FIST_MASS: f32 = 0.5;

/// Speed a piece broken off a rock flies off at, in metres per second.
pub const PIECE_SPEED: f32 = 2.5;

/// Kilograms of each stone underfoot the workshop may draw on to make the kit, more than any of its
/// tools weighs. The kit takes nothing from the pack: the robot wakes with its tools made.
pub const KIT_STONE: f32 = 10.0;

/// Cubic metres of trunk, as the chop reads it, that give one more log when a tree falls: a tree of 8 m
/// gives one, a forest tree of 20 m about eight, a giant the most.
pub const LOG_VOLUME: f32 = 2.0;

/// Most logs a falling tree gives past the usual ones, however large: a giant fills a pack, not three.
pub const TIMBER_MOST: u16 = 16;

/// Hardness a pick head must reach to bite at a tier, as `(tier, Mohs)`: any stone from Mohs 3 is a
/// stone pick, corundum from 8.5 cuts at tier 4, silicon carbide and diamond from 9.25 at tier 5.
pub const BITE: [(u8, f32); 3] = [(1, 3.0), (4, 8.5), (5, 9.25)];

/// Strength a tough metal head must reach to hold at a tier, as `(tier, MPa)`: native copper at
/// tier 2, meteoric iron at tier 3.
pub const METAL: [(u8, f32); 2] = [(2, 200.0), (3, 350.0)];

/// Fracture toughness from which a head counts as a tough metal that holds by its strength, in
/// MPa·m^0.5: native copper and iron, nephrite and corundum reach it, brittle ores do not.
pub const TOUGH: f32 = 4.0;

/// Fracture toughness under which a head shatters on rock and makes a pick one tier lower, in
/// MPa·m^0.5: glass, obsidian and ice.
pub const BRITTLE: f32 = 1.0;
