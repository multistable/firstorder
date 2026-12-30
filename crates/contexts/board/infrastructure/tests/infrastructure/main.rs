// SPDX-License-Identifier: Apache-2.0
//! The board's store on Postgres, held to its port's suite and to what only Postgres shows, against the server that `cargo xtask verify` starts.

#[cfg(test)]
mod cell;
#[cfg(test)]
mod chain;
#[cfg(test)]
mod dropped;
#[cfg(test)]
mod fits;
#[cfg(test)]
mod inbox;
#[cfg(test)]
mod lines;
#[cfg(test)]
mod listed;
#[cfg(test)]
mod organisations;
#[cfg(test)]
mod policies;
#[cfg(test)]
mod rule;
#[cfg(test)]
mod shape;
#[cfg(test)]
mod suite;
