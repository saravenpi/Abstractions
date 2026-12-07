//! A ring of samples between one thread that writes and one that reads: atomics only, no lock,
//! no allocation once made.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// Samples in order, written by one thread and read by another.
#[derive(Debug)]
pub struct Ring {
    /// Bits of each `f32` sample.
    cells: Box<[AtomicU32]>,
    /// Samples written so far.
    head: AtomicUsize,
    /// Samples read so far.
    tail: AtomicUsize,
}

impl Ring {
    /// Returns an empty ring of `size` samples, rounded up to a power of two.
    pub fn new(size: usize) -> Self {
        let size = size.max(2).next_power_of_two();
        Self {
            cells: (0..size).map(|_| AtomicU32::new(0)).collect(),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    /// Returns the samples waiting to be read.
    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        head.wrapping_sub(self.tail.load(Ordering::Acquire))
    }

    /// Writes as many of `samples` as there is room for and returns how many. Only one thread
    /// may write.
    pub fn push(&self, samples: &[f32]) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let room = self.cells.len() - head.wrapping_sub(self.tail.load(Ordering::Acquire));
        let taken = samples.len().min(room);
        let mask = self.cells.len() - 1;
        for (k, sample) in samples[..taken].iter().enumerate() {
            let at = head.wrapping_add(k) & mask;
            self.cells[at].store(sample.to_bits(), Ordering::Relaxed);
        }
        self.head.store(head.wrapping_add(taken), Ordering::Release);
        taken
    }

    /// Reads the oldest sample, or nothing when none waits. Only one thread may read.
    pub fn pop(&self) -> Option<f32> {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail == self.head.load(Ordering::Acquire) {
            return None;
        }
        let bits = self.cells[tail & (self.cells.len() - 1)].load(Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Some(f32::from_bits(bits))
    }

    /// Drops the oldest waiting samples until at most `keep` wait. Only the reading thread may
    /// call it.
    pub fn trim(&self, keep: usize) {
        let extra = self.len().saturating_sub(keep);
        let tail = self.tail.load(Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(extra), Ordering::Release);
    }
}
