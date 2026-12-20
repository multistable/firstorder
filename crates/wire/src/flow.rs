// SPDX-License-Identifier: Apache-2.0
//! The flow's shapes: the lines that the program writes of a card's turns, and the numbers and the amount that they name.
//!
//! Each file holds one concept: its values, the payloads of its events, and their samples. The log's one sum of events, in [`board`](crate::board), holds each payload as a case of its own.

mod numbers;
mod spend;
mod turn;

pub use numbers::{AttemptNumber, SessionNumber, TurnNumber};
pub use spend::{Spend, UsdMicros};
pub use turn::{AttemptLost, Ending, Loss, Occasion, TurnEnded, TurnStarted, TurnStopping};
