// SPDX-License-Identifier: Apache-2.0
//! Access's store, as a port, of one organisation: its actors, each person by their address and the platform by none, its tokens of ours, each by its hash alone, its grants, each by its id, live or revoked, and where the binding of each member stands, written in a unit of the board's store; the organisation and its members, made in a unit bound to none; and what an organisation is made from.
//!
//! A database meets [`Store`], and its part [`SignIns`], in an `infrastructure`; the application above calls them: a check, which needs a member's grants alone, names [`Grants`], and what signs a member in names [`SignIns`]. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.
//!
//! Beside the store stands a second port, [`Issuer`]: whom a cell trusts to say who a person is, asked where to send a person's browser, and for what an identity token says. An `infrastructure` meets it too, and the suite holds each issuer.

mod failure;
mod issuer;
mod sign_in;
mod store;
#[cfg(feature = "suite")]
pub mod suite;

pub use failure::Failure;
pub use issuer::{
    Away, Issuer, IssuerCode, NotACode, NotExchanged, Refused, SignInAddress, Untrusted,
};
pub use sign_in::SignIns;
pub use store::{
    Found, FoundGrant, Grants, NOT_ITS_ORGANISATIONS, NewOrganisation, Organisation, Store,
};
