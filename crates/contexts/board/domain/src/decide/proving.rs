// SPDX-License-Identifier: Apache-2.0
//! A card's proof: what whoever changed code says that they ran on it, one entry for each repository. The board takes what it is told, a run that failed too, and judges nothing of what is enough.

use std::collections::BTreeSet;

use wire::Code;
use wire::access::Caller;
use wire::board::{EntryGiven, Proof, ProofGiven, ProofSaid};
use wire::log::Event;

use super::who::{Refused, Who, may, refuse, words};

/// Decides a proof, by an engineer's laptop or a build's turn, whose agents are those that run something on a change.
pub(super) fn proof(command: &Proof, caller: &Caller) -> Result<Vec<Event>, Refused> {
    may(
        Who::of(caller),
        &[Who::Laptop, Who::Build],
        "give a card's proof",
    )?;
    if command.entries.is_empty() {
        return Err(refuse(
            Code::BadRequest,
            "The proof has no entry: give one for each repository, that something ran or why nothing did.",
        ));
    }
    let mut named = BTreeSet::new();
    for entry in &command.entries {
        // The forge takes a name in other capitals for the same repository's.
        if !named.insert(entry.repository.as_str().to_ascii_lowercase()) {
            return Err(refuse(
                Code::BadRequest,
                &format!(
                    "The proof names `{}` twice, whatever the capitals of its name: give one entry for each repository.",
                    entry.repository
                ),
            ));
        }
        match &entry.said {
            ProofSaid::Ran(ran) => words(&ran.command, "command")?,
            ProofSaid::NotRun(not_run) => words(&not_run.reason, "reason")?,
        }
    }
    let entries = command.entries.iter().cloned().map(EntryGiven::from);
    Ok(vec![Event::ProofGiven(ProofGiven {
        entries: entries.collect(),
    })])
}
