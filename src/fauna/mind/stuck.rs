//! Getting unstuck: an animal that has a goal and did not move over a short window goes aside, then to
//! the other side, then back, and at last gives the goal up for a while. Nothing pushes against an
//! obstacle for ever.

use bevy::math::Vec2;

use super::tune::{DETOUR, FREE, GIVE_UP, LEAST, PROGRESS, TRIES, WINDOW};

/// What an animal remembers of its progress.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stuck {
    /// Where it stood when the window began, `(x, z)` in its frame.
    pub from: Vec2,
    /// Seconds into the window.
    pub clock: f32,
    /// Times in a row it got stuck.
    pub tries: u8,
    /// Windows in a row it moved freely.
    pub free: u8,
    /// Seconds of detour left.
    pub detour: f32,
    /// Seconds left of the rest of an animal that gave its goal up.
    pub rest: f32,
}

impl Stuck {
    /// Starts the window again at `at`, for an animal that has no goal now.
    pub fn idle(&mut self, at: Vec2) {
        (self.from, self.clock) = (at, 0.0);
    }

    /// Returns true while the animal rests from a goal it gave up.
    pub fn resting(&self) -> bool {
        self.rest > 0.0
    }

    /// Gives the goal up for [`GIVE_UP`] seconds.
    pub fn give_up(&mut self) {
        (self.tries, self.detour, self.rest) = (0, 0.0, GIVE_UP);
    }

    /// Counts one more time stuck: a detour, or the goal given up after [`TRIES`] of them.
    fn fail(&mut self) {
        self.free = 0;
        self.tries += 1;
        if self.tries > TRIES {
            self.give_up();
        } else {
            self.detour = DETOUR;
        }
    }

    /// Steps the watch of an animal at `at` whose goal asks `speed` metres per second, by `dt` seconds,
    /// and returns true when it just found itself stuck: at the end of a [`WINDOW`] over which it moved
    /// less than [`PROGRESS`] of what it was asked, or [`LEAST`].
    pub fn watch(&mut self, at: Vec2, speed: f32, dt: f32) -> bool {
        if self.resting() {
            self.rest -= dt;
            self.idle(at);
            return false;
        }
        self.detour = (self.detour - dt).max(0.0);
        self.clock += dt;
        if self.clock < WINDOW {
            return false;
        }
        let stuck = at.distance(self.from) < (PROGRESS * speed * WINDOW).max(LEAST);
        if stuck {
            self.fail();
        } else {
            self.free = self.free.saturating_add(1);
        }
        if self.free >= FREE {
            self.tries = 0;
        }
        self.idle(at);
        stuck
    }

    /// Returns the unit way an animal that wishes to go the unit way `wish` tries now, `side` being the
    /// side it tries first, 1 or -1: its wish, aside and a little back on a first detour, the other side
    /// on a second, straight back on a third; nothing while it rests.
    pub fn bend(&self, wish: Vec2, side: f32) -> Option<Vec2> {
        if self.resting() {
            return None;
        }
        if self.detour <= 0.0 {
            return Some(wish);
        }
        let aside = wish.perp() * side;
        let way = match self.tries {
            1 => aside - 0.3 * wish,
            2 => -aside - 0.3 * wish,
            _ => -wish,
        };
        Some(way.normalize_or(wish))
    }
}
