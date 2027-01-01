// SPDX-License-Identifier: Apache-2.0
//! Access's store, as a port, of one organisation: its actors, each person by their address and the platform by none, its automations, each by its id, its tokens of ours, each by its hash, which a request's shows, and by its id, which ends it, its grants, each by its id, live or revoked, where the binding of each member stands, each request to sign in and each browser's sign-in, and each consent to bind an installation (of an app), with the installations that are bound, written in a unit of the board's store; the organisation and its members, made in a unit bound to none; what an organisation is made from; and, as a port of the cell's, the routes (of an installation), read before any organisation is known.
//!
//! A database meets [`Store`], and its parts [`SignIns`], [`Automations`], [`Callers`], [`Installations`] and [`Tokens`], in an `infrastructure`; the application above calls them: a check, which needs a member's grants alone, names [`Grants`], what signs a member in names [`SignIns`], what makes an automation names [`Automations`], what tells a caller who they are names [`Callers`], what binds an installation names [`Installations`], and what ends a token before its time names [`Tokens`]. The same database, bound to no organisation, meets [`Routes`]. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.
//!
//! Beside these stands a third port, [`Issuer`]: whom a cell trusts to say who a person is, asked where to send a person's browser, and for what an identity token says. An `infrastructure` meets it too, and the suite holds each issuer. A fourth, [`WorkloadIssuers`], is those that a cell trusts to say which workload a program is, asked for what a workload's identity token says.

mod automations;
mod callers;
mod failure;
mod installations;
mod issuer;
mod routes;
mod sign_in;
mod store;
#[cfg(feature = "suite")]
pub mod suite;
mod tokens;
mod workload;

pub use automations::{Automation, Automations};
pub use callers::{CallerFacts, Callers};
pub use failure::Failure;
pub use installations::{
    Consent, ConsentCode, Installations, Installed, NewConsent, Route, Selection,
};
pub use issuer::{
    Away, Issuer, IssuerCode, NotACode, NotExchanged, Refused, SignInAddress, Untrusted,
};
pub use routes::{App, Installation, Routes};
pub use sign_in::{SignIns, Taken};
pub use store::{
    Found, FoundGrant, Grants, NOT_ITS_ORGANISATIONS, NewOrganisation, Organisation, Store,
};
pub use tokens::{KeptToken, Tokens};
pub use workload::{Unvouched, WorkloadIssuers};
