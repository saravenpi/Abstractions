//! Tuning of the impacts of rounds. Sizes in metres, speeds in metres per second, colours in linear
//! RGB, where a channel above 1 glows.

/// One kind of fleck an impact throws.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Throw {
    /// How many.
    pub count: u32,
    /// Radius of each, in metres.
    pub radius: f32,
    /// Speed of the fastest, in metres per second; each flies at 60 to 140 percent of it.
    pub speed: f32,
    /// Linear RGB colour; above 1 it glows.
    pub colour: [f32; 3],
    /// True when it shines wet.
    pub wet: bool,
    /// How far each strays off the bounce, unitless: 1 is 45 degrees.
    pub spread: f32,
    /// How far each leans out along the normal of the surface past the bounce, unitless.
    pub lift: f32,
}

/// Throws nothing.
pub const NONE: Throw = Throw { count: 0, ..SPARKS };

/// The hot sparks of a round on metal.
pub const SPARKS: Throw = Throw {
    count: 12,
    radius: 0.011,
    speed: 7.0,
    colour: [5.0, 2.6, 0.9],
    wet: false,
    spread: 0.7,
    lift: 0.2,
};

/// The few sparks of a round on rock.
pub const ROCK_SPARKS: Throw = Throw {
    count: 5,
    speed: 5.0,
    ..SPARKS
};

/// The stone chips of a round on rock, in the colour of the rock.
pub const CHIPS: Throw = Throw {
    count: 8,
    radius: 0.02,
    speed: 3.2,
    colour: [0.4, 0.38, 0.35],
    wet: false,
    spread: 0.6,
    lift: 0.6,
};

/// The dirt a round throws up from soft ground, in the colour of the ground.
pub const DIRT: Throw = Throw {
    count: 12,
    radius: 0.022,
    speed: 3.6,
    colour: [0.3, 0.24, 0.17],
    wet: false,
    spread: 0.5,
    lift: 1.4,
};

/// The splinters of a round on wood.
pub const SPLINTERS: Throw = Throw {
    count: 8,
    radius: 0.017,
    speed: 3.8,
    colour: [0.62, 0.46, 0.27],
    wet: false,
    spread: 0.8,
    lift: 0.4,
};

/// The drops of a round on water: they jump up and fall back.
pub const DROPS: Throw = Throw {
    count: 12,
    radius: 0.016,
    speed: 4.2,
    colour: [0.78, 0.86, 0.9],
    wet: true,
    spread: 0.35,
    lift: 2.5,
};

/// The spurt of a round in an animal, in the colour of its blood.
pub const SPURT: Throw = Throw {
    count: 6,
    radius: 0.013,
    speed: 2.6,
    colour: [0.4, 0.05, 0.04],
    wet: true,
    spread: 0.6,
    lift: 0.5,
};

/// Linear RGB colour of the flesh of an animal when blood is not shown: a dull dust of hide.
pub const HIDE: [f32; 3] = [0.36, 0.3, 0.26];

/// Linear RGB colour of a stone or an ore struck off the ground, whose own colour is not read.
pub const STONE: [f32; 3] = [0.42, 0.4, 0.37];

/// Linear RGB colour of the dust of wood.
pub const SAWDUST: [f32; 3] = [0.6, 0.48, 0.32];

/// Linear RGB colour of a splash.
pub const FOAM: [f32; 3] = [0.82, 0.9, 0.95];

/// Reach of the dust of an impact on rock or soil, in metres.
pub const DUST: f32 = 0.55;

/// Reach of the dust of an impact on wood, in metres.
pub const WOOD_DUST: f32 = 0.3;

/// Reach of the splash of an impact on water, in metres.
pub const SPLASH: f32 = 0.45;

/// Metres off the surface the flecks start, so they do not start inside it.
pub const OFF: f32 = 0.02;

/// Metres from the ground within which a collider struck counts as the ground itself.
pub const ON_GROUND: f32 = 0.5;

/// Metres past the point struck the ray that names the collider reaches.
pub const PAST: f32 = 0.05;
