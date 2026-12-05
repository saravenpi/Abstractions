//! Tuning constants of the pack screen: the full scale of each bar the details of a tool draw. A number at its
//! full scale fills its bar; one past it fills it and no more.

/// Reach that fills the reach bar, in metres: the longest haft of the catalogue, with its grip.
pub const FULL_REACH: f32 = 1.6;

/// Mass that fills the mass bar, in kilograms.
pub const FULL_MASS: f32 = 3.0;

/// Depth that fills the edge, point or impact bar, in layers of the reference target: it has two.
pub const FULL_DEPTH: f32 = 2.0;

/// Speed of the head that fills the swing bar, in metres per second.
pub const FULL_SPEED: f32 = 20.0;

/// Share of what the robot carries, unitless, from which the load row of the pack warns.
pub const LOAD_WARN: f32 = 0.9;

/// Scratch hardness that fills the hardness bar, in Mohs.
pub const FULL_HARDNESS: f32 = 8.0;

/// Fracture toughness that fills the toughness bar, in MPa*m^0.5.
pub const FULL_TOUGHNESS: f32 = 6.5;

/// Tensile or bending strength that fills the strength bar, in MPa.
pub const FULL_STRENGTH: f32 = 380.0;

/// Young's modulus that fills the stiffness bar, in GPa.
pub const FULL_STIFFNESS: f32 = 200.0;

/// Render layer of the robot the pack screen shows. Layer 0 is the game and layer 1 the water
/// mirror (`render::layers`), so the game camera never draws the doll and its camera never draws
/// the world.
pub const DOLL_LAYER: usize = 2;

/// Width and height of the picture of the doll, in texels. It shows at two logical pixels per
/// texel, the size of a game pixel at the 720 pixel reference.
pub const DOLL_PIXELS: (u32, u32) = (72, 128);

/// Vertical field of view of the camera on the doll, in radians: narrow, so the body is not bent
/// by perspective.
pub const DOLL_FOV: f32 = 0.5;

/// Distance from the camera to the doll, in metres: the body fills nine tenths of the picture.
pub const DOLL_DISTANCE: f32 = 3.8;

/// Height the camera looks at above the root of the body, in metres: halfway between the soles
/// and the top of the helmet.
pub const DOLL_MIDDLE: f32 = -0.035;

/// Turn of the doll, in radians per second: a full turn in a little over twenty seconds.
pub const DOLL_TURN: f32 = 0.3;

/// Turns of the doll a drag across the whole width of its picture makes.
pub const DOLL_GRAB: f32 = 1.0;

/// Time in seconds over which the doll let go of eases from the speed of the drag back into its
/// slow turn: about two thirds of the way in this time.
pub const DOLL_EASE: f32 = 0.6;

/// Fastest the doll spins on after a fling, in radians per second.
pub const DOLL_FLING: f32 = 12.0;

/// Illuminance of the light on the doll, in lux, at the default exposure of its camera.
pub const DOLL_LIGHT: f32 = 4000.0;

/// Ambient light on the doll, in candela per square metre, so its far side stays readable.
pub const DOLL_AMBIENT: f32 = 600.0;

/// Defense of an armour piece that fills its bar: the most any plate gives, as a share of a blow.
pub const FULL_DEFENSE: f32 = 0.84;

/// Shield of an armour piece that fills its bar, in joules.
pub const FULL_SHIELD: f32 = 550.0;

/// Seconds the picture of a recipe takes to turn once around after its first craft.
pub const FIRST_TURN: f32 = 2.4;

/// Steps of the turn after a first craft: pictures drawn once each and kept.
pub const TURNS: u8 = 32;
