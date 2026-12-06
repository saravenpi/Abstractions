//! Tuning of the voices of the other players: how many play at once, how much is buffered, the
//! band and the noises of the radio, and how a voice crosses helmets.

/// Voices heard at once. A further speaker waits for a line to free.
pub const LINES: usize = 6;

/// Samples a line holds: a power of two, 0.68 s of speech at 48 kHz.
pub const RING: usize = 1 << 15;

/// Seconds of speech a line gathers before it plays, against the jitter of the network and of
/// the frames.
pub const PREBUFFER: f32 = 0.08;

/// Seconds of speech a line may hold before it drops the oldest down to [`PREBUFFER`], so a
/// voice never drifts late.
pub const LAG_MAX: f32 = 0.35;

/// Seconds a playing line may go without a sample before its speaker counts as done.
pub const HANG: f32 = 0.2;

/// Corners in hertz of the band of a radio voice: a telephone band.
pub const BAND: (f32, f32) = (300.0, 3_400.0);

/// Resonance of each edge of that band: flat, no peak.
pub const BAND_Q: f32 = 0.707;

/// Compressor of the radio: the level in full scale it starts at, its ratio, its attack and
/// release in seconds, and the gain that makes up for it.
pub const SQUEEZE: (f32, f32, f32, f32, f32) = (0.08, 4.0, 0.004, 0.1, 2.5);

/// Seconds of the click of the squelch, and its level.
pub const CLICK: (f32, f32) = (0.015, 0.5);

/// Seconds of the hiss as the squelch opens, and its level.
pub const HISS_OPEN: (f32, f32) = (0.12, 0.12);

/// Seconds of the hiss as the squelch closes, and its level.
pub const HISS_CLOSE: (f32, f32) = (0.3, 0.2);

/// Static on the radio: the distance in metres where it starts, the one where it is whole, and
/// its whole level in full scale. Between them it grows with the logarithm of the distance. It is
/// whole at the reach of the radio of a suit, sixty light-seconds.
pub const STATIC: (f64, f64, f32) = (1.0e3, 1.8e10, 0.3);

/// Corner in hertz of a voice carried by touching helmets or a shared hull: dull and bony.
pub const CONTACT_HZ: f32 = 450.0;

/// Corner in hertz of the shelf over which a voice is coloured by the speed of sound of the air.
pub const TIMBRE_HZ: f32 = 2_500.0;

/// Share of the highs over the shelf a voice keeps, at its lowest and at its highest: the share is
/// the speed of sound of the air over that of home, so slow air dulls a voice and fast air
/// brightens it.
pub const TIMBRE_KEEP: (f32, f32) = (0.7, 1.3);

/// Seconds the gains of a moving voice take to follow it.
pub const FOLLOW: f32 = 0.05;

/// Level of the voices in the mix.
pub const LEVEL: f32 = 1.0;

/// Sample rate of speech on the wire and in the lines, in hertz: the rate of the mixer.
pub const SPEECH_RATE: u32 = 48_000;

/// Samples of one packet of speech: 20 milliseconds.
pub const FRAME: usize = 960;

/// Bits per second of the speech the encoder aims at.
pub const BITRATE: i32 = 20_000;

/// Share of packets in percent the encoder expects to be lost, which it guards against.
pub const LOSS: i32 = 10;

/// Level in full scale, as the mean square root of a packet, over which an open microphone sends,
/// and the seconds it keeps sending after the voice falls under it.
pub const GATE: (f32, f32) = (0.02, 0.4);

/// Milliseconds the microphone thread sleeps between two reads of what was captured.
pub const POLL_MS: u64 = 10;

/// Packets of speech that may wait for the game. Further ones are dropped.
pub const PACKETS: usize = 64;
