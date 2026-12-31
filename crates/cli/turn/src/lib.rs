// SPDX-License-Identifier: Apache-2.0
//! The scripted turn: a script that the program carries plays a turn in its host's place, reports it and ends it, and no agent runs.
//!
//! [`run`] is the role [`SCRIPTED`] of the built program, which a pool's launcher starts for an attempt: it reads the files that the launcher left, plays the attempt's turn by a [`Script`], and returns the status to exit with. [`play`] is the turn itself, whatever stands [`Outside`] it.

mod calls;
mod given;
mod machine;
mod outside;
mod play;
mod script;

pub use given::Given;
pub use machine::{Machine, SCRIPTED, run};
pub use outside::{Moment, Outside, Waited};
pub use play::play;
pub use script::{SENTENCE, Script, Step};
