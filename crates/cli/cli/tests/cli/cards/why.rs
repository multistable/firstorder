// SPDX-License-Identifier: Apache-2.0
//! `card why`: the one read that it makes, what it prints of the answer, and what it offers to run for each state (of a card).

use std::collections::BTreeMap;

use client::testing::Answering;
use firstorder_cli::testing::{next_lines, words};
use firstorder_cli::{COMMANDS, takes};
use serde_json::{Value, json};
use wire::Sample;
use wire::flow::CardWhy;

use super::{answered, answering, recording};

/// The contract of why a card waits, as the repository holds it.
const CONTRACT: &str = include_str!("../../../../../../contracts/card-why.json");

/// Returns why the sample card waits, as a server writes it, with `code` as the code of its state.
fn why(code: &str) -> Value {
    let mut why = json!(CardWhy::samples().remove(0));
    why["code"] = json!(code);
    why
}

/// Returns the server that answers `why`, once.
fn telling(why: &Value) -> Answering {
    recording(vec![Ok(answering(why))])
}

/// `card why` asks once and prints the answer as the server wrote it, a code and a field of a newer server among it.
///
/// Scenario: `card why ABC-1` runs against a server that answers with the code `spent`, which this program does not know, and with a field `mood` besides.
///
/// Expected behavior:
/// - its one call asks why the card waits;
/// - it exits 0 and prints the answer as it was written, with the card as its argument;
/// - it offers `card show` of the card alone, since what brings on a card of such a state is not known.
#[test]
fn why_a_card_waits_is_printed_as_the_server_wrote_it() {
    let mut newer = why("spent");
    newer["mood"] = json!("urgent");
    let server = telling(&newer);

    let (exit, said) = answered("card why ABC-1", &server);

    assert_eq!(server.calls(), [json!({"why": "ABC-1"})]);
    assert_eq!(exit, 0, "{said}");
    assert_eq!(said["command"], "firstorder card why");
    assert_eq!(said["args"], json!({"card": "ABC-1"}));
    assert_eq!(said["result"], newer);
    assert_eq!(next_lines(&said), ["firstorder card show ABC-1"]);
}

/// The codes of the states, in the order of the contract, each with the lines that `card why` offers for it, after `firstorder`: none where the card waits on the program alone or on an admin, whose acts no command does yet, and else one or two.
const OFFERS: [(&str, &[&str]); 29] = [
    ("calling", &[]),
    ("gathering", &[]),
    ("nowhere_to_run", &[]),
    ("last_not_gone", &[]),
    ("in_line", &[]),
    ("offline", &[]),
    ("no_room", &[]),
    ("at_work", &["card show ABC-1"]),
    ("another_called", &[]),
    ("gone_quiet", &[]),
    ("stopping", &[]),
    ("taken", &["card hand-back ABC-1"]),
    ("paused", &["card show ABC-1"]),
    ("quarantined", &["card show ABC-1"]),
    ("held_by_tag", &["card show ABC-1"]),
    ("decline_untold", &[]),
    ("awaits_yes", &["card show ABC-1"]),
    ("nobody_accepts", &["card take ABC-1"]),
    ("no_yes", &["card move ABC-1 waiting_for_yes"]),
    ("put_to_a_person", &["card move ABC-1 <role>"]),
    ("asked", &["ask list --card ABC-1"]),
    (
        "handed_on",
        &["card comment ABC-1 --body <body>", "card take ABC-1"],
    ),
    ("nothing_new", &["card comment ABC-1 --body <body>"]),
    ("awaits_signoff", &["card move ABC-1 <role>"]),
    ("landing", &["card close ABC-1 --how <how>"]),
    ("late", &[]),
    ("stood_still", &[]),
    ("next_step_owed", &[]),
    ("closed", &["card reopen ABC-1 --reason <reason>"]),
];

/// Returns each line that `action`, a next action, stands for once its placeholder is filled: one for each value that the action says its placeholder takes, one with a word of the caller's where it says none, and the line itself where it has no placeholder.
fn filled(action: &Value) -> Vec<String> {
    let line = action["command"].as_str().unwrap();
    let params: BTreeMap<String, Value> =
        serde_json::from_value(action["params"].clone()).unwrap_or_default();
    let Some((name, param)) = params.first_key_value() else {
        return vec![line.to_owned()];
    };
    let own = [json!("words")];
    let values = param["enum"].as_array().map_or(&own[..], Vec::as_slice);
    values
        .iter()
        .map(|value| line.replace(&format!("<{name}>"), value.as_str().unwrap()))
        .collect()
}

/// For each state, `card why` offers the one or two commands that may bring the card on or show how it goes, each a line that runs once its one placeholder is filled, and none where no command of the caller's would.
///
/// Scenario: `card why ABC-1` runs once for each code that the contract publishes, against a server that answers with it; and each line that is offered has its placeholder filled, with each value that it takes where it says which.
///
/// Expected behavior:
/// - it offers for each code what [`OFFERS`] says, and the codes there are those of the contract, in its order, so that a state that the language gains is said here too;
/// - the program takes each line, filled;
/// - each is of a command whose level is `card why`'s or below.
#[test]
fn each_state_offers_what_brings_the_card_on() {
    let contract: Value = serde_json::from_str(CONTRACT).unwrap();
    let published = &contract["$defs"]["StateCode"]["examples"];
    let level = |line: &str| {
        let of = |words: &str| line.starts_with(&format!("firstorder {words} "));
        let found = COMMANDS.iter().find(|command| of(command.words));
        found.map(|command| command.level)
    };

    assert_eq!(*published, json!(OFFERS.map(|(code, _)| code)));
    for (code, offers) in OFFERS {
        let (_, said) = answered("card why ABC-1", &telling(&why(code)));

        let lines = offers.iter().map(|line| format!("firstorder {line}"));
        assert_eq!(next_lines(&said), lines.collect::<Vec<_>>(), "{code}");
        for action in said["next_actions"].as_array().unwrap() {
            for line in filled(action) {
                let own = line.strip_prefix("firstorder ").unwrap();
                assert!(takes(&words(own)), "{code}: {line}");
                assert!(!line.contains('<'), "{code}: {line}");
                let levels = [&line, "firstorder card why "].map(level);
                assert!(levels[0].is_some() && levels[0] <= levels[1], "{line}");
            }
        }
    }
}

/// A card that the server does not hold for its caller is refused as the server refuses it, whole.
///
/// Scenario: `card why ABC-9` runs against a server that refuses it `no_card`, with a fix.
///
/// Expected behavior:
/// - it exits 3 and prints the server's sentence and its fix, with the card as its argument;
/// - it offers `describe` alone, since no repeat mends it.
#[test]
fn a_card_that_is_not_there_is_refused_as_the_server_says() {
    let refused = json!({
        "ok": false,
        "command": "why",
        "error": {"code": "no_card", "class": "not_found", "message": "The server's sentence.", "retryable": false},
        "fix": "The server's fix.",
        "next_actions": [],
    });
    let server = recording(vec![Ok(serde_json::to_vec(&refused).unwrap())]);

    let (exit, said) = answered("card why ABC-9", &server);

    assert_eq!((exit, &said["error"]), (3, &refused["error"]), "{said}");
    assert_eq!(said["fix"], "The server's fix.");
    assert_eq!(said["args"], json!({"card": "ABC-9"}));
    assert_eq!(next_lines(&said), ["firstorder describe"]);
}
