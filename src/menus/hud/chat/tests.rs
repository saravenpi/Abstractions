//! Tests of the chat: the pure rules of the field, the lines and the refusal, the chat inside a
//! headless app, and in a development build the commands.

#[cfg(feature = "dev")]
mod commands;
#[cfg(feature = "dev")]
mod filter;
mod keys;
mod pure;
mod rig;
