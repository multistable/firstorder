// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.
//!
//! The commands are those of [`COMMANDS`], each one entry of the list and one leaf's file. A line that is not a command is answered too: the refusal says what to run instead.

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
mod words;

pub use answers::{Program, run, takes};
pub use card::Keys;
pub use cases::{Ruled, Rules};
pub use commands::{COMMANDS, Command, Effect};
pub use database::{DATABASE_VARIABLE, Database, Reading};
pub use doctor::DoctorReplay;
pub use policy::Judgements;
pub use read::{DevRead, FORGE_TOKEN_VARIABLE};
pub use refused::Refused;
pub use serve::{Serve, Serving};
