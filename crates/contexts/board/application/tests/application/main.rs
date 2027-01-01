// SPDX-License-Identifier: Apache-2.0
//! The board's application against its store on Postgres, on the server that `cargo xtask verify` starts: a command committed under its key, one that holds a credential, one that access's check refuses, one judged by a policy that another followed, what a failure of the store answers, cited words judged by their door, what a context above acts in its own unit, the lines of a card's turn among it, what the platform found of a card's pulls, a race for a card's id, a store's call twisted to bring about an order or a failure, a process killed inside a unit, the policy files that a program keeps, the cards that a door finds, who a token's bearer is, a card's view and the feed's pages as each caller reads them, an organisation's settings as an object, its boards and its tags as a collection each, who reads each, and a write of the settings.

#[cfg(test)]
mod act;
#[cfg(test)]
mod callers;
/// What a logger writes, kept in a test's memory: one file, which every test that reads log lines reaches.
#[cfg(test)]
#[path = "../../../../../utils/pg/tests/shared/captured.rs"]
mod captured;
#[cfg(test)]
mod citing;
#[cfg(test)]
mod commit;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod found;
#[cfg(test)]
mod given;
#[cfg(test)]
mod judged;
#[cfg(test)]
mod kills;
#[cfg(test)]
mod lookups;
#[cfg(test)]
mod objects {
    mod boards;
    mod reading;
    mod refused;
    mod repositories;
    mod settings;
    mod tags;
    mod written;
}
#[cfg(test)]
mod policy;
#[cfg(test)]
mod races;
#[cfg(test)]
mod twisted;
#[cfg(test)]
mod views;
