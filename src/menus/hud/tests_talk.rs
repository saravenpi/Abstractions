//! Tests of the rows of who is talking: a voice heard now, a message on its way, one that plays
//! late, and one cut short.

use super::talk::{label, span};
use crate::net::Talker;
use crate::sim::PlayerId;

/// Returns a talker on the radio waiting `wait` seconds, `late` seconds late.
fn talker(wait: f64, late: f64, lost: bool) -> Talker {
    Talker {
        player: PlayerId(3),
        radio: true,
        wait,
        late,
        lost,
    }
}

/// Spans read in seconds, minutes and hours.
#[test]
fn spans_read_as_words() {
    assert_eq!(span(44.6), "45 s");
    assert_eq!(span(252.0), "4 min 12 s");
    assert_eq!(span(7_500.0), "2 h 5 min");
    assert_eq!(span(-3.0), "0 s");
}

/// A voice heard now is its name; a message says when it comes or when it was sent, and what of
/// it was lost.
#[test]
fn a_row_says_when_a_message_comes() {
    assert_eq!(label("Ada", &talker(0.0, 0.01, false)), "Ada");
    assert_eq!(
        label("Ada", &talker(190.0, 0.0, false)),
        "Ada, message in 3 min 10 s"
    );
    assert_eq!(
        label("Ada", &talker(0.0, 499.0, true)),
        "Ada, sent 8 min 19 s ago, part lost"
    );
}
