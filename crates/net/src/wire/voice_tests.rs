//! Tests of the voice body: protocol 12, the kind after the old ones, and a packet back as sent.

use super::voice::{OPUS_MAX, VOICE_BODY_MAX};
use super::{Kind, PROTOCOL, decode_voice, encode_voice};

/// Voice raised the protocol to 12 and its kind sits after the old ones, whose numbers stay.
#[test]
fn protocol_12_puts_the_voice_kind_last() {
    assert_eq!(PROTOCOL, 12);
    assert_eq!(Kind::Voice as u8, 5);
    assert_eq!(Kind::Fauna as u8, 4);
    assert_eq!(Kind::COUNT, 4);
}

/// A voice body gives back its number and its packet.
#[test]
fn a_voice_body_comes_back() {
    let mut body = Vec::new();
    encode_voice(513, &[9, 8, 7], &mut body);
    assert_eq!(body, [1, 2, 9, 8, 7]);
    assert_eq!(decode_voice(&body), Some((513, &[9, 8, 7][..])));
}

/// A body with no packet, or a packet over the limit, is refused.
#[test]
fn an_empty_or_long_voice_body_is_refused() {
    assert_eq!(decode_voice(&[1, 2]), None);
    assert_eq!(decode_voice(&[1]), None);
    let mut long = Vec::new();
    encode_voice(1, &[0; OPUS_MAX + 1], &mut long);
    assert!(long.len() > VOICE_BODY_MAX);
    assert_eq!(decode_voice(&long), None);
}
