//! Shading that depends on how far the camera is. The ground shader does it all, in `relit` of
//! `daylight.wesl`: it fades the shadows out over the last fifth of the last shadow cascade and
//! the occlusion out with the distance, so no line shows where the shadow maps end and no halo
//! shows at the seams of far chunks. The tests here redo it on the CPU.
//!
//! The camera passes never change while the camera lives: see `camera::give_passes`.

mod tune;

mod tests;
