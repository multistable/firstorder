// SPDX-License-Identifier: Apache-2.0
//! The published language: the shapes that leave the program, and the schemas by which other languages read them.
//!
//! The types here are the source. The files that [`generated`] lists are written from them, and every other language's types are written from those files. This crate imports nothing of the workspace, so that whatever speaks the language needs nothing else of the program.

pub mod access;
pub mod board;
mod cases;
mod description;
mod envelope;
pub mod flow;
mod generated;
mod map;
mod next;
mod open;
pub mod policy;
mod refusal;
mod sample;
mod time;

/// The log's shapes: an entry, one line of the log, and the one sum of its events, each case the payload of the context that states it. The module stands above the contexts' modules: it reads the board's and the flow's, and none of them reads it. Its files stand in `src/log/`, and it has no file of its own, since this folder holds as many files as a folder may.
pub mod log {
    mod entry;
    mod event;

    pub use entry::Entry;
    pub use event::Event;
}

pub use cases::{CaseAnswer, CaseAnswers, Outcome, Raised};
pub use description::Description;
pub use envelope::{Answered, Envelope, Refused};
pub use generated::{Generated, generated};
pub use map::{Context, Layer, Row};
pub use next::{NextAction, Param, Scalar};
pub use open::{Grows, Open};
pub use refusal::{Class, Code, Refusal};
pub use sample::Sample;
pub use time::Time;
