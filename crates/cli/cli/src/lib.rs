// SPDX-License-Identifier: Apache-2.0
//! The commands. Each line of words is answered with one line of JSON, the envelope of the published language, and with the status to exit with.
//!
//! There is one command today, `describe`. A line that is not a command is answered too: the refusal says what to run instead.

mod answers;
mod commands;

pub use answers::run;
pub use commands::{COMMANDS, Command, Effect};
