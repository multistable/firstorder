// SPDX-License-Identifier: Apache-2.0
//! The four card commands, as the command line reads their words and prints what a stand-in server answers. HTTP itself is held by the host's tests.

use std::cell::RefCell;

use client::{Call, Filed, Response, Stop, Transport, found};
use firstorder_cli::{Program, run, takes};
use serde_json::{Value, json};
use wire::board::Committed;
use wire::{Code, Envelope, Refusal, Sample};

use firstorder_cli::testing::program;

/// A server that answers each call with the next of its answers, and keeps each call that it was given, written as JSON.
struct Recording {
    /// What it answers, in order.
    answers: RefCell<Vec<Result<Vec<u8>, Box<Stop>>>>,
    /// Each call, as JSON.
    calls: RefCell<Vec<Value>>,
}

impl Transport for Recording {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        let written = match *call {
            Call::Create { create, key } => json!({"create": create, "key": key.as_str()}),
            Call::Send {
                card,
                command,
                key,
                expect,
            } => {
                json!({"card": card, "command": command, "key": key.as_str(), "expect": expect})
            }
            Call::Read { card } => json!({"read": card}),
        };
        self.calls.borrow_mut().push(written);
        let unread = Stop {
            refusal: Box::new(Refusal::new(Code::Usage, "No envelope.")),
            fix: Some("Mend the address.".to_owned()),
        };
        let body = self.answers.borrow_mut().remove(0)?;
        Ok(Response { body, unread })
    }
}

/// Returns the server that answers `answers`, in their order.
fn recording(answers: Vec<Result<Vec<u8>, Box<Stop>>>) -> Recording {
    Recording {
        answers: RefCell::new(answers),
        calls: RefCell::new(Vec::new()),
    }
}

/// Returns the first of the samples of `T`.
fn sample<T: Sample>() -> T {
    T::samples().remove(0)
}

/// Returns the server's envelope that answers `result`.
fn answering<R: serde::Serialize>(result: R) -> Vec<u8> {
    serde_json::to_vec(&Envelope::answered("card", result, Vec::new())).unwrap()
}

/// Runs the words of `line` against `server`, with keys that make `k1`, and returns the exit status and the line printed, read as JSON.
fn answered(line: &str, server: &Recording) -> (u8, Value) {
    let words: Vec<_> = line.split_whitespace().map(Into::into).collect();
    let mut output = Vec::new();
    let program = Program {
        transport: server,
        ..program()
    };
    let exit = run(&program, &words, std::io::empty(), &mut output).unwrap();
    (exit, serde_json::from_slice(&output).unwrap())
}

/// `card create` creates the card whose id its key makes, under that key, by one call, and prints what the create wrote, whole, as the server wrote it, with its id and its key.
///
/// Scenario: `card create --title Flaky` runs with a new key `k1`, against a server that answers the create with what a command committed of the samples, with a field `newer` that a newer server wrote.
///
/// Expected behavior:
/// - the one call creates the card of the id that `k1` makes, titled `Flaky`, on no board named, under `k1`;
/// - the line printed is what the create wrote, `newer` with it, with the card's id and `k1` as its arguments, and `card show` of it to run first, then `card move`; exit 0.
#[test]
fn card_create_creates_the_card_of_its_key_and_prints_it() {
    let mut committed = serde_json::to_value(sample::<Committed>()).unwrap();
    committed["newer"] = json!({"what": "a field of a newer server"});
    let server = recording(vec![Ok(answering(committed.clone()))]);
    let card = "8606a6b6-44e6-8a90-b72b-d0ff8958d04a";

    let (exit, said) = answered("card create --title Flaky", &server);

    let created = json!({"create": {"id": card, "title": "Flaky", "tags": []}, "key": "k1"});
    assert_eq!(*server.calls.borrow(), [created]);
    assert_eq!(exit, 0);
    assert_eq!(said["ok"], true);
    assert_eq!(said["command"], "firstorder card create");
    assert_eq!(said["args"], json!({"card": card, "key": "k1"}));
    assert_eq!(said["result"], committed);
    let next: Vec<&str> = said["next_actions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|action| action["command"].as_str().unwrap())
        .collect();
    assert_eq!(
        next,
        [
            format!("firstorder card show {card}"),
            format!("firstorder card move {card} <role>")
        ]
    );
}

/// The same line sent again under the key that a run printed is the same command, byte for byte, and another key makes another.
///
/// Scenario: `card create --title Flaky --key k9` runs twice, and then with `--key k8`; and `card link` of a card to a pull runs under `k9` twice.
///
/// Expected behavior:
/// - the two creates under `k9` are the same command, under the same key;
/// - the create under `k8` names another card;
/// - the two links under `k9` are the same command.
#[test]
fn the_same_line_under_the_same_key_is_the_same_command() {
    let server = recording(
        (0..5)
            .map(|_| Ok(answering(sample::<Committed>())))
            .collect(),
    );
    let create = "card create --title Flaky --key k9";
    let linking = "card link ABC-1 --kind pull --address multistable/firstorder#12 --key k9";

    for line in [
        create,
        create,
        "card create --title Flaky --key k8",
        linking,
        linking,
    ] {
        answered(line, &server);
    }

    let calls = server.calls.borrow();
    let creates: Vec<&Value> = calls
        .iter()
        .filter(|call| call.get("create").is_some())
        .collect();
    let links: Vec<&Value> = calls
        .iter()
        .filter(|call| call.get("command").is_some())
        .collect();
    assert_eq!(creates.len(), 3);
    assert_eq!(creates[0].to_string(), creates[1].to_string());
    assert_ne!(creates[0]["create"]["id"], creates[2]["create"]["id"]);
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].to_string(), links[1].to_string());
}

/// A line whose words do not read is refused before any call: a role that is none is `usage`, a key that is none `bad_key`, and a revision expected that is none `usage`.
///
/// Scenario: `card move ABC-1 sideways`, `card move ABC-1 working --key café`, `card show` with no card, `card link ABC-1 --kind pull` with no target, `card move` expecting the revision 0, and `card link` expecting `+2`, run against a server that answers nothing.
///
/// Expected behavior:
/// - the role is refused `usage`, exit 2; the key `bad_key`, exit 6; the show and the link `usage`, exit 2; each revision expected `usage`, exit 2;
/// - the key's fix says to give `--key` a key that an earlier run printed, and each revision's to give `--expect` the revision that the card view shows;
/// - the key and each revision offer `describe` alone to run next, and never the same line, which no repeat mends;
/// - no call is made.
#[test]
fn a_line_whose_words_do_not_read_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let key = "Give `--key` a key that an earlier run printed";
    let expect = "Give `--expect` the revision of the card that you read";
    let lines = [
        ("card move ABC-1 sideways", "usage", 2, None),
        (
            "card move ABC-1 working --key café",
            "bad_key",
            6,
            Some(key),
        ),
        ("card show", "usage", 2, None),
        ("card link ABC-1 --kind pull", "usage", 2, None),
        (
            "card move ABC-1 working --expect 0",
            "usage",
            2,
            Some(expect),
        ),
        (
            "card link ABC-1 --kind pull --address example/widgets#12 --expect +2",
            "usage",
            2,
            Some(expect),
        ),
    ];

    for (line, code, status, fix) in lines {
        let (exit, said) = answered(line, &server);

        assert_eq!(
            (exit, said["error"]["code"].as_str()),
            (status, Some(code)),
            "{line}"
        );
        if let Some(fix) = fix {
            let given = said["fix"].as_str().unwrap_or_default();
            assert!(given.starts_with(fix), "{line}: {given}");
            let next: Vec<&str> = said["next_actions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|action| action["command"].as_str().unwrap())
                .collect();
            assert_eq!(next, ["firstorder describe"], "{line}");
        }
    }
    assert!(server.calls.borrow().is_empty());
}

/// A refusal is printed whole, a field that a newer server wrote inside it too, with the same line under its key to run first where trying again may help.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that nothing answered, and then against one that refuses it `no_such_move`, with a field `since` inside its error that this program does not know.
///
/// Expected behavior:
/// - the first is the transport's `away`, its sentence and its fix, exit 7, with `card move ABC-1 working --key k1` and then `describe` to run next;
/// - the second is the server's refusal, its sentence, `since` and its fix, exit 4, with `describe` alone to run next.
#[test]
fn a_refusal_is_printed_whole_with_the_line_to_run_again() {
    let away = Stop {
        refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
        fix: Some("Send it again under the same key.".to_owned()),
    };
    let refused = json!({
        "ok": false,
        "command": "move",
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [],
    });
    let server = recording(vec![
        Err(Box::new(away)),
        Ok(serde_json::to_vec(&refused).unwrap()),
    ]);
    let describe = json!({
        "command": "firstorder describe",
        "description": "Say what the program is, and the parts that it is made of.",
    });
    let again = json!({
        "command": "firstorder card move ABC-1 working --key k1",
        "description": "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    });
    let args = json!({"card": "ABC-1", "to": "working", "key": "k1"});

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "away", "class": "transient", "message": "Nothing answered.", "retryable": true},
        "fix": "Send it again under the same key.",
        "next_actions": [again, describe],
    });
    assert_eq!((exit, said), (7, expected));

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [describe],
    });
    assert_eq!((exit, said), (4, expected));
}

/// `card move` and `card link` send the revision of the card that `--expect` names, print it among their arguments, and offer it again in the line to run again.
///
/// Scenario: `card move ABC-1 working --expect 3 --key k5` and then `card link ABC-1 --kind pull --address example/widgets#12 --expect 3`, under a new key `k1`, run against a server that nothing answered.
///
/// Expected behavior:
/// - each call expects the revision 3, and each line prints `expect` 3 among its arguments;
/// - each is `away`, exit 7, and its first next action is the same line: the move's with `--expect 3 --key k5`, the link's with `--expect 3 --key k1`.
#[test]
fn move_and_link_send_the_revision_that_they_expect() {
    let away = || {
        Box::new(Stop {
            refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
            fix: Some("Send it again under the same key.".to_owned()),
        })
    };
    let server = recording(vec![Err(away()), Err(away())]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls.borrow();
    assert_eq!(calls.len(), 2);
    for call in calls.iter() {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 7);
    assert_eq!(linked.1["args"]["expect"], 3);
    assert_eq!(
        first(&linked.1),
        "firstorder card link ABC-1 --kind pull --address example/widgets#12 --expect 3 --key k1"
    );
}

/// A fix that says how to write the credentials file quotes a line that the program takes, its placeholders filled.
///
/// Scenario: the server is found with no variable, and no credentials file where the environment names no folder, none at a path, and one that is not read; the line that each fix quotes after `firstorder`, `<folder>` and `<path>` filled, is handed to `takes`.
///
/// Expected behavior:
/// - each fix quotes a line of `serve`, and the program takes each line.
#[test]
fn a_fix_that_writes_the_credentials_file_quotes_a_line_that_the_program_takes() {
    let path = "/home/ada/.config/firstorder/credentials.toml";
    let refused = [
        found(None, None, || Filed::Missing(None)),
        found(None, None, || Filed::Missing(Some(path.to_owned()))),
        found(None, None, || Filed::Unread {
            path: path.to_owned(),
            why: "it is a folder.".to_owned(),
        }),
    ];

    for found in refused {
        let fix = found.unwrap_err().fix.unwrap();
        let quoted = fix
            .split('`')
            .find(|span| span.starts_with("firstorder serve "))
            .unwrap_or_else(|| panic!("{fix}"));
        let filled = quoted.replace("<folder>", "policy").replace("<path>", path);
        let words: Vec<_> = filled.split_whitespace().skip(1).map(Into::into).collect();

        assert!(takes(&words), "{fix}");
    }
}

/// Returns the first next action of the line that `said` printed.
fn first(said: &Value) -> &str {
    said["next_actions"][0]["command"].as_str().unwrap()
}

/// A `card create` run with no `--key` that nothing answered offers to run first the same line under the key that the run made and printed, its board as typed and its words as placeholders, since no line that the program writes holds a card's words.
///
/// Scenario: `card create --title Flaky --body Words --board <board>` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card create --title <title> --body <body> --board <board> --key k1`.
#[test]
fn a_create_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let board = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let away = Stop {
        refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
        fix: Some("Send it again under the same key.".to_owned()),
    };
    let server = recording(vec![Err(Box::new(away))]);

    let (exit, said) = answered(
        &format!("card create --title Flaky --body Words --board {board}"),
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        format!("firstorder card create --title <title> --body <body> --board {board} --key k1")
    );
}

/// A `card link` run with no `--key` that nothing answered offers to run first the same line, its words as typed, under the key that the run made and printed.
///
/// Scenario: `card link ABC-1 --kind pull --address multistable/firstorder#12` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1`.
#[test]
fn a_link_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let away = Stop {
        refusal: Box::new(Refusal::new(Code::Away, "Nothing answered.")),
        fix: Some("Send it again under the same key.".to_owned()),
    };
    let server = recording(vec![Err(Box::new(away))]);

    let (exit, said) = answered(
        "card link ABC-1 --kind pull --address multistable/firstorder#12",
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        "firstorder card link ABC-1 --kind pull --address multistable/firstorder#12 --key k1"
    );
}
