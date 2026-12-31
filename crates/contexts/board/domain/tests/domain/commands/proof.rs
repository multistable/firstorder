// SPDX-License-Identifier: Apache-2.0
//! A card's proof: each entry is written as it was given, a second proof takes the place of the first, and a proof that says nothing, or one thing twice, is refused.

use firstorder_board_domain::{Attempt, Card, decide};
use wire::access::{Caller, Kind, Role as PersonRole};
use wire::board::{
    Command, Ended, EntryGiven, NotRun, Proof, ProofEntry, ProofGiven, ProofSaid, Ran,
};
use wire::log::Event;
use wire::{Code, Open};

use crate::fixtures::{ada, apply, bug, code_of, given, now, turn};

/// The commit of a first proof.
const OLDER: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
/// The commit of a second.
const NEWER: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Returns what is said of a run of `command` on `commit` that ended as `ended`.
fn ran(commit: &str, command: &str, ended: Ended) -> ProofSaid {
    ProofSaid::Ran(Ran {
        commit: commit.parse().unwrap(),
        command: command.to_owned(),
        ended,
    })
}

/// Returns what is said where nothing ran, for `reason`, at `commit` where one is given.
fn not_run(reason: &str, commit: Option<&str>) -> ProofSaid {
    ProofSaid::NotRun(NotRun {
        reason: reason.to_owned(),
        commit: commit.map(|commit| commit.parse().unwrap()),
    })
}

/// Returns the command that says `said`, each of the repository beside it.
fn proof(said: &[(&str, ProofSaid)]) -> Command {
    let entries = said.iter().map(|(repository, said)| ProofEntry {
        repository: repository.parse().unwrap(),
        said: said.clone(),
    });
    Command::Proof(Proof {
        entries: entries.collect(),
    })
}

/// Returns the proof that a card holds where each repository beside it is said `said` of.
fn held(said: &[(&str, ProofSaid)]) -> ProofGiven {
    let entries = said.iter().map(|(repository, said)| EntryGiven {
        repository: repository.parse().unwrap(),
        said: Open::Known(said.clone()),
    });
    ProofGiven {
        entries: entries.collect(),
    }
}

/// Returns the laptop of the bug's engineer.
fn laptop() -> Caller {
    Caller::Laptop {
        actor: ada(),
        role: PersonRole::Engineer,
    }
}

/// Returns what `command`, sent by `caller` to `card`, writes; or the code of its refusal, with its sentence.
fn met(card: &Card, command: &Command, caller: &Caller) -> Result<Vec<Event>, (Code, String)> {
    decide(Some(card), command, caller, &given(), now())
        .map(|written| written.into_iter().map(|line| line.event).collect())
        .map_err(|refusal| (code_of(&refusal), refusal.to_string()))
}

/// A proof is written as it was given, one entry for each repository in its order, by its name as it was written: what ran, and how it ended, a failure too; and what was not run as not run, with its reason, never as a run.
///
/// Scenario: an engineer's laptop gives the bug a proof of one repository, whose run failed; then a build's turn one of two, of which one ran and passed, and the other, whose name holds capitals, was not run, for a reason, at a commit.
///
/// Expected behavior:
/// - each writes one line, `proof.given`, whose entries are those given, the run that failed and the name with its capitals among them;
/// - of the repository where nothing ran, the line says `not_run`, its reason and its commit, and nothing ran nor passed.
#[test]
fn a_proof_is_written_as_it_was_given_and_what_was_not_run_stays_said_so() {
    let card = bug().0;
    let failed = [("acme/app", ran(OLDER, "cargo test", Ended::Failed))];
    let two = [
        ("acme/app", ran(NEWER, "cargo test", Ended::Passed)),
        ("Acme/Docs", not_run("It changes words alone.", Some(NEWER))),
    ];

    let first = met(&card, &proof(&failed), &laptop());
    let second = met(&card, &proof(&two), &turn(Kind::Build, Attempt::Live));

    assert_eq!(first, Ok(vec![Event::ProofGiven(held(&failed))]));
    assert_eq!(second, Ok(vec![Event::ProofGiven(held(&two))]));
}

/// A second proof takes the place of the first, whole: nothing that was said of an older commit stays in force, nor what the second leaves unsaid.
///
/// Scenario: an engineer's laptop gives the bug a proof of two repositories, each run on an older commit; then one that names one of them alone, run on a newer commit.
///
/// Expected behavior:
/// - after the first, the card holds both entries;
/// - the second is taken, though it leaves a repository out, and the card then holds its one entry and no other.
#[test]
fn a_second_proof_leaves_nothing_of_the_first_in_force() {
    let mut seq = 1;
    let both = [
        ("acme/app", ran(OLDER, "cargo test", Ended::Passed)),
        ("acme/docs", ran(OLDER, "just links", Ended::Passed)),
    ];
    let one = [("acme/app", ran(NEWER, "cargo test", Ended::Passed))];

    let (card, _) = apply(Some(bug().0), &proof(&both), &laptop(), now(), &mut seq);
    let first = card.as_ref().and_then(|card| card.proof.clone());
    let (card, _) = apply(card, &proof(&one), &laptop(), now(), &mut seq);

    assert_eq!(first, Some(held(&both)));
    assert_eq!(card.unwrap().proof, Some(held(&one)));
}

/// A proof that says nothing is refused, and so is one that says two things of one repository, whatever the capitals of its name, or that a command ran, or why none did, in no words.
///
/// Scenario: an engineer's laptop gives the bug a proof with no entry; one that names a repository twice; one that names it a second time in other capitals, where an older commit passed and a newer one failed; one whose command is two spaces; and one whose reason is empty.
///
/// Expected behavior:
/// - the first three are refused `bad_request`, each saying what to send, and the second and the third the repository that is named twice, as its later entry writes it;
/// - the last two are refused `empty_words`, each saying which words are missing.
#[test]
fn a_proof_with_no_entry_a_repository_twice_or_no_words_is_refused() {
    let card = bug().0;
    let passed = || ran(OLDER, "cargo test", Ended::Passed);
    let twice = proof(&[("acme/app", passed()), ("acme/app", passed())]);
    let failed = ran(NEWER, "cargo test", Ended::Failed);
    let in_capitals = proof(&[("acme/app", passed()), ("Acme/App", failed)]);

    let met = [
        proof(&[]),
        twice,
        in_capitals,
        proof(&[("acme/app", ran(OLDER, "  ", Ended::Passed))]),
        proof(&[("acme/app", not_run("", None))]),
    ]
    .map(|command| met(&card, &command, &laptop()));

    assert_eq!(
        met,
        [
            (Code::BadRequest, "The proof has no entry: give one for each repository, that something ran or why nothing did."),
            (Code::BadRequest, "The proof names `acme/app` twice, whatever the capitals of its name: give one entry for each repository."),
            (Code::BadRequest, "The proof names `Acme/App` twice, whatever the capitals of its name: give one entry for each repository."),
            (Code::EmptyWords, "The command is empty: give it words."),
            (Code::EmptyWords, "The reason is empty: give it words."),
        ]
        .map(|(code, sentence)| Err((code, sentence.to_owned())))
    );
}
