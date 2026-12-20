// SPDX-License-Identifier: Apache-2.0
//! The published language: the shapes that leave the program, and the schemas by which other languages read them.
//!
//! The types here are the source. The files that [`generated`] lists are written from them, and every other language's types are written from those files. This crate imports nothing of the workspace, so that whatever speaks the language needs nothing else of the program.

pub mod access;
pub mod board;
mod cases;
mod description;
mod envelope;
mod generated;
pub mod landing;
mod map;
mod next;
mod open;
pub mod policy;
mod refusal;
mod sample;
mod time;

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
