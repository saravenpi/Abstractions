//! Tuning of who hears whom and how: the reach of a voice, the touch that carries it through a
//! vacuum, and how long speech may wait.

/// Height of the mouth over the origin of a robot, in metres.
pub const MOUTH: f32 = 1.4;

/// Reach of a speaking voice in metres: inside it the voice is at its level, past it falls as
/// `1 / r`.
pub const REACH: f32 = 1.0;

/// Distance in metres between two robots under which they touch, helmet to helmet or hand to
/// shoulder, and a vacuum carries a dull voice between them.
pub const TOUCH: f32 = 1.0;

/// Share of a voice two touching robots carry to each other through their bodies.
pub const TOUCH_SHARE: f32 = 0.5;

/// Share of a voice the hull of a ship carries between two players seated in it.
pub const HULL_SHARE: f32 = 0.35;

/// Speed of sound of the air of home in metres per second, against which a voice is coloured.
pub const HOME_SOUND: f32 = 343.0;

/// Most seconds a voice waits on its way: a radio farther away than this many light-seconds is
/// out of reach.
pub const WAIT_MAX: f64 = 60.0;

/// Seconds after the last packet of a speaker their line is freed for another voice.
pub const LINE_IDLE: f64 = 2.0;

/// Seconds after the last packet of a speaker they are still shown talking.
pub const SHOWN: f64 = 0.3;

/// Packets lost in a row that are filled in by the decoder. A longer gap is skipped.
pub const CONCEAL: u16 = 3;
