// SPDX-License-Identifier: Apache-2.0
//! The published language: the shapes that leave the program, and the schemas by which other languages read them.
//!
//! The types here are the source. The files that [`generated`] lists are written from them, and every other language's types are written from those files. This crate imports nothing of the workspace, so that whatever speaks the language needs nothing else of the program.

pub mod board;
mod cases;
mod context;
mod description;
mod envelope;
mod generated;
mod layer;
mod next;
mod open;
mod refusal;
mod row;
mod sample;
mod time;

pub use cases::{CaseAnswer, CaseAnswers, Outcome, Raised};
pub use context::Context;
pub use description::Description;
pub use envelope::{Answered, Envelope, Refused};
pub use generated::{Generated, generated};
pub use layer::Layer;
pub use next::{NextAction, Param, Scalar};
pub use open::{Grows, Open};
pub use refusal::{Class, Code, Refusal};
pub use row::Row;
pub use sample::Sample;
pub use time::Time;
