//! Procedural motion on rigid parts: springs, gaits, feet, limb solvers and chains.
//!
//! Pure: plain data and `bevy::math`, no ECS, but for [`footfall`], which tells the feet that landed.
//! The runtime keeps one [`Motion`] per individual, steps it with a [`Drive`] and the ground height, and
//! copies [`Motion::pose`] onto the parts.

pub mod beat;
pub mod bounce;
pub mod brace;
mod carry;
pub mod chain;
pub mod clear;
pub mod curve;
pub mod dead;
pub mod feet;
pub mod footfall;
pub mod frame;
pub mod gait;
pub mod idle;
pub mod ik;
pub mod jolt;
pub mod keep;
pub mod lag;
pub mod lane;
pub mod look;
pub mod plans;
pub mod pose;
pub mod rest;
pub mod rig;
pub mod roar;
pub mod root;
pub mod seen;
pub mod settle;
pub mod song;
pub mod spring;
pub mod stance;
pub mod strand;
pub mod tread;
pub mod tune;
pub mod turn;
pub mod walk;
pub mod wheel;

pub use footfall::Footfall;
pub use pose::Placed;
pub use rig::{Detail, Drive, Motion};
pub use song::Song;

#[cfg(test)]
pub(crate) mod fixtures;
#[cfg(test)]
pub(crate) mod fixtures_legs;
#[cfg(test)]
mod fixtures_life;
#[cfg(test)]
pub(crate) mod fixtures_soft;
#[cfg(test)]
mod tests_bodies;
#[cfg(test)]
mod tests_bounce;
#[cfg(test)]
mod tests_carcass;
#[cfg(test)]
mod tests_chain;
#[cfg(test)]
mod tests_circle;
#[cfg(test)]
mod tests_cost;
#[cfg(test)]
mod tests_cross;
#[cfg(test)]
mod tests_curve;
#[cfg(test)]
mod tests_flee;
#[cfg(test)]
mod tests_gait;
#[cfg(test)]
mod tests_ground;
#[cfg(test)]
mod tests_heavy;
#[cfg(test)]
mod tests_hill;
#[cfg(test)]
mod tests_idle;
#[cfg(test)]
mod tests_ik;
#[cfg(test)]
mod tests_insect;
#[cfg(test)]
mod tests_joined;
#[cfg(test)]
mod tests_ledge;
#[cfg(test)]
mod tests_legs;
#[cfg(test)]
mod tests_plans;
#[cfg(test)]
mod tests_pursuit;
#[cfg(test)]
mod tests_roll;
#[cfg(test)]
mod tests_roll_turn;
#[cfg(test)]
mod tests_size;
#[cfg(test)]
mod tests_song;
#[cfg(test)]
mod tests_spring;
#[cfg(test)]
mod tests_walk;
#[cfg(test)]
mod tests_wall;
