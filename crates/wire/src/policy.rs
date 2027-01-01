// SPDX-License-Identifier: Apache-2.0
//! The policy: an organisation's rules as data, which a person writes by hand in TOML and every context reads. [`Boards`], [`People`], [`Tags`], [`Repositories`], [`Limits`], [`SettingsSpec`](crate::object::SettingsSpec) and [`Kinds`] are each one file of it, and [`Policy`] is the whole, as [`Policy::read`] reads it from the files' texts.
//!
//! A key that no type here knows refuses the whole file, so that a misspelt key never passes as no rule. A key that a file may leave out says what its absence means; any other is required. The policy leaves the program as the objects of [`object`](crate::object), whose schemas are written, and whole, as its number and each file's text, [`PolicyWhole`]; no schema is written of a file. A write of those objects is told in the log by [`PolicyChanged`].
//!
//! What is wrong with a policy is said [`Problem`](crate::Problem) by problem, each in its file, in the refusal `bad_policy`, as [`refusal`] makes it. What `policy check` answers of one that holds, [`Checked`], is published.

mod boards;
mod changed;
mod checked;
mod default;
mod dollars;
mod files;
mod kinds;
mod limits;
mod people;
mod problems;
mod repositories;
mod settings;
mod shown;
mod tags;

pub use boards::{Board, BoardEntry, BoardName, Boards, Column, Type, default_board};
pub use changed::{ChangedObject, PolicyChanged};
pub use checked::{Checked, Disagreeing, Over};
pub use default::{PAUSED, QUARANTINED, default_policy};
pub use files::{Policy, PolicyFile};
pub use kinds::Kinds;
pub use limits::{LeastToStart, Limits, TurnLimits};
pub use people::{Email, Identity, People, Person};
pub use problems::refusal;
pub use repositories::{Merge, Repositories, RepositoryEntry};
pub use settings::{Settings, Weekday, WorkingDays};
pub use shown::PolicyWhole;
pub use tags::{
    Acceptance, ActorName, GroupName, Hold, Requirement, Route, Runner, Scope, Setter, Stops, Tag,
    TagType, Tags,
};
