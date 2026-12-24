// SPDX-License-Identifier: Apache-2.0
//! Access's store, as a port: the actors, each person by their address and the platform by none, and the tokens of ours, each by its hash alone, written in a unit of the board's store; the organisations and their members, written in a unit of its own; and what an organisation is made from.
//!
//! A database meets [`Store`] in an `infrastructure`; the application above calls it. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.

mod failure;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use failure::Failure;
pub use store::{Found, NewOrganisation, Organisation, Store};
