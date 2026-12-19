// SPDX-License-Identifier: Apache-2.0
//! The policy: an install's rules as data, which a person writes by hand in TOML and every context reads. A type here is one file of it.
//!
//! A key that no type here knows refuses the whole file, so that a misspelt key never passes as no rule. A key that a file may leave out says what its absence means; any other is required. The policy enters the program and never leaves it, so no schema is written of it.

mod boards;
mod people;
mod tags;

pub use boards::{Board, Boards, Column, Prefix, Type};
pub use people::{Email, Identity, People, Person, Reminders, Weekday, Working};
pub use tags::{
    Acceptance, ActorName, GroupName, Hold, Requirement, Route, Runner, Scope, Setter, Stops, Tag,
    TagType, Tags,
};
