// SPDX-License-Identifier: Apache-2.0
//! The engine's loop, over the engine's use cases as one value, [`Engine`](flow_application::Engine): [`beat`] holds the lease, follows the log and advances the cards that are due, once, reading first the pulls that are due a read, unless the forge rests; [`run`] beats once each tick of the event that it is handed, [`Ticks`], until it is stopped, and tells that the engine stands by and what failed, which a person reads. The loop keeps two values in memory from one beat to the next: the engine's lease, and the end of the forge's rest.
//!
//! Nothing here knows a store or an output: the value that it is given does the one, and what it tells goes to the other through its caller. The loop names no clock: [`Every`] is the one place that a tick is made, of the runtime's interval.

mod beat;
mod run;
mod ticks;

pub use beat::{Beat, CARDS_A_BEAT, LINES_A_BEAT, READS_A_BEAT, REST_SECONDS, beat, rest_until};
pub use run::{Told, run};
pub use ticks::{Every, Ticks};
