//! Voice relay: a voice record is copied at once to the players who could hear it, never kept.
//!
//! Through the air only a player whose robot is on or around the same body, or in the same star
//! frame, can hear it; on the radio every player around the same star. The game of the listener
//! then decides what reaches the ears. Each speaker and each listener has a budget of bytes per
//! second, a bucket refilled with time: a record over it is dropped.

use super::Room;
use super::seat::Seat;
use crate::host::Outbox;
use crate::log::PlayerId;
use crate::wire::voice::{HEARD_BURST, HEARD_PER_SECOND, SAID_BURST, SAID_PER_SECOND};
use crate::wire::{Frame, Head, Kind, RADIO, Record, VOICE_BODY_MAX, push};

/// A budget of bytes refilled at a steady rate up to a ceiling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bucket {
    /// Bytes that may go now.
    level: f64,
    /// Network time of the last refill, in seconds.
    at: f64,
}

impl Bucket {
    /// A full bucket of `burst` bytes, refilled from `now`.
    pub(super) fn full(burst: f64, now: f64) -> Self {
        Self {
            level: burst,
            at: now,
        }
    }

    /// Refills the bucket at `rate` bytes per second up to `burst` since the last call, then takes
    /// `bytes` from it and returns true, or returns false and takes nothing when too few are left.
    pub(super) fn take(&mut self, bytes: usize, now: f64, (rate, burst): (f64, f64)) -> bool {
        let gained = (now - self.at).max(0.0) * rate;
        self.level = (self.level + gained).min(burst);
        self.at = self.at.max(now);
        let cost = bytes as f64;
        let fits = self.level >= cost;
        if fits {
            self.level -= cost;
        }
        fits
    }
}

/// The budgets of every seat and the record being copied.
#[derive(Debug)]
pub(super) struct Voices {
    /// What each seat may still send.
    said: Vec<Bucket>,
    /// What each seat may still receive.
    heard: Vec<Bucket>,
    /// The record as it goes out, reused.
    packet: Vec<u8>,
}

impl Voices {
    /// Returns full budgets for `cap` seats at network time `now`.
    pub(super) fn new(cap: usize, now: f64) -> Self {
        Self {
            said: vec![Bucket::full(SAID_BURST, now); cap],
            heard: vec![Bucket::full(HEARD_BURST, now); cap],
            packet: Vec::with_capacity(2 * VOICE_BODY_MAX),
        }
    }
}

/// Returns true when `a` and `b` share the air a voice crosses: the same body, on its surface or
/// around it, or the same star frame.
fn same_air(a: &Frame, b: &Frame) -> bool {
    let body = |frame: &Frame| match frame {
        Frame::Surface(body) | Frame::Around(body) => Some(*body),
        Frame::System(_) => None,
    };
    match (body(a), body(b)) {
        (Some(a), Some(b)) => a == b,
        (None, None) => a == b,
        _ => false,
    }
}

/// Returns the frame of the newest robot record of `seat`, if any came.
fn robot_frame(seat: &Seat) -> Option<Frame> {
    let robot = seat.recent[Kind::Robot.index()].newest();
    robot.map(|robot| robot.head.frame)
}

/// Returns true when the player in `seat` could hear a voice with `head`: around the same star,
/// and for a voice through the air with a robot in the same air, or no robot known yet.
pub(super) fn reaches(head: &Head, seat: &Seat) -> bool {
    if seat.star != Some(head.frame.star()) {
        return false;
    }
    head.flags & RADIO != 0 || robot_frame(seat).is_none_or(|robot| same_air(&robot, &head.frame))
}

impl Room {
    /// Copies the voice `record` of the player `player` in seat `slot` to every other player who
    /// could hear it, within the budget of the speaker and of each listener. The frame of the
    /// voice becomes that of the newest robot record of the speaker, once one came.
    pub(super) fn voice(
        &mut self,
        (slot, player): (usize, PlayerId),
        record: &Record<'_>,
        now: f64,
        out: &mut Outbox,
    ) {
        let valid = record.head.player == player && record.head.time.is_finite();
        if !valid || record.body.len() > VOICE_BODY_MAX {
            return;
        }
        let spoken = self.seats[slot].as_ref().and_then(robot_frame);
        let head = Head {
            player,
            frame: spoken.unwrap_or(record.head.frame),
            ..record.head
        };
        self.voices.packet.clear();
        push(&mut self.voices.packet, &Record { head, ..*record });
        let cost = self.voices.packet.len();
        if !self.voices.said[slot].take(cost, now, (SAID_PER_SECOND, SAID_BURST)) {
            return;
        }
        for (to, seat) in self.seats.iter().enumerate() {
            let Some(seat) = seat.as_ref().filter(|_| to != slot) else {
                continue;
            };
            let budget = (HEARD_PER_SECOND, HEARD_BURST);
            if reaches(&head, seat) && self.voices.heard[to].take(cost, now, budget) {
                out.datagram(seat.conn, &self.voices.packet);
            }
        }
    }
}
