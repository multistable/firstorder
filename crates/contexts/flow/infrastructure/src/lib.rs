// SPDX-License-Identifier: Apache-2.0
//! The flow's store on Postgres: the engine's lease, kept in a unit of its own, and its place in each organisation's feed and each card's due time, and each organisation's pools, what each claimed, its pause, the attempts of its turns and the effects (acts owed outside) that it owes, kept in a unit of the board's store.
//!
//! [`PostgresStore`] meets the port `Store` of `firstorder-flow-ports` for one organisation, its unit a transaction of `firstorder-pg` bound to that organisation, the one that the board's store of that organisation writes in. [`PostgresCell`] meets the port `Cell` for the whole cell, each call a transaction of its own bound to none, but a renewal, which is two: it alone claims, renews and gives back the lease, writes beside it since when the oldest work of the cell is due, and reads every organisation's places and which organisations hold cards or effects due. [`PostgresFleet`] is no port's: it reads when the lease runs out, how many of the engine's beats failed, one after another, and since when the oldest work of the cell is due, for the front, which says them ([`Fleet`]). [`PostgresPools`] meets the port `Pools`, [`PostgresAttempts`] the ports `Attempts`, `TurnHosts` and `Readers`, and [`PostgresEffects`] the port `Effects`, each for one organisation, in the same units as [`PostgresStore`]. [`migrate`] brings a database to the shape that the store's queries were described against: each query is checked against that shape as the crate is built, from its description in the crate's folder `.sqlx`, so that a build needs no database. [`HISTORY`] names the table that keeps which of them a database has run, and [`fits`] reads whether they are all there.

mod attempts;
mod cell;
mod claims;
mod columns;
mod effects;
mod failures;
mod fleet;
mod history;
mod offers;
mod places;
mod pools;
mod runs;
mod steps;
mod store;

pub use attempts::PostgresAttempts;
pub use cell::{PostgresCell, PostgresFleet};
pub use effects::PostgresEffects;
pub use fleet::Fleet;
pub use history::{HISTORY, fits, migrate};
pub use pools::PostgresPools;
pub use store::PostgresStore;
