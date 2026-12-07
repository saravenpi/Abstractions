//! Tests of the flow of a line: it gathers before it plays, rides out a short gap, and closes
//! after its speaker stops.

use super::flow::Flow;
use super::tune::{HANG, HISS_CLOSE};

/// Seconds of one step of the tests: a millisecond.
const DT: f32 = 0.001;

/// Returns `flow` after `steps` steps with nothing waiting.
fn starve(mut flow: Flow, steps: usize) -> Flow {
    for _ in 0..steps {
        flow = flow.next(0, 10, DT).0;
    }
    flow
}

/// A line waits until enough speech gathered, then reads one sample a step.
#[test]
fn a_line_gathers_then_plays() {
    assert_eq!(Flow::Idle.next(9, 10, DT), (Flow::Idle, false));
    let (open, read) = Flow::Idle.next(10, 10, DT);
    assert!(read && matches!(open, Flow::Open { .. }));
    assert_eq!(open.squelch().0, super::tune::CLICK.1);
    assert!(open.next(1, 10, DT).1);
}

/// A gap shorter than the hang keeps the line open; a longer one closes it, its squelch tail
/// plays, then it is idle.
#[test]
fn a_line_closes_after_its_speaker_stops() {
    let open = Flow::Idle.next(10, 10, DT).0;
    let short = starve(open, (0.5 * HANG / DT) as usize);
    assert!(matches!(short, Flow::Open { .. }));
    let done = starve(open, (HANG / DT) as usize + 2);
    assert!(matches!(done, Flow::Closing { .. }));
    assert!(done.squelch().1 > 0.0);
    assert_eq!(starve(done, (HISS_CLOSE.0 / DT) as usize + 2), Flow::Idle);
    assert_eq!(Flow::Idle.squelch(), (0.0, 0.0));
}

/// A speaker who starts again while the squelch closes opens the line again.
#[test]
fn speech_reopens_a_closing_line() {
    let closing = Flow::Closing { age: 0.01 };
    let (open, read) = closing.next(10, 10, DT);
    assert!(read && matches!(open, Flow::Open { age, .. } if age == 0.0));
}
