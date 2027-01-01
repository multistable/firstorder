// SPDX-License-Identifier: Apache-2.0
//! Access's adapters: an issuer that speaks `OpenID` Connect, asked who a person is; access's store on Postgres, of one organisation: the organisation and its members, made in a unit bound to none; and its actors, each person by their address and the platform by none, its automations, each by its id, its tokens of ours, each by its hash and by its id and each an actor's or a pool's, its grants, each by its id, each member's invitation, by its code's digest alone, or binding, and each request to sign in and each browser's sign-in, whose state and secrets it holds by their digests alone, and each consent to bind an installation (of an app), with its code until it has an outcome, and the installations that are bound, written in a unit of the board's store; and the cell's routes (of an installation), bound to no organisation.
//!
//! [`PostgresStore`] meets the ports `Store`, `SignIns`, `Automations`, `Callers`, `Installations` and `Tokens` of `firstorder-access-ports`, its unit a transaction of `firstorder-pg`: the board's store's own, bound to the store's organisation, or one that [`begin`] begins on a database bound to none, in which the organisation is made. It is built from a database bound to its organisation alone, as [`bound`] binds one, and every statement that it runs names the organisation too, beside the row rule of each table that carries one. Two of its parts read across them: [`organisations`] says which there are, and [`PostgresRoutes`], which meets the port `Routes`, whose an installation (of an app) is. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database. [`HISTORY`] names the table that keeps which of them a database has run, [`fits`] reads whether they are all there, and [`LOCAL`] the organisation whose rows a release before kept.
//!
//! [`OpenIdIssuer`] meets the port `Issuer`, and stands apart from the store: it is asked over HTTPS, and keeps nothing but what the issuer says of itself, in memory. [`ClusterIssuers`] meets the port `WorkloadIssuers` in the same way, for the issuers that whoever runs the cell names, and asks no other. [`safe_address`] reads each address that a person's code or cookie may be sent to.
//!
//! Under the feature `testing`, which only tests turn on, the module `testing` gives the adapters' own tests and those of the parts above them a stand-in for an issuer, and an empty database of access's shape, held to the port's suite, and its units.

mod automations;
mod browsers;
mod callers;
mod cell;
mod failures;
mod grants;
mod history;
mod installations;
mod issuer;
mod routes;
mod sign_in;
mod store;
#[cfg(feature = "testing")]
pub mod testing;
mod tokens;

pub use cell::organisations;
pub use history::{HISTORY, LOCAL, fits, migrate};
pub use issuer::{ClusterIssuers, OpenIdIssuer, Unbuilt, safe_address};
pub use routes::PostgresRoutes;
pub use store::{PostgresStore, begin, bound};
