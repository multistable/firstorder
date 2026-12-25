// SPDX-License-Identifier: Apache-2.0
//! The policy: an install's rules as data, which a person writes by hand in TOML and every context reads. [`Boards`], [`People`], [`Tags`] and [`Repositories`] are each one file of it, and [`Policy`] is the whole, as [`Policy::read`] reads it from the files' texts.
//!
//! A key that no type here knows refuses the whole file, so that a misspelt key never passes as no rule. A key that a file may leave out says what its absence means; any other is required. The policy enters the program and never leaves it, so no schema is written of it.
//!
//! What is wrong with a policy is said [`Problem`] by problem, each in its file, in the refusal `bad_policy`, as [`refusal`] makes it. What `policy check` answers of one that holds, [`Checked`], is published.

mod boards;
mod checked;
mod default;
mod files;
mod people;
mod problems;
mod repositories;
mod tags;

pub use boards::{Board, Boards, Column, Type};
pub use checked::{Checked, Disagreeing, Over};
pub use default::{PAUSED, default_policy};
pub use files::{Policy, PolicyFile};
pub use people::{Email, Identity, People, Person, Reminders, Weekday, Working};
pub use problems::refusal;
// The crate's one problem and its location, named here as well for the command line, which names them here.
pub use crate::{Location, Problem};
pub use repositories::{Merge, Repositories, Repository};
pub use tags::{
    Acceptance, ActorName, GroupName, Hold, Requirement, Route, Runner, Scope, Setter, Stops, Tag,
    TagType, Tags,
};
