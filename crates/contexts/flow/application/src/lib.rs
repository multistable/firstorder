// SPDX-License-Identifier: Apache-2.0
//! The flow's use cases, over the board's store and the flow's: the flow's store writes in a unit of the board's store, which it names as its own unit, so that what the flow keeps is kept or lost with the board's lines.
//!
//! [`hold_lease`] renews the engine's own lease where it still stands, and claims one where the last ran out. [`follow_once`] follows the log once for the engine's lease: each line after the engine's place makes its card due at the unit's time, and the place moves past the last line read. [`cards_due`] reads the cards that are due by the store's time. [`look`] finds which of a card's links are due a read, in a unit of its own, so that the engine asks the forge through landing's [`Landing`] outside any unit. [`advance`] writes what that reading owes the card's log, takes the one step that the flow decides of a card that is due, where the program can take it, and keeps when the card is next due; no run is stored, since each advance folds the card's whole history. [`Engine`] offers them as one value, which the engine's loop calls and its rig, [`Rig`], fills, holding the stores, landing and the platform's actor; it holds no policy, since each advance reads the one in force. Each answers [`Failure`], which carries the board's store's failure or the flow's as it is. The lease's types, the step, the floor of a card's reads, landing's asking (of the forge), [`Asking`], and the flow's [`Store`] pass from the layers below, so that a caller reaches them without naming those layers.

mod advance;
mod due;
mod engine;
mod failure;
mod follow;
mod lease;
mod look;

pub use advance::{Advanced, Unable, advance};
pub use due::cards_due;
pub use engine::{Engine, Rig};
pub use failure::{Failure, read_code};
pub use flow_domain::{
    Begin, LEASE_SECONDS, Lease, LeaseNumber, READ_EVERY_MINUTES, RENEW_SECONDS, Step,
};
pub use flow_ports::Store;
pub use follow::{Following, follow_once};
/// Landing's stand-in for the forge, under the feature `testing`, for the tests of the flow's parts and of the host.
#[cfg(feature = "testing")]
pub use landing_application::testing;
pub use landing_application::{Asking, Failed, Landing};
pub use lease::hold_lease;
pub use look::{Look, Reading, look};
