//! The live values the game sets for the audio thread, read there by index.

/// A live value read by the audio thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Param {
    /// Master volume.
    Master,
    /// Music volume.
    Music,
    /// Effects volume.
    Effects,
    /// Music level asked by the scene.
    MusicLevel,
    /// Daylight.
    Day,
    /// Depth under water.
    Submerged,
    /// Wind strength, already thinned by altitude.
    Wind,
    /// Shore closeness.
    Shore,
    /// Depth inside the clouds.
    Cloud,
    /// Whether the listener is in the cabin.
    Cabin,
    /// Whether the listener is in space.
    Space,
    /// Whether the planet is the home planet.
    Home,
    /// Rush of air past a flying body.
    Rush,
    /// Push of the boot boosters.
    Boost,
    /// Flutter of the wingsuit cloth.
    Flutter,
    /// Speed of the air past a flying body, which sets the pitch of its rush.
    Speed,
    /// Buffeting of the air on a flying body.
    Buffet,
    /// Side of the shoreline: 0 left, 0.5 ahead, 1 right.
    ShoreSide,
    /// Corner in hertz of the low-pass a kilometre of the air around the listener makes.
    AirFar,
    /// Exponent of the distance in the law of that corner.
    AirSlope,
    /// Class of the planet, as [`super::planet::code`] writes it.
    Class,
    /// How hard it rains around the listener.
    Rain,
    /// How much dust blows past the listener.
    Dust,
    /// Whether the dynamic range is reduced.
    Reduced,
    /// Whether both ears get the same sound.
    Mono,
    /// Level of the sounds of the world: 0 while the game is paused, 1 otherwise, and under the
    /// loading cover as far as [`super::Waking`] has come.
    World,
    /// How loud the small life around the listener is.
    Chirr,
    /// Whether the listener is in the habitat of the base.
    Indoors,
    /// Share of the open air the door of the habitat lets in to the listener.
    Leak,
    /// Health of the robot of this machine.
    Health,
    /// Whether the repair station mends the robot of this machine.
    Mending,
    /// How far the listener is in a cave.
    Cave,
}

/// Number of [`Param`] values.
pub const PARAMS: usize = 32;

impl Param {
    /// Every parameter, in index order.
    pub const ALL: [Param; PARAMS] = [
        Param::Master,
        Param::Music,
        Param::Effects,
        Param::MusicLevel,
        Param::Day,
        Param::Submerged,
        Param::Wind,
        Param::Shore,
        Param::Cloud,
        Param::Cabin,
        Param::Space,
        Param::Home,
        Param::Rush,
        Param::Boost,
        Param::Flutter,
        Param::Speed,
        Param::Buffet,
        Param::ShoreSide,
        Param::AirFar,
        Param::AirSlope,
        Param::Class,
        Param::Rain,
        Param::Dust,
        Param::Reduced,
        Param::Mono,
        Param::World,
        Param::Chirr,
        Param::Indoors,
        Param::Leak,
        Param::Health,
        Param::Mending,
        Param::Cave,
    ];
}
