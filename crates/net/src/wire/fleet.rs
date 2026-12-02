//! Shared ship messages: who sits in which seat of which player's ship, and requests to board
//! or leave it.

use serde::{Deserialize, Serialize};

use crate::log::PlayerId;

/// One of the two seats of a ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Seat {
    /// The front seat: its player flies the ship and sends its state.
    #[default]
    Pilot,
    /// The rear seat: its player rides along and gives the ship no input.
    Passenger,
}

/// One taken seat of a ship and the player who sits in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipPilot {
    /// Player id that owns the ship.
    pub ship: PlayerId,
    /// Player id that sits in the seat, pilot or passenger.
    pub pilot: PlayerId,
    /// The seat the player sits in.
    pub seat: Seat,
}

/// What a player asks the server when boarding or leaving a ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShipAct {
    /// Requests a seat of `PlayerId`'s ship: the pilot seat when it is free, else the passenger
    /// seat. A passenger who asks again moves to the pilot seat once it is free.
    Board(PlayerId),
    /// Releases the seat the player holds in `PlayerId`'s ship.
    Leave(PlayerId),
}

/// What the server tells players about ship seats and authority.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShipEvent {
    /// Every taken seat in the room when joining.
    World(Vec<ShipPilot>),
    /// A player took a seat of a ship. The pilot seat comes with the controls.
    Boarded {
        /// Ship owner id.
        ship: PlayerId,
        /// Player id that took the seat.
        pilot: PlayerId,
        /// The seat taken.
        seat: Seat,
    },
    /// A player left a seat of a ship.
    Left {
        /// Ship owner id.
        ship: PlayerId,
        /// Player id that left the seat.
        pilot: PlayerId,
        /// The seat left.
        seat: Seat,
    },
    /// Boarding a ship was refused because both of its seats are taken.
    Denied(PlayerId),
    /// A disconnected owner's unoccupied ship left the session.
    Gone(PlayerId),
}
