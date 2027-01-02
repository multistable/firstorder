// SPDX-License-Identifier: Apache-2.0
//! The flow's rules against the statements of `docs/spec/flow.md`: the turn's table, the table of a turn's lines, where an attempt is, which runner (of a pool) is its pool's active one, in which order the offers (of an attempt) that wait for a pool go, the judging of a loss, when a claim lapses and a turn reaches its limit, the sessions and the spend that the run keeps, a turn's share of every budget above it and a lost attempt's allowance, news, the table of steps, when a card's pulls are read again, and when what fails is tried again.

#[cfg(test)]
mod attempts;
#[cfg(test)]
mod due;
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
mod sessions;
#[cfg(test)]
mod shares;
#[cfg(test)]
mod spend;
#[cfg(test)]
mod steps;
#[cfg(test)]
mod turns;
