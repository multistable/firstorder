// SPDX-License-Identifier: Apache-2.0
//! Access's store, as a port, of one organisation: its actors, each person by their address and the platform by none, its tokens of ours, each by its hash alone, and its grants, each by its id, live or revoked, written in a unit of the board's store; the organisation and its members, made in a unit bound to none; and what an organisation is made from.
//!
//! A database meets [`Store`] in an `infrastructure`; the application above calls it, and a check, which needs a member's grants alone, names [`Grants`]. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.

mod failure;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use failure::Failure;
pub use store::{
    Found, FoundGrant, Grants, NOT_ITS_ORGANISATIONS, NewOrganisation, Organisation, Store,
};
