// SPDX-License-Identifier: Apache-2.0
//! The engine's loop against the statements of `docs/spec/flow.md`, on a stand-in for the engine's use cases that keeps no store: the order of a beat, a failed advance among others, standing by, the ticks and the stop.

#[cfg(test)]
mod beat;
#[cfg(test)]
mod run;
#[cfg(test)]
mod stand_in;
#[cfg(test)]
mod ticks;
