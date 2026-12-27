// SPDX-License-Identifier: Apache-2.0
//! The engine's loop, over the engine's use cases of the whole cell as one value, [`Engine`](flow_application::Engine): [`beat`] holds the lease, reads which organisations have work, and in each of them in turn, within its portion of the beat, follows the log and advances the cards that are due, once, reading first the pulls that are due a read, unless the forge rests, and keeps each card that failed to be tried again later; [`run`] beats once each tick of the event that it is handed, [`Ticks`], until it is stopped, and tells that the engine stands by and what failed, which a person reads. The loop keeps three values in memory from one beat to the next: the engine's lease, the end of the forge's rest, and the order in which the organisations take their portions, [`Rotation`].
//!
//! Nothing here knows a store or an output: the value that it is given does the one, and what it tells goes to the other through its caller. The loop names no clock: [`Every`] is the one place that a tick is made, of the runtime's interval.

mod beat;
mod portion;
mod run;
mod ticks;

pub use beat::{
    Beat, CARDS_A_BEAT, LINES_A_BEAT, NotAdvanced, READS_A_BEAT, REST_SECONDS, Worked, beat,
    rest_until,
};
pub use portion::Rotation;
pub use run::{Told, run};
pub use ticks::{Every, Ticks};
