//! Voice: the speech of a player, one Opus packet of [`VOICE_FRAME`] seconds per record.
//!
//! A voice record is a [`super::Record`] of kind [`super::Kind::Voice`]. Its head says who speaks,
//! the frame their robot stands in and, by the [`RADIO`] bit, whether they speak on the suit radio
//! or through the air. Its body is a packet number, then the Opus bytes. The server reads only the
//! head to choose who may hear it, copies the record at once and keeps nothing. Each player may
//! send [`SAID_PER_SECOND`] bytes of voice and receive [`HEARD_PER_SECOND`].

/// Bit of [`super::Head::flags`] set on a voice record sent on the suit radio, not through the air.
pub const RADIO: u8 = 2;

/// Seconds of speech one voice record carries.
pub const VOICE_FRAME: f64 = 0.02;

/// Most bytes of the Opus packet of one voice record.
pub const OPUS_MAX: usize = 120;

/// Most bytes of a voice body: the packet number, then the Opus packet.
pub const VOICE_BODY_MAX: usize = 2 + OPUS_MAX;

/// Bytes per second of voice one player may send, whole records counted: fifty records of 100
/// bytes, a voice at 20 kbit/s with its heads, and a fifth more.
pub const SAID_PER_SECOND: f64 = 6_000.0;

/// Bytes of voice a player may send at once over [`SAID_PER_SECOND`]: half a second of speech.
pub const SAID_BURST: f64 = 3_000.0;

/// Bytes per second of voice one player may receive: four voices speaking at once.
pub const HEARD_PER_SECOND: f64 = 4.0 * SAID_PER_SECOND;

/// Bytes of voice a player may receive at once over [`HEARD_PER_SECOND`].
pub const HEARD_BURST: f64 = 4.0 * SAID_BURST;

/// Adds the body of voice packet number `seq` holding the Opus bytes `opus` to `out`.
pub fn encode_voice(seq: u16, opus: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(&seq.to_le_bytes());
    out.extend_from_slice(opus);
}

/// Returns the packet number and the Opus bytes of a voice body, or nothing when it holds no
/// packet or one longer than [`OPUS_MAX`].
pub fn decode_voice(body: &[u8]) -> Option<(u16, &[u8])> {
    let (seq, opus) = body.split_first_chunk::<2>()?;
    let fits = !opus.is_empty() && opus.len() <= OPUS_MAX;
    fits.then_some((u16::from_le_bytes(*seq), opus))
}
