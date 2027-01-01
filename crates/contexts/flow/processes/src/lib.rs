// SPDX-License-Identifier: Apache-2.0
//! The engine's loop, over the engine's use cases of the whole cell as one value, [`Engine`](flow_application::Engine): [`beat`] holds the lease, looks, once under each lease that it claims, for the offers (of an attempt) that no engine signed, reads which organisations have work, and in each of them in turn, within its portion of the beat, takes what arrived, follows the log and advances the cards that are due, once, keeps each card that failed to be tried again later, then performs the effects that are due, but for those that wait while the forge rests, and keeps each that failed before a try of it began, to be tried again later, and renews the lease on the way where the beat runs long; [`run`] beats once each tick of the event that it is handed, [`Ticks`], and sooner where work waits, until it is stopped, and tells that the engine stands by, what failed, which arrival is not taken, which was set aside, which unread line was gone past and which cards were passed over, which a person reads. The loop keeps six values in memory from one beat to the next: the engine's lease, how many of its beats failed one after another, the organisations in which it has yet to look under it, the end of the forge's rest, the order in which the organisations take their portions, [`Rotation`], and, until the next tick, the organisations in which a beat finished nothing.
//!
//! Nothing here knows a store or an output: the value that it is given does the one, and what it tells goes to the other through its caller. The loop names no clock but the runtime's, which a test pauses and moves by hand, and in three places: [`Every`] makes each tick, of the runtime's interval, a beat measures how long ago it asked for its lease, and a try of an effect is cut once its time has gone.

mod beat;
mod holding;
mod looks;
mod portion;
mod run;
mod ticks;

pub use beat::{
    Beat, CARDS_A_BEAT, EFFECTS_A_BEAT, FailedTaking, FailedTry, LINES_A_BEAT, NotAdvanced,
    NotWorked, Tried, Worked, beat,
};
pub use holding::Unrenewed;
pub use looks::LOOKS_A_BEAT;
pub use portion::Rotation;
pub use run::{NotPerformed, NotTaken, Told, run};
pub use ticks::{Every, Ticks};
