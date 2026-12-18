// SPDX-License-Identifier: Apache-2.0
//! The published language: the shapes that leave the program, and the schemas by which other languages read them.
//!
//! The types here are the source. The files that [`generated`] lists are written from them, and every other language's types are written from those files. This crate imports nothing of the workspace, so that whatever speaks the language needs nothing else of the program.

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

pub use cases::{CaseAnswer, CasesEnded, CasesLine, Ending, Outcome, Raised};
pub use context::Context;
pub use description::Description;
pub use envelope::{Answered, Envelope, Refused};
pub use generated::{Generated, generated};
pub use layer::Layer;
pub use next::{NextAction, Param, Scalar};
pub use refusal::{Code, Refusal};
pub use row::Row;
