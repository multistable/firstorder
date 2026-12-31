// SPDX-License-Identifier: Apache-2.0
//! The commands of a card's evidence, `card note`, `card check`, `card waive` and `card proof`: what each sends, what each refuses before any call, and what the server refuses of a waiver to a laptop's token.

use firstorder_cli::testing::{next_lines, words};
use firstorder_cli::{COMMANDS, takes};
use serde_json::{Value, json};
use wire::Level;

use super::itself::published;
use super::{
    RefusedLine, answered, assert_refused_before_any_call, assert_sends, first, nothing_answered,
    recording,
};

/// The id of a comment on the card.
const COMMENT: &str = "0190f7a0-1d2b-7c3d-8e4f-5a6b7c8d9e0f";

/// The commit that a proof's runs were on.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Each command of a card's evidence sends, by one call, the board's command that its line says, with each argument that the line gives, and prints the line but for a card's words.
///
/// Scenario: a note under the key `k2` and at the revision 3; a check that failed, with every flag, at the revision 4, and one that passed, with its name and its state alone; and a waiver that cites a comment, under the key `k3`, and one that cites none, each of the card `ABC-1`, run against a server that answers each with what a command committed. Each note's text, check's detail and waiver's reason holds `Secret`. A line that gives no key makes `k1`.
///
/// Expected behavior:
/// - each makes one call: its card, the board's command with the arguments of its line and no other, its key, and the revision expected, or none; a check and a waiver are said of the card itself;
/// - each prints its card, its arguments and its key, exits 0, and offers `card show` of its card first;
/// - no answer holds `Secret`.
#[test]
fn a_command_of_a_cards_evidence_sends_what_its_line_says() {
    let more = "https://example.com/checks/1";
    let lines = [
        (
            "card note ABC-1 --text Secret1 --expect 3 --key k2".to_owned(),
            json!({"command": "note", "args": {"text": "Secret1"}}),
            ("k2", json!(3)),
            json!({"card": "ABC-1", "expect": 3, "key": "k2"}),
        ),
        (
            format!(
                "card check ABC-1 --check acceptance/1 --state failed --detail Secret2 --url {more} --expect 4"
            ),
            json!({"command": "check", "args": {"check": "acceptance/1", "subject": "card", "state": "failed", "detail": "Secret2", "url": more}}),
            ("k1", json!(4)),
            json!({"card": "ABC-1", "check": "acceptance/1", "state": "failed", "url": more, "expect": 4, "key": "k1"}),
        ),
        (
            "card check --state passed --check acceptance/1 ABC-1".to_owned(),
            json!({"command": "check", "args": {"check": "acceptance/1", "subject": "card", "state": "passed"}}),
            ("k1", Value::Null),
            json!({"card": "ABC-1", "check": "acceptance/1", "state": "passed", "key": "k1"}),
        ),
        (
            format!(
                "card waive ABC-1 --check acceptance/2 --reason Secret3 --cites {COMMENT} --key k3"
            ),
            json!({"command": "waive", "args": {"check": "acceptance/2", "subject": "card", "reason": "Secret3", "cites": COMMENT}}),
            ("k3", Value::Null),
            json!({"card": "ABC-1", "check": "acceptance/2", "cites": COMMENT, "key": "k3"}),
        ),
        (
            "card waive ABC-1 --check acceptance/2 --reason Secret4 --expect 5".to_owned(),
            json!({"command": "waive", "args": {"check": "acceptance/2", "subject": "card", "reason": "Secret4"}}),
            ("k1", json!(5)),
            json!({"card": "ABC-1", "check": "acceptance/2", "expect": 5, "key": "k1"}),
        ),
    ];

    assert_sends(lines);
}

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

/// A command of a card's evidence that nothing answered is offered again as it was typed, under the key that the run made, but for a card's words, whose places placeholders hold; and the program takes the line that it offers.
///
/// Scenario: `card note`, `card check` with a detail and an address, `card waive` with a citation, and `card proof` of one repository where nothing ran, each of the card `ABC-1` and with no key, run against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - each is `away`, exit 7, and its first next action is the same line with a placeholder for each of the text, the detail, the reason and the entries, and with `--key k1`;
/// - the program takes that line, by its words after the program's name;
/// - what each prints holds `Secret` nowhere.
#[test]
fn a_command_of_a_cards_evidence_is_offered_again_without_its_words() {
    let lines = [
        (
            "card note ABC-1 --text Secret".to_owned(),
            "card note ABC-1 --text <text> --key k1".to_owned(),
        ),
        (
            "card check ABC-1 --check acceptance/1 --state failed --detail Secret --url https://example.com/checks/1".to_owned(),
            "card check ABC-1 --check acceptance/1 --state failed --detail <detail> --url https://example.com/checks/1 --key k1".to_owned(),
        ),
        (
            format!("card waive ABC-1 --check acceptance/2 --reason Secret --cites {COMMENT}"),
            format!("card waive ABC-1 --check acceptance/2 --reason <reason> --cites {COMMENT} --key k1"),
        ),
        (
            r#"card proof ABC-1 --entries [{"repository":"example/site","said":{"not_run":{"reason":"Secret"}}}]"#.to_owned(),
            "card proof ABC-1 --entries <entries> --key k1".to_owned(),
        ),
    ];

    for (line, again) in lines {
        let server = recording(vec![Err(Box::new(nothing_answered()))]);

        let (exit, said) = answered(&line, &server);

        let code = &said["error"]["code"];
        assert_eq!((exit, code), (7, &json!("away")), "{line}");
        assert_eq!(first(&said), format!("firstorder {again}"), "{line}");
        assert!(takes(&words(&again)), "{again}");
        assert!(!said.to_string().contains("Secret"), "{line}: {said}");
    }
}

/// A check that a line names by an empty name, and a comment that it cites by no id, are refused before any call, with what to give in their place.
///
/// Scenario: `card check` and `card waive` of the card `ABC-1`, each with an empty name for its check and a card's words that hold `Secret`; and `card waive` that cites `s3cret`, which is no id, each run against a server that answers nothing.
///
/// Expected behavior:
/// - each empty name is refused `bad_ref`, exit 6, with a fix that names `--check`, and prints its arguments but a card's words;
/// - the comment is a wrong line, `usage`, exit 2, with its flag and `a UUID` under `argument` and `written`, by a sentence that names the flag alone and a fix that says where the card's view gives such an id, and prints no argument;
/// - each offers `describe` alone, and holds neither `s3cret` nor `Secret`;
/// - no call is made.
#[test]
fn a_check_that_a_line_does_not_name_is_refused_before_any_call() {
    let unnamed = RefusedLine::new(
        (6, "bad_ref"),
        "A check's name is never empty.",
        "Give `--check` the name of a check, as `acceptance/1`.",
    );
    let checked = json!({"card": "ABC-1", "check": "", "state": "passed"});

    assert_refused_before_any_call([
        (
            "card check ABC-1 --check '' --state passed --detail Secret",
            unnamed.clone().printing(checked),
        ),
        (
            "card waive ABC-1 --check '' --reason Secret",
            unnamed.printing(json!({"card": "ABC-1", "check": ""})),
        ),
        (
            "card waive ABC-1 --check acceptance/2 --reason Secret --cites s3cret",
            RefusedLine::unwritten(
                "card waive",
                "--cites",
                "a UUID",
                ", as `card show` of the card gives it under `comments`",
            ),
        ),
    ]);
}

/// A value of `--entries` that is no list of entries is refused before any call, with how to write one, and with nothing of it said back: neither a run nor a reason is ever guessed, and nothing that an entry says is dropped.
///
/// Scenario: `card proof` of the card `ABC-1` is run with a text that is no JSON, an empty list, a list of a text, and lists of an entry that says nothing, that says that something ran and that nothing did, whose run has no end, one that is none, or a commit cut short, and whose repository has no owner; then with a run that says beside its end that a part was skipped, and with a reason beside a commit whose name is misspelt, `comit`. Each but the empty list holds `Secret`, and the server answers nothing.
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
        r#"Give `card proof` `--entries` a JSON list with an object for each repository, one at least, in one word of the line: its `repository`, as `owner/name`, and under `said` either `ran`, with the `commit` whole, the `command` and how it `ended`, `passed` or `failed`, as `[{"repository":"example/widgets","said":{"ran":{"commit":"4b825dc642cb6eb9a060e54bf8d69288fbee4904","command":"just verify","ended":"passed"}}}]`; or `not_run`, with the `reason` and, where there is one, the `commit`. An entry holds nothing beside these."#,
    )
    .detailing(json!({"argument": "--entries"}))
    .printing(json!({"card": "ABC-1"}));
    let of = |repository: &str, said: Value| json!([{"repository": repository, "said": said}]);
    let ran = |commit: &str, ended: &str| json!({"ran": {"commit": commit, "command": "Secret", "ended": ended}});
    let both = json!({"ran": ran(COMMIT, "passed")["ran"], "not_run": {"reason": "Secret"}});
    let mut in_part = ran(COMMIT, "passed");
    in_part["ran"]["skipped"] = json!(["the browser suite"]);
    let misspelt = json!({"not_run": {"reason": "Secret", "comit": COMMIT}});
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
            of(widgets, in_part),
            of(widgets, misspelt),
        ]
        .map(|entries| {
            (
                format!("card proof ABC-1 --entries '{entries}'"),
                refused.clone(),
            )
        }),
    );
}

/// Where a check may stand, on the command line, is what the contract of the board's commands publishes, and a check is said of the card alone there: a state or a subject that the language gains, and that the command does not take, fails here.
///
/// Scenario: the contract is read for the known states of a check, and for what one is said of; `card check` is asked with each state; and then it is run with `Secret`, which is none, against a server that answers nothing.
///
/// Expected behavior:
/// - the program takes each state of the contract;
/// - `Secret` is refused `usage`, exit 2, by a sentence and a fix that name the flag, with the contract's states and no other under `valid`, in the contract's order, and is not said back;
/// - a check is said of `card`, and of nothing else;
/// - no call is made.
#[test]
fn where_a_check_may_stand_is_what_the_contract_publishes() {
    let states = published("CheckState")["examples"].clone();
    let server = recording(Vec::new());
    let line = "card check ABC-1 --check acceptance/1 --state";

    assert_ne!(states, json!([]));
    for state in states.as_array().unwrap() {
        let line = format!("{line} {}", state.as_str().unwrap());
        assert!(takes(&words(&line)), "{line}");
    }
    let (exit, said) = answered(&format!("{line} Secret"), &server);

    let error = &said["error"];
    let refused = RefusedLine::outside("card check", "--state", &states);
    assert_eq!((exit, &error["code"]), (2, &json!("usage")), "{said}");
    assert_eq!(error["message"], refused.message, "{said}");
    assert_eq!(error["details"], refused.details, "{said}");
    assert_eq!(said["fix"], refused.fix, "{said}");
    assert!(!said.to_string().contains("Secret"), "{said}");
    assert_eq!(published("Subject")["examples"], json!(["card"]));
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// A waiver under a laptop's token is the server's to refuse, and is refused with who may: the command sends it as any other, judges nothing of it, and prints the refusal whole; and what it says of itself, before it runs, says so too.
///
/// Scenario: `card waive ABC-1` of a check, for the reason `Secret`, runs against a server that refuses it as access's check refuses a laptop's token a person's own act: `person_only`, for `card.waive`, with the fix that leaves it to a person; and `card waive` is described.
///
/// Expected behavior:
/// - the server is called once, with the waiver;
/// - the command exits 4 with the server's code, sentence, permission and fix, as the server wrote them, and offers `describe` alone, since no repeat mends it and the card's view would not;
/// - what it prints holds no `Secret`;
/// - what `describe` says of `card waive` holds that it is a person's own act and that a laptop's token is refused it.
#[test]
fn a_waiver_under_a_laptops_token_is_refused_by_the_server_with_who_may() {
    let error = json!({
        "code": "person_only",
        "class": "forbidden",
        "message": "Only a person may do this, never an agent: `card.waive` is a person's own act.",
        "retryable": false,
        "details": {"permission": "card.waive"},
    });
    let fix = "Leave it to a person, in a session of their own.";
    let refused =
        json!({"ok": false, "command": "waive", "error": error, "fix": fix, "next_actions": []});
    let server = recording(vec![Ok(serde_json::to_vec(&refused).unwrap())]);

    let (exit, said) = answered(
        "card waive ABC-1 --check acceptance/2 --reason Secret",
        &server,
    );
    let (_, described) = answered("describe card waive", &server);

    let sent = json!({"command": "waive", "args": {"check": "acceptance/2", "subject": "card", "reason": "Secret"}});
    let call = json!({"card": "ABC-1", "command": sent, "key": "k1", "expect": null});
    assert_eq!(server.calls(), [call]);
    assert_eq!((exit, &said["error"]), (4, &error), "{said}");
    assert_eq!(said["fix"], fix, "{said}");
    assert_eq!(next_lines(&said), ["firstorder describe"], "{said}");
    assert!(!said.to_string().contains("Secret"), "{said}");
    let says = described["result"]["command"]["says"].as_str().unwrap();
    for told in ["a person's own act", "a laptop's token is refused it"] {
        assert!(says.contains(told), "{told}: {says}");
    }
}

/// The commands of a card's evidence are met first by one person on a real repository, as those of its marks and of its asks are.
///
/// Scenario: `card note`, `card check`, `card waive` and `card proof` are looked for in the list of the commands.
///
/// Expected behavior:
/// - each is there, of the level 1.
#[test]
fn the_commands_of_a_cards_evidence_are_of_the_level_one() {
    for words in ["card note", "card check", "card waive", "card proof"] {
        let command = COMMANDS.iter().find(|command| command.words == words);

        let level = command.map(|command| command.level);
        assert_eq!(level, Some(Level::One), "{words}");
    }
}
