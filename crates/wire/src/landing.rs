// SPDX-License-Identifier: Apache-2.0
//! Landing's shapes: a pull as the forge was read, and the names that it is written in.
//!
//! The forge is the service that holds the repositories and their pull requests. What it says of a pull is read into these types where landing reads it, so that nothing further in speaks the forge's own words. Each word is stated on landing's page, `docs/spec/landing.md`. No schema is written of them yet: no line of the log carries one, and the one answer that does is a `dev cases` answer, whose `ok` is the case's own words.

mod names;
mod read;

pub use names::{BranchName, Login, PullNumber, PullRef, RepositoryName, StatusName};
pub use read::{
    Account, Dismissal, NamedStatus, OpenPull, PullRead, Review, Rights, StatusState, Thread, Was,
};
