// SPDX-License-Identifier: Apache-2.0
//! The flow's use cases, over the board's store and the flow's: the flow's store writes in a unit of the board's store, which it names as its own unit, so that what the flow keeps is kept or lost with the board's lines.
//!
//! [`hold_lease`] renews the engine's own lease where it still stands, and claims one where the last ran out. [`follow_once`] follows the log once for the engine's lease: each line after the engine's place makes its card due at the unit's time, and the place moves past the last line read. Each answers [`Failure`], which carries the board's store's failure or the flow's as it is. The lease's types and the flow's [`Store`] pass from the layers below, so that a caller reaches them without naming those layers.

mod failure;
mod follow;
mod lease;

pub use failure::Failure;
pub use flow_domain::{LEASE_SECONDS, Lease, LeaseNumber};
pub use flow_ports::Store;
pub use follow::{Following, follow_once};
pub use lease::hold_lease;
