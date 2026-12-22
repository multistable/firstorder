// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, last, after any sayings, and with the status to exit with.
//!
//! The commands are `describe`, `dev cases`, `dev read`, `policy check` and `serve`. A line that is not a command is answered too: the refusal says what to run instead.

mod answers;
mod cases;
mod commands;
mod policy;
mod read;
mod serve;
mod shell;

pub use answers::{Program, run, takes};
pub use cases::{Ruled, Rules};
pub use commands::{COMMANDS, Command, Effect};
pub use policy::Judgements;
pub use read::{FORGE_TOKEN_VARIABLE, Forge, Unasked};
pub use serve::{DATABASE_VARIABLE, Reading, Serve, Serving, Unserved};
