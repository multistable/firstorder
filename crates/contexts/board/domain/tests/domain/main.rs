// SPDX-License-Identifier: Apache-2.0
//! The board's rules against the statements of `docs/spec/board.md`: the three tables of moves, citations, the round robin, what each command writes or why it is refused, the fold of the log and what a list of cards tells of a card, the chain of its lines, and the etag of an object.

#[cfg(test)]
mod acts;
#[cfg(test)]
mod chain;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod citations;
#[cfg(test)]
mod commands;
#[cfg(test)]
mod creating;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod folds;
#[cfg(test)]
mod moves;
#[cfg(test)]
mod objects {
    mod etag;
}
#[cfg(test)]
mod plans;
#[cfg(test)]
mod policy;
#[cfg(test)]
mod round_robin;
#[cfg(test)]
mod table;
#[cfg(test)]
mod yes;
