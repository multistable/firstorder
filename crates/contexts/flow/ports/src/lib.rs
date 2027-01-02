// SPDX-License-Identifier: Apache-2.0
//! The flow's store, as ports: the engine's place in the feed and each card's due time, with since when its step has failed, written in a unit of the board's store, the cell's side, which claims, renews and gives back the engine's lease in a unit of its own, writes after a renewal, in a second, since when the oldest work of the cell is due, and reads every organisation's places and which hold cards or effects due, the pools' side, an organisation's pools, what each claimed, and its pause, the attempts' side, the attempts of its turns that are offered, claimed or leaving, the turn hosts' side, the one attempt that a turn host runs and what it reports, the readers' side, what no line (of the log) says of a card, and the effects' side, the effects (acts owed outside) that it owes.
//!
//! A database meets [`Store`], [`Pools`], [`Attempts`], [`TurnHosts`], [`Readers`] and [`Effects`], each of one organisation, and [`Cell`], of the whole cell, in an `infrastructure`; the application and the processes above call them. Nothing here knows a database, and the suite that every store is held to is the feature `suite`.

mod attempts;
mod cell;
mod effects;
mod failure;
mod place;
mod pools;
mod readers;
mod store;
#[cfg(feature = "suite")]
pub mod suite;
mod turn_hosts;

pub use attempts::{Attempts, KeptOffer, NOT_THE_ATTEMPTS_ORGANISATIONS, OfferTo};
pub use cell::Cell;
pub use effects::{Effects, NOT_THE_EFFECTS_ORGANISATIONS};
pub use failure::Failure;
pub use place::{Place, Taken};
pub use pools::{ClaimedOrder, NOT_THE_POOLS_ORGANISATIONS, Pools, Queue};
pub use readers::Readers;
pub use store::{NOT_ITS_ORGANISATIONS, Store};
pub use turn_hosts::TurnHosts;
