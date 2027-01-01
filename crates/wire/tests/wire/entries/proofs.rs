// SPDX-License-Identifier: Apache-2.0
//! A card's proof, as the line that gives it and the command that asks for one write it: what its entries say, and what is done with an entry that says what the program does not know.

use firstorder_wire::board::{Command, ProofGiven};
use firstorder_wire::{Open, Sample};
use serde_json::{Value, json};

use crate::contracts::{COMMANDS, EVENTS, PLAN, admits, definition, schema};

/// The commit of the tests.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Returns a proof of one repository that says `said`.
fn saying(said: &Value) -> Value {
    json!({"entries": [{"repository": "multistable/firstorder", "said": said}]})
}

/// Returns `args` read as the arguments of the command `proof`.
fn command(args: &Value) -> Result<Command, serde_json::Error> {
    serde_json::from_value(json!({"command": "proof", "args": args}))
}

/// A proof's line is written in its published form, which its definition admits, and reads back: each entry names its repository, and says what ran or that nothing did under one field named for which; and the command takes the same words.
///
/// Scenario: each sample of `proof.given` is written as JSON, held to the committed definition of its kind and to that of the command `proof`, and read again as each.
///
/// Expected behavior:
/// - the first names two repositories, in the order given, of which one had a command that ran on a commit and passed, and the other none, for a reason, at a commit; the second a run that failed; and the third a reason alone, with no commit and no null;
/// - both definitions admit each; each reads back as its sample, and as a command that is written the same.
#[test]
fn a_proofs_line_is_written_in_its_published_form_and_the_command_takes_the_same() {
    let (events, commands) = (schema(EVENTS), schema(COMMANDS));
    let samples = ProofGiven::samples();
    let written: Vec<Value> = samples
        .iter()
        .map(|proof| serde_json::to_value(proof).unwrap())
        .collect();
    let ran = |ended: &str| json!({"ran": {"commit": COMMIT, "command": "cargo xtask verify", "ended": ended}});

    assert_eq!(
        written,
        [
            json!({"entries": [
                {"repository": "multistable/firstorder", "said": ran("passed")},
                {
                    "repository": "multistable/site",
                    "said": {"not_run": {"reason": "It changes words alone.", "commit": COMMIT}},
                },
            ]}),
            saying(&ran("failed")),
            json!({"entries": [{
                "repository": "multistable/site",
                "said": {"not_run": {"reason": "Its change is not made yet."}},
            }]}),
        ]
    );
    for (sample, written) in samples.iter().zip(&written) {
        assert!(
            admits(&definition(&events, "proof.given"), written),
            "{written}"
        );
        assert!(
            admits(&definition(&commands, "proof"), written),
            "{written}"
        );
        assert_eq!(
            &serde_json::from_value::<ProofGiven>(written.clone()).unwrap(),
            sample
        );
        assert_eq!(
            serde_json::to_value(command(written).unwrap()).unwrap()["args"],
            *written
        );
    }
}

/// What an entry says that the program does not know is kept as it came by a reader of the log, with the repository that it is said of, and refused of a command; and what is malformed is refused of both.
///
/// Scenario: a proof of one repository says that its run was skipped, a case that the program does not know, and then that its run timed out, an end that it does not know; each is read as a line's and as a command's. Then it says a run whose end is a number, one with no commit, one whose commit is three digits, one of an unknown end with no command, no field, both fields, and a word alone.
///
/// Expected behavior:
/// - both definitions admit each newer one; the line's reads with its repository known and what is said of it unknown, and is written back as it came; the command is refused;
/// - each malformed one is refused by both definitions, and read as neither;
/// - the log's definition says that a reader keeps a case that it does not know, and the commands' that a command that holds one is refused, and neither says the other; nor does any other definition of the two contracts that the program reads a command by.
#[test]
fn what_a_proof_says_is_kept_when_newer_and_refused_of_a_command_or_when_malformed() {
    let (events, commands) = (schema(EVENTS), schema(COMMANDS));
    let line = definition(&events, "proof.given");
    let asked = definition(&commands, "proof");
    let ran =
        |ended: Value| json!({"ran": {"commit": COMMIT, "command": "cargo test", "ended": ended}});
    let not_run = json!({"reason": "It changes words alone."});

    for said in [
        json!({"skipped": {"until": "a runner is free"}}),
        ran(json!("timed_out")),
    ] {
        let newer = saying(&said);
        let kept: ProofGiven = serde_json::from_value(newer.clone()).unwrap();

        assert!(admits(&line, &newer) && admits(&asked, &newer), "{newer}");
        assert_eq!(
            kept.entries[0].repository.as_str(),
            "multistable/firstorder"
        );
        assert_eq!(kept.entries[0].said, Open::Unknown(said));
        assert_eq!(serde_json::to_value(&kept).unwrap(), newer);
        assert!(command(&newer).is_err(), "{newer}");
    }
    for said in [
        ran(json!(5)),
        json!({"ran": {"command": "cargo test", "ended": "passed"}}),
        json!({"ran": {"commit": "123", "command": "cargo test", "ended": "passed"}}),
        json!({"ran": {"commit": COMMIT, "ended": "timed_out"}}),
        json!({}),
        json!({"ran": ran(json!("passed"))["ran"], "not_run": not_run}),
        json!("not_run"),
    ] {
        let malformed = saying(&said);

        assert!(
            !admits(&line, &malformed) && !admits(&asked, &malformed),
            "{malformed}"
        );
        assert!(
            serde_json::from_value::<ProofGiven>(malformed.clone()).is_err(),
            "{malformed}"
        );
        assert!(command(&malformed).is_err(), "{malformed}");
    }
    let says = |root: &Value| root["$defs"]["ProofSaid"]["description"].to_string();
    let (kept, refused) = ("keeps the object as it came", "is refused as invalid");
    assert!(says(&events).contains(kept) && !says(&events).contains(refused));
    assert!(says(&commands).contains(refused) && !says(&commands).contains(kept));
    for contract in [COMMANDS, PLAN] {
        assert!(!contract.contains(kept));
    }
}
