// SPDX-License-Identifier: Apache-2.0
//! The engine's loop against the statements of `docs/spec/flow.md`, on a stand-in for the engine's use cases that keeps no store: the order of a beat, the looks for what no engine signed before it, a failed advance among others, what arrived taken before them, what keeping a failure answers, an advance that panics, the renewal of the lease in a beat that runs long, standing by, the effects handed out after the cards and the forge's rest, the calls that perform them beside the beat, the ticks and the stop.

#[cfg(test)]
mod beat;
#[cfg(test)]
mod calls;
#[cfg(test)]
mod effects;
#[cfg(test)]
mod failing;
#[cfg(test)]
mod looks;
mod portion;
#[cfg(test)]
mod renewing;
#[cfg(test)]
mod run;
#[cfg(test)]
mod stand_in;
#[cfg(test)]
mod taking;
mod ticking;
#[cfg(test)]
mod ticks;
