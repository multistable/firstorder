// SPDX-License-Identifier: Apache-2.0
//! Access's adapters: an issuer that speaks `OpenID` Connect, asked who a person is; and access's store on Postgres, of one organisation: the organisation and its members, made in a unit bound to none; and its actors, each person by their address and the platform by none, its tokens of ours, each by its hash alone and each an actor's or a pool's, its grants, each by its id, and each member's invitation, by its code's digest alone, or binding, written in a unit of the board's store.
//!
//! [`PostgresStore`] meets the ports `Store` and `SignIns` of `firstorder-access-ports`, its unit a transaction of `firstorder-pg`: the board's store's own, bound to the store's organisation, or one that [`begin`] begins on a database bound to none, in which the organisation is made. It is built from a database bound to its organisation alone, as [`bound`] binds one, and every statement that it runs names the organisation too, beside the row rule of each table that carries one. [`organisations`] alone reads across them: which there are. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database. [`HISTORY`] names the table that keeps which of them a database has run, [`fits`] reads whether they are all there, and [`LOCAL`] the organisation whose rows a release before kept.
//!
//! [`OpenIdIssuer`] meets the port `Issuer`, and stands apart from the store: it is asked over HTTPS, and keeps nothing but what the issuer says of itself, in memory.
//!
//! Under the feature `testing`, which only tests turn on, the module `testing` gives the store's own tests and those of access's application an empty database of access's shape, held to the port's suite, and its units.

mod cell;
mod failures;
mod grants;
mod history;
mod issuer;
mod sign_in;
mod store;
#[cfg(feature = "testing")]
pub mod testing;
mod tokens;

pub use cell::organisations;
pub use history::{HISTORY, LOCAL, fits, migrate};
pub use issuer::{OpenIdIssuer, Program, Unbuilt};
pub use store::{PostgresStore, begin, bound};
