// SPDX-License-Identifier: Apache-2.0
//! The engine's loop, over the engine's use cases of the whole cell as one value, [`Engine`](flow_application::Engine): [`beat`] holds the lease, looks, once under each lease that it claims, for the offers (of an attempt) that no engine signed, reads which organisations have work, and in each of them in turn, within its portion of the beat, takes what arrived, follows the log and advances the cards that are due, once, keeps each card that failed to be tried again later, then hands out the effects that are due, but for those that wait while the forge rests, each to a call that performs it in a task of its own, beside the beat, and keeps it where it failed before a try of it began, to be tried again later, and renews the lease on the way where the beat runs long; [`run`] beats once each tick of the event that it is handed, [`Ticks`], and sooner where work waits, until it is stopped, hears the calls that come back between two beats, and at its stop those in flight, and tells that the engine stands by, what failed, which call it left, which arrival is not taken, which was set aside, which unread line was gone past and which cards were passed over, which a person reads. What one beat leaves the next is one value, [`Memory`]: the engine's lease, how many of its beats failed one after another, the organisations in which it has yet to look under that lease, the calls in flight, with the end of the forge's rest, and the order in which the organisations take their portions. The loop keeps beside it what is about its own telling and waiting: whether it told that the engine stands by, and, until the next tick, the organisations in which a beat finished nothing.
//!
//! Nothing here knows a store or an output: the value that it is given does the one, and what it tells goes to the other through its caller. The loop names no clock but the runtime's, which a test pauses and moves by hand, and in four places: [`Every`] makes each tick, of the runtime's interval, a beat measures how long ago it asked for its lease, a call looks once, before its first unit (of the store), whether that lease has ended, and cuts a try once its time has gone, and the unit that keeps why none began [`KEEP_SECONDS`] after that began, and what runs as the loop is told to stop is ended [`STOP_SECONDS`] later.

mod beat;
mod calls;
mod holding;
mod looks;
mod memory;
mod portion;
mod run;
mod ticks;

pub use beat::{
    Beat, CARDS_A_BEAT, FailedTaking, HandedOut, LINES_A_BEAT, NotAdvanced, NotWorked, Worked, beat,
};
pub use calls::{Back, CALLS_AT_ONCE, FailedTry, KEEP_SECONDS, Tried};
pub use holding::Unrenewed;
pub use looks::LOOKS_A_BEAT;
pub use memory::Memory;
pub use run::{NotPerformed, NotTaken, STOP_SECONDS, Told, run};
pub use ticks::{Every, Ticks};
