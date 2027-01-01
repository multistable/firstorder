// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool) against the program and the launcher that stand in for the real ones: what each `claim` says, what a round does with its answer and with what ended, which work orders it starts from, signed and not, how the loop begins and ends and what it logs, and all of it at once, in any order; that launcher against the suite that every launcher is held to; and what a runner asks of a cluster, against the one that stands in for it.

#[cfg(test)]
mod answers;
#[cfg(test)]
mod any_order;
#[cfg(test)]
mod calls;
#[cfg(test)]
mod cluster;
#[cfg(test)]
mod ends;
#[cfg(test)]
mod late;
#[cfg(test)]
mod logged;
#[cfg(test)]
mod made;
#[cfg(test)]
mod orders;
#[cfg(test)]
mod rounds;
#[cfg(test)]
mod signed;
#[cfg(test)]
mod suite;
