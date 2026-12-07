//! Tests of the ring of samples: order, room, and trimming a late line.

use super::ring::Ring;

/// Samples come out in the order they went in, and a full ring takes no more.
#[test]
fn a_ring_keeps_order_and_room() {
    let ring = Ring::new(6);
    assert_eq!(ring.push(&[1.0, 2.0, 3.0]), 3);
    assert_eq!(ring.pop(), Some(1.0));
    assert_eq!(ring.push(&[4.0; 10]), 6);
    assert_eq!(ring.len(), 8);
    let out: Vec<f32> = std::iter::from_fn(|| ring.pop()).collect();
    assert_eq!(out[..3], [2.0, 3.0, 4.0]);
    assert_eq!(out.len(), 8);
    assert_eq!(ring.len(), 0);
}

/// Trimming keeps the newest samples only.
#[test]
fn trimming_keeps_the_newest() {
    let ring = Ring::new(16);
    ring.push(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    ring.trim(2);
    assert_eq!(ring.len(), 2);
    assert_eq!(ring.pop(), Some(4.0));
    ring.trim(5);
    assert_eq!(ring.pop(), Some(5.0));
    assert_eq!(ring.pop(), None);
}
