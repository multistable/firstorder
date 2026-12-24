// SPDX-License-Identifier: Apache-2.0
//! The flow's rules against the statements of `docs/spec/flow.md`: the turn's table, where an attempt is, the judging of a loss, when a claim lapses and a turn reaches its limit, the sessions and the spend that the run keeps, a turn's share of every budget above it and a lost attempt's allowance, news, the table of steps, and when a card's pulls are read again.

#[cfg(test)]
mod attempts;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod gate;
#[cfg(test)]
mod limits;
#[cfg(test)]
mod losses;
#[cfg(test)]
mod moves;
#[cfg(test)]
mod news;
#[cfg(test)]
mod occasions;
#[cfg(test)]
mod reads;
#[cfg(test)]
mod sessions;
#[cfg(test)]
mod shares;
#[cfg(test)]
mod spend;
#[cfg(test)]
mod steps;
#[cfg(test)]
mod turns;
