// SPDX-License-Identifier: Apache-2.0
//! A runner (of a pool) against the program and the launcher that stand in for the real ones: what each `claim` says, and what the runner does with its answer; and that launcher against the suite that every launcher is held to.

#[cfg(test)]
mod answers;
#[cfg(test)]
mod calls;
#[cfg(test)]
mod made;
#[cfg(test)]
mod orders;
#[cfg(test)]
mod suite;
