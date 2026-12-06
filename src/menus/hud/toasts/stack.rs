//! The toasts on screen and the ones that wait: at most `VISIBLE` show, oldest first, the rest
//! queue behind them. A repeat joins the toast it repeats. While the HUD is hidden behind a menu
//! nothing enters and nothing ages on screen; what waits too long is dropped unseen.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::gain::merged;
use super::time::{keeps, leaving, life, rank};
use super::tune::{QUEUE, VISIBLE};
use crate::ui::{Toast, Weight, motion};

/// One toast of the stack.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// What it says.
    pub toast: Toast,
    /// Seconds it has been on screen, or has waited while it queues.
    pub age: f32,
    /// A number that changes whenever its words do, so the view rewrites them only then.
    pub stamp: u32,
}

/// The toasts on screen and the ones that wait.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct Stack {
    /// The toasts on screen, oldest first.
    shown: Vec<Entry>,
    /// The toasts that wait, oldest first.
    queue: VecDeque<Entry>,
    /// The stamp given last.
    stamps: u32,
}

/// Returns the heavier of the weight heard so far and `weight`.
fn heavier(heard: Option<Weight>, weight: Weight) -> Weight {
    match heard {
        Some(heard) if rank(heard) >= rank(weight) => heard,
        _ => weight,
    }
}

impl Stack {
    /// Returns the toasts on screen, oldest first.
    pub fn shown(&self) -> &[Entry] {
        &self.shown
    }

    /// Returns how many toasts wait.
    #[cfg(test)]
    pub fn waiting(&self) -> usize {
        self.queue.len()
    }

    /// Returns whether there is nothing to show and nothing waiting.
    pub fn idle(&self) -> bool {
        self.shown.is_empty() && self.queue.is_empty()
    }

    /// Drops every toast, shown or waiting. The stamps keep counting, so the view rewrites the
    /// words of the next toast.
    pub fn drop_all(&mut self) {
        self.shown.clear();
        self.queue.clear();
    }

    /// Makes room in a full queue for a toast of `weight`: drops the lightest waiting toast, the
    /// oldest of them. Returns false when every waiting toast is heavier, so the new one is the
    /// one dropped.
    fn room(&mut self, weight: Weight) -> bool {
        if self.queue.len() < QUEUE {
            return true;
        }
        let waiting = self.queue.iter().enumerate();
        let lightest = waiting.min_by_key(|(_, entry)| rank(entry.toast.weight));
        let at = lightest
            .and_then(|(at, entry)| (rank(entry.toast.weight) <= rank(weight)).then_some(at));
        if let Some(at) = at {
            self.queue.remove(at);
        }
        at.is_some()
    }

    /// Takes a new toast: it joins the toast it repeats, on screen and not yet leaving or waiting,
    /// which then holds again; otherwise it waits its turn.
    pub fn push(&mut self, toast: Toast) {
        self.stamps = self.stamps.wrapping_add(1).max(1);
        let stamp = self.stamps;
        let live = self
            .shown
            .iter_mut()
            .filter(|entry| !leaving(entry.age, entry.toast.weight));
        for entry in live.chain(self.queue.iter_mut()) {
            if let Some(both) = merged(&entry.toast, &toast) {
                entry.toast = both;
                entry.stamp = stamp;
                entry.age = entry.age.min(motion::TOAST_IN);
                return;
            }
        }
        if self.room(toast.weight) {
            let age = 0.0;
            self.queue.push_back(Entry { toast, age, stamp });
        }
    }

    /// Moves the stack `dt` seconds on. Waiting toasts always age. While `open`, the HUD showing,
    /// the toasts on screen age and leave, and waiting ones that are not stale take the free
    /// places. Returns the heaviest weight that entered, for its sound.
    pub fn tick(&mut self, dt: f32, open: bool) -> Option<Weight> {
        self.queue.iter_mut().for_each(|entry| entry.age += dt);
        if !open {
            return None;
        }
        self.shown.iter_mut().for_each(|entry| entry.age += dt);
        self.shown
            .retain(|entry| entry.age < life(entry.toast.weight));
        let mut entered = None;
        while self.shown.len() < VISIBLE {
            let Some(next) = self.queue.pop_front() else {
                break;
            };
            if next.age <= keeps(next.toast.weight) {
                entered = Some(heavier(entered, next.toast.weight));
                self.shown.push(Entry { age: 0.0, ..next });
            }
        }
        entered
    }
}
