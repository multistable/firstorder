// SPDX-License-Identifier: Apache-2.0
//! The command of a card's proof, `card proof`: what it sends and prints, and what it refuses before any call.

use firstorder_cli::testing::words;
use firstorder_cli::{COMMANDS, takes};
use serde_json::{Value, json};
use wire::Level;

use super::{
    RefusedLine, answered, assert_refused_before_any_call, assert_sends, first, nothing_answered,
    recording,
};

/// The commit that a proof's runs were on.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// `card proof` sends, by one call, the proof of its line: each entry as it was given, in their order, a run that failed and a repository where nothing ran among them; and prints none of it.
///
/// Scenario: `card proof` of the card `ABC-1` of one repository, whose run failed, with no key, which makes `k1`; and of two at the revision 3 under the key `k2`, where the first's run passed and nothing ran in the second, each command and each reason one word that holds `Secret`, run against a server that answers each with what a command committed.
///
/// Expected behavior:
/// - each makes one call: its card, the proof with the entries of its line and no other, its key, and the revision expected, or none; what was not run is sent as not run, with its reason and its commit;
/// - each prints its card, its key and the revision where its line gives one, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn card_proof_sends_what_ran_in_each_repository() {
    let ran = |repository, command, ended| json!({"repository": repository, "said": {"ran": {"commit": COMMIT, "command": command, "ended": ended}}});
    let not_run = json!({"repository": "example/site", "said": {"not_run": {"reason": "Secret2", "commit": COMMIT}}});
    let one = json!([ran("example/widgets", "Secret1", "failed")]);
    let two = json!([ran("example/widgets", "Secret3", "passed"), not_run]);
    let proof = |entries: &Value| json!({"command": "proof", "args": {"entries": entries}});

    assert_sends([
        (
            format!("card proof ABC-1 --entries {one}"),
            proof(&one),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "key": "k1"}),
        ),
        (
            format!("card proof --entries {two} ABC-1 --expect 3 --key k2"),
            proof(&two),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "expect": 3, "key": "k2"}),
        ),
    ]);
}

/// A proof that nothing answered is offered again under the key that the run made, with a placeholder in the place of its entries, whose commands and reasons are a card's words; and the program takes the line that it offers.
///
/// Scenario: `card proof` of the card `ABC-1`, of one repository where nothing ran, for the reason `Secret`, with no key, run against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, exit 7, and its first next action is the same line, with `<entries>` for the entries and with `--key k1`;
/// - the program takes that line, by its words after the program's name;
/// - it prints `Secret` nowhere.
#[test]
fn a_proof_is_offered_again_without_its_entries() {
    let server = recording(vec![Err(Box::new(nothing_answered()))]);
    let line = r#"card proof ABC-1 --entries [{"repository":"example/site","said":{"not_run":{"reason":"Secret"}}}]"#;

    let (exit, said) = answered(line, &server);

    let again = "card proof ABC-1 --entries <entries> --key k1";
    assert_eq!((exit, &said["error"]["code"]), (7, &json!("away")));
    assert_eq!(first(&said), format!("firstorder {again}"));
    assert!(takes(&words(again)), "{again}");
    assert!(!said.to_string().contains("Secret"), "{said}");
}

/// A value of `--entries` that is no list of entries is refused before any call, with how to write one, and with nothing of it said back: neither a run nor a reason is ever guessed.
///
/// Scenario: `card proof` of the card `ABC-1` is run with a text that is no JSON, an empty list, a list of a text, and lists of an entry that says nothing, that says that something ran and that nothing did, whose run has no end, one that is none, or a commit cut short, and whose repository has no owner, each but the empty one holding `Secret`, against a server that answers nothing.
///
/// Expected behavior:
/// - each is refused `usage`, exit 2, naming `--entries`, by the sentence and the fix written here;
/// - each prints its card alone, offers `describe` alone, and holds no `Secret`;
/// - no call is made.
#[test]
fn a_value_that_is_no_list_of_entries_is_refused_before_any_call() {
    let refused = RefusedLine::new(
        (2, "usage"),
        "This line gives `--entries` a value that is no JSON list of the entries of a proof.",
        r#"Give `card proof` `--entries` a JSON list with an object for each repository, one at least, in one word of the line: its `repository`, as `owner/name`, and under `said` either `ran`, with the `commit` whole, the `command` and how it `ended`, `passed` or `failed`, as `[{"repository":"example/widgets","said":{"ran":{"commit":"4b825dc642cb6eb9a060e54bf8d69288fbee4904","command":"just verify","ended":"passed"}}}]`; or `not_run`, with the `reason` and, where there is one, the `commit`."#,
    )
    .detailing(json!({"argument": "--entries"}))
    .printing(json!({"card": "ABC-1"}));
    let of = |repository: &str, said: Value| json!([{"repository": repository, "said": said}]);
    let ran = |commit: &str, ended: &str| json!({"ran": {"commit": commit, "command": "Secret", "ended": ended}});
    let both = json!({"ran": ran(COMMIT, "passed")["ran"], "not_run": {"reason": "Secret"}});
    let widgets = "example/widgets";

    assert_refused_before_any_call(
        [
            json!("Secret"),
            json!([]),
            json!(["Secret"]),
            json!([{"repository": "example/Secret"}]),
            of(widgets, both),
            of(
                widgets,
                json!({"ran": {"commit": COMMIT, "command": "Secret"}}),
            ),
            of(widgets, ran(COMMIT, "skipped")),
            of(widgets, ran("4b825dc", "passed")),
            of("widgets", ran(COMMIT, "passed")),
        ]
        .map(|entries| {
            (
                format!("card proof ABC-1 --entries '{entries}'"),
                refused.clone(),
            )
        }),
    );
}

/// The command of a card's proof is met first by one person on a real repository, as those of its marks and of its asks are.
///
/// Scenario: `card proof` is looked for in the list of the commands.
///
/// Expected behavior:
/// - it is there, of the level 1.
#[test]
fn the_command_of_a_cards_proof_is_of_the_level_one() {
    let command = COMMANDS
        .iter()
        .find(|command| command.words == "card proof");

    assert_eq!(command.map(|command| command.level), Some(Level::One));
}
