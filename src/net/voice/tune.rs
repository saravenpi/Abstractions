//! Tuning of who hears whom and how: the reach of a voice, the touch that carries it through a
//! vacuum, how much speech may wait, and the radios of the suit, the ship and the base.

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

/// Seconds of speech kept per speaker while it waits for the time light or sound takes: a voice
/// message from another planet. Past it the oldest is dropped and the listener told.
pub const MESSAGE_KEPT: f64 = 60.0;

/// Most other players whose speech is kept at once. A further speaker is not heard.
pub const SPEAKERS_MAX: usize = 16;

/// Seconds of lateness from which a voice is shown as a message: when it will arrive, or when it
/// was sent.
pub const MESSAGE_LATE: f64 = 2.0;

/// Seconds after the last packet of a speaker their line is freed for another voice.
pub const LINE_IDLE: f64 = 2.0;

/// Seconds after the last packet of a speaker they are still shown talking.
pub const SHOWN: f64 = 0.3;

/// Packets lost in a row that are filled in by the decoder. A longer gap is skipped.
pub const CONCEAL: u16 = 3;

/// Frequency of the radios of the suits, and of the ship and the base talking to a suit, in hertz:
/// UHF, which an omnidirectional whip antenna carries.
pub const UHF: f64 = 400.0e6;

/// Frequency of the dishes of the ships and the base talking to each other, in hertz: X band, the
/// band of the deep space network.
pub const X_BAND: f64 = 8.4e9;

/// Width of the band a voice takes, in hertz.
pub const VOICE_BAND: f64 = 3_100.0;

/// Share of the area of a dish that gathers the wave: its aperture efficiency.
pub const DISH_EFFICIENCY: f64 = 0.6;

/// The UHF radio of a suit: watts sent, antenna gain as a ratio (an omni whip, 0 dBi), and the
/// noise temperature of its receiver in kelvin.
pub const SUIT_UHF: (f64, f64, f64) = (0.5, 1.0, 290.0);

/// The UHF radio of a ship, for the suits: watts, gain as a ratio (6 dBi), receiver kelvin.
pub const SHIP_UHF: (f64, f64, f64) = (20.0, 4.0, 290.0);

/// The dish of a ship: watts sent, diameter in metres, and the noise temperature of its cooled
/// receiver in kelvin.
pub const SHIP_DISH: (f64, f64, f64) = (500.0, 5.0, 50.0);

/// The UHF array of the base: watts, gain as a ratio (20 dBi), receiver kelvin.
pub const BASE_UHF: (f64, f64, f64) = (100.0, 100.0, 150.0);

/// The dish of the base: watts, diameter in metres, receiver kelvin.
pub const BASE_DISH: (f64, f64, f64) = (2_000.0, 35.0, 20.0);

/// Signal to noise power ratio under which speech is lost: 10 dB.
pub const SNR_LOST: f64 = 10.0;

/// Signal to noise power ratio over which no static is heard: 30 dB.
pub const SNR_CLEAN: f64 = 1_000.0;

/// Height of an antenna over the ground it stands on, in metres: the whip of a suit, about the
/// height of a helmet. The mast of the base is [`MAST`].
pub const ANTENNA: f64 = 2.0;

/// Height of the antenna mast of the base over its ground, in metres.
pub const MAST: f64 = 15.0;
