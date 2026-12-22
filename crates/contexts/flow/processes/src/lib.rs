// SPDX-License-Identifier: Apache-2.0
//! The engine's loop, over the engine's use cases as one value, [`Engine`](flow_application::Engine): [`beat`] holds the lease, follows the log and advances the cards that are due, once; [`run`] beats on the renewal's period until it is stopped, and tells that the engine stands by and what failed, which a person reads.
//!
//! Nothing here knows a store or an output: the value that it is given does the one, and what it tells goes to the other through its caller.

mod beat;
mod run;

pub use beat::{Beat, CARDS_A_BEAT, LINES_A_BEAT, beat};
pub use run::{Told, run};
