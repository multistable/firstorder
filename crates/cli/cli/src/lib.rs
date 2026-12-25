// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.
//!
//! The commands are those of [`COMMANDS`], each one entry of the list and one leaf's file. A line of no word, or of a group's words, is answered with the groups and commands that it holds, the lowest level first; another line that is not a command is answered too: the refusal says what to run instead. Under the feature `testing`, `testing` holds the values that stand in for the program's parts, each written once, and the program made of them, which the command line's own tests and its unit tests run the commands with.

mod answers;
mod card;
mod cases;
mod commands;
mod database;
mod describe;
mod doctor;
mod policy;
mod read;
mod refused;
mod serve;
mod shell;
#[cfg(feature = "testing")]
pub mod testing;
mod words;

pub use answers::{LOG_VARIABLE, Program, run, takes};
pub use card::Keys;
pub use cases::{Ruled, Rules};
pub use commands::{COMMANDS, Command, DOCTOR_REPLAY, Effect, SERVE};
pub use database::{AddressRead, Addresses, DATABASE_VARIABLE};
pub use doctor::DoctorReplay;
pub use policy::Judgements;
pub use read::{DevRead, FORGE_TOKEN_VARIABLE};
pub use refused::Refused;
pub use serve::{Serve, Serving};
