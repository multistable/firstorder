// SPDX-License-Identifier: Apache-2.0
//! The card commands, as the command line reads their words and prints what a stand-in server answers. HTTP itself is held by the host's tests.

mod itself;
mod refused;
mod sent;
mod words;

use client::testing::{Answering, response};
use client::{Filed, Reach, Stop, found};
use firstorder_cli::{COMMANDS, Command, Program, takes};
use serde_json::{Value, json};
use wire::board::Committed;
use wire::{Code, Effect, Envelope, Sample};

use firstorder_cli::testing::{answered_json, describe_action, next_lines, program, words};

/// Returns the server that answers `answers`, in their order, each body with `usage` as what the client says where it is no envelope.
fn recording(answers: Vec<Result<Vec<u8>, Box<Stop>>>) -> Answering {
    let answers = answers.into_iter().map(|answer| answer.map(response));
    Answering::new(answers.collect())
}

/// Returns what the transport says of a call that nothing answered: `away`, with its fix.
fn nothing_answered() -> Stop {
    Stop::new(
        Code::Away,
        "Nothing answered.",
        "Send it again under the same key.",
    )
}

/// Returns the server's envelope that answers `result`.
fn answering<R: serde::Serialize>(result: R) -> Vec<u8> {
    serde_json::to_vec(&Envelope::answered("card", result, Vec::new())).unwrap()
}

/// Runs the words of `line` against `server`, with keys that make `k1`, and returns the exit status and the line printed, read as JSON. The tests of help and of the reader of words, beside this file, run their lines by it too.
pub(super) fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// `card create` creates the card whose id its key makes, under that key, by one call, and prints what the create wrote, whole, as the server wrote it, with its id and its key.
///
/// Scenario: `card create Flaky` runs with a new key `k1`, against a server that answers the create with what a command committed of the samples, with a field `newer` that a newer server wrote.
///
/// Expected behavior:
/// - the one call creates the card of the id that `k1` makes, titled `Flaky`, on no board named, under `k1`;
/// - the line printed is what the create wrote, `newer` with it, with the card's id and `k1` as its arguments, and `card show` of it to run first, then `card move`; exit 0.
#[test]
fn card_create_creates_the_card_of_its_key_and_prints_it() {
    let mut committed = serde_json::to_value(Committed::sample()).unwrap();
    committed["newer"] = json!({"what": "a field of a newer server"});
    let server = recording(vec![Ok(answering(committed.clone()))]);
    let card = "8606a6b6-44e6-8a90-b72b-d0ff8958d04a";

    let (exit, said) = answered("card create Flaky", &server);

    let created = json!({"create": {"id": card, "title": "Flaky", "tags": []}, "key": "k1"});
    assert_eq!(server.calls(), [created]);
    assert_eq!(exit, 0);
    assert_eq!(said["ok"], true);
    assert_eq!(said["command"], "firstorder card create");
    assert_eq!(said["args"], json!({"card": card, "key": "k1"}));
    assert_eq!(said["result"], committed);
    assert_eq!(
        next_lines(&said),
        [
            format!("firstorder card show {card}"),
            format!("firstorder card move {card} <role>")
        ]
    );
}

/// The same line sent again under the key that a run printed is the same command, byte for byte, and another key makes another.
///
/// Scenario: `card create Flaky --key k9` runs twice, and then with `--key k8`; and `card link` of a card to a pull runs under `k9` twice.
///
/// Expected behavior:
/// - the two creates under `k9` are the same command, under the same key;
/// - the create under `k8` names another card;
/// - the two links under `k9` are the same command.
#[test]
fn the_same_line_under_the_same_key_is_the_same_command() {
    let server = recording((0..5).map(|_| Ok(answering(Committed::sample()))).collect());
    let create = "card create Flaky --key k9";
    let linking = "card link ABC-1 --kind pull --address multistable/firstorder#12 --key k9";

    for line in [
        create,
        create,
        "card create Flaky --key k8",
        linking,
        linking,
    ] {
        answered(line, &server);
    }

    let calls = server.calls();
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

/// A line whose words do not read is refused before any call: a role that is none is `usage`, a key that is none `bad_key`, a revision expected that is none `usage`, and an id that is none `bad_ref`; and it offers the card of the line where its fix sends the caller to that card's view.
///
/// Scenario: `card move ABC-1 sideways`, `card move ABC-1 working --key café`, `card show` with no card, `card link ABC-1 --kind pull` with no target, `card move` expecting the revision 0, `card link` expecting `+2`, `card move` of the card `it's;ls`, which a shell would part, citing the comment `7`, and `card link ABC-1` to the card `7`, run against a server that answers nothing.
///
/// Expected behavior:
/// - the role is refused `usage`, exit 2; the key `bad_key`, exit 6; the show and the link `usage`, exit 2; each revision expected `usage`, exit 2; the comment and the card linked to `bad_ref`, exit 6;
/// - the key's fix says to give `--key` a key that an earlier run printed, and each revision's to give `--expect` the revision that the card view shows, the comment's to give `--cites` a comment's id on the card, and the card's to give `--card` the id of the card to link to;
/// - each revision and the comment offer `card show` of the card, one word of a shell, and then `describe`; the key and the card linked to, whose fix sends no one to the line's own card, offer `describe` alone; and none offers the same line, which no repeat mends;
/// - no call is made.
#[test]
fn a_line_whose_words_do_not_read_is_refused_before_any_call() {
    let server = recording(Vec::new());
    let key = "Give `--key` a key that an earlier run printed";
    let expect = "Give `--expect` the revision of the card that you read";
    let cites = "Give `--cites` the id of a comment on the card";
    let other = "Give `--card` the id of the card to link to";
    let describe = "firstorder describe";
    let alone: &[&str] = &[describe];
    let card: &[&str] = &["firstorder card show ABC-1", describe];
    let parted: &[&str] = &[r"firstorder card show 'it'\''s;ls'", describe];
    let lines = [
        ("card move ABC-1 sideways", "usage", 2, None),
        (
            "card move ABC-1 working --key café",
            "bad_key",
            6,
            Some((key, alone)),
        ),
        ("card show", "usage", 2, None),
        ("card link ABC-1 --kind pull", "usage", 2, None),
        (
            "card move ABC-1 working --expect 0",
            "usage",
            2,
            Some((expect, card)),
        ),
        (
            "card link ABC-1 --kind pull --address example/widgets#12 --expect +2",
            "usage",
            2,
            Some((expect, card)),
        ),
        (
            "card move it's;ls done --cites 7",
            "bad_ref",
            6,
            Some((cites, parted)),
        ),
        (
            "card link ABC-1 --kind duplicate --card 7",
            "bad_ref",
            6,
            Some((other, alone)),
        ),
    ];

    for (line, code, status, fix) in lines {
        let (exit, said) = answered(line, &server);

        assert_eq!(
            (exit, said["error"]["code"].as_str()),
            (status, Some(code)),
            "{line}"
        );
        if let Some((fix, next)) = fix {
            let given = said["fix"].as_str().unwrap_or_default();
            assert!(given.starts_with(fix), "{line}: {given}");
            assert_eq!(next_lines(&said), next, "{line}");
        }
    }
    assert_eq!(server.calls(), Vec::<Value>::new());
}

/// An answer that is no envelope, as a proxy's page, is refused as the client says of it, and none of it is printed.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that answers a page of HTML, of which the client says `usage`.
///
/// Expected behavior:
/// - the command prints the client's `usage`, its sentence and its fix, exit 2, with `describe` alone to run next;
/// - it prints the line's arguments and the run's key, and no word of the page.
#[test]
fn an_answer_that_is_no_envelope_is_refused_as_the_client_says() {
    let server = recording(vec![Ok(b"<html>Planned works</html>".to_vec())]);

    let (exit, said) = answered("card move ABC-1 working", &server);

    let refused = (&said["error"]["code"], &said["error"]["message"]);
    assert_eq!(refused, (&json!("usage"), &json!("No envelope.")));
    assert_eq!((exit, &said["fix"]), (2, &json!("Mend the address.")));
    assert_eq!(next_lines(&said), ["firstorder describe"]);
    let args = json!({"card": "ABC-1", "to": "working", "key": "k1"});
    assert_eq!(said["args"], args);
    assert!(!said.to_string().contains("Planned works"), "{said}");
}

/// A refusal is printed whole, a field that a newer server wrote inside it too, with the same line under its key to run first where trying again may help.
///
/// Scenario: `card move ABC-1 working` runs with the key `k1` against a server that nothing answered, and then against one that refuses it `no_such_move`, with a field `since` inside its error that this program does not know.
///
/// Expected behavior:
/// - the first is the transport's `away`, its sentence and its fix, exit 7, with `card move ABC-1 working --key k1` and then `describe` to run next;
/// - the second is the server's refusal, its sentence, `since` and its fix, exit 4, with `card show ABC-1` and then `describe` to run next, since its fix sends the caller to the card.
#[test]
fn a_refusal_is_printed_whole_with_the_line_to_run_again() {
    let refused = json!({
        "ok": false,
        "command": "move",
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [],
    });
    let server = recording(vec![
        Err(Box::new(nothing_answered())),
        Ok(serde_json::to_vec(&refused).unwrap()),
    ]);
    let again = json!({
        "command": "firstorder card move ABC-1 working --key k1",
        "description": "Move the card named after these words, by its id or the card's key, to the role named after it, citing the comment of `--cites` where it is given, expecting the card at the revision of `--expect` where it is given, under the command's key of `--key` or a new one that it prints, and give what the move wrote.",
    });
    let show = json!({
        "command": "firstorder card show ABC-1",
        "description": "Give the card named after these words, by its id or its key, as the server answers it.",
    });
    let args = json!({"card": "ABC-1", "to": "working", "key": "k1"});

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "away", "class": "transient", "message": "Nothing answered.", "retryable": true},
        "fix": "Send it again under the same key.",
        "next_actions": [again, describe_action()],
    });
    assert_eq!((exit, said), (7, expected));

    let (exit, said) = answered("card move ABC-1 working", &server);

    let expected = json!({
        "ok": false,
        "command": "firstorder card move",
        "args": args,
        "error": {"code": "no_such_move", "class": "conflict", "message": "The server's sentence.", "retryable": false, "since": 3},
        "fix": "The server's fix.",
        "next_actions": [show, describe_action()],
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
    let away = || Box::new(nothing_answered());
    let server = recording(vec![Err(away()), Err(away())]);

    let moved = answered("card move ABC-1 working --expect 3 --key k5", &server);
    let linked = answered(
        "card link ABC-1 --kind pull --address example/widgets#12 --expect 3",
        &server,
    );

    let calls = server.calls();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert_eq!(call["expect"], 3, "{call}");
    }
    assert_eq!(moved.0, 7);
    assert_eq!(moved.1["error"]["code"], "away");
    assert_eq!(moved.1["args"]["expect"], 3);
    assert_eq!(
        first(&moved.1),
        "firstorder card move ABC-1 working --expect 3 --key k5"
    );
    assert_eq!(linked.0, 7);
    assert_eq!(linked.1["error"]["code"], "away");
    assert_eq!(linked.1["args"]["expect"], 3);
    assert_eq!(
        first(&linked.1),
        "firstorder card link ABC-1 --kind pull --address example/widgets#12 --expect 3 --key k1"
    );
}

/// A fix that says how to write the credentials file quotes a line that the program takes as it is written.
///
/// Scenario: the server is found with no variable, and no credentials file where the environment names no folder, none at a path, and one that is not read; the line that each fix quotes after `firstorder` is handed to `takes`.
///
/// Expected behavior:
/// - each fix quotes the line of `up`, and the program takes it.
#[test]
fn a_fix_that_writes_the_credentials_file_quotes_a_line_that_the_program_takes() {
    let path = "/home/ada/.config/firstorder/credentials.toml";
    let refused = [
        found(None, None, || Filed::Missing(None)),
        found(None, None, || Filed::Missing(Some(path.to_owned()))),
        found(None, None, || Filed::Unread {
            path: Reach::Reached(path.to_owned()),
            why: "it is a folder.".to_owned(),
        }),
    ];

    for found in refused {
        let fix = found.unwrap_err().fix.unwrap();
        let quoted = fix
            .split('`')
            .find_map(|span| span.strip_prefix("firstorder "));

        assert_eq!(quoted, Some("up"), "{fix}");
        assert!(takes(&words("up")), "{fix}");
    }
}

/// Returns the first next action of the line that `said` printed.
fn first(said: &Value) -> &str {
    said["next_actions"][0]["command"].as_str().unwrap()
}

/// A `card create` run with no `--key` that nothing answered offers to run first the same line under the key that the run made and printed, its board as typed and its words as placeholders, since no line that the program writes holds a card's words.
///
/// Scenario: `card create Flaky --body Words --board <board>` runs with no key, against a server that nothing answered; the run makes the key `k1`.
///
/// Expected behavior:
/// - it is `away`, with `k1` printed under `args`;
/// - its first next action is `card create <title> --body <body> --board <board> --key k1`.
#[test]
fn a_create_that_nothing_answered_is_run_again_under_the_key_that_it_made() {
    let board = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

    let (exit, said) = answered(
        &format!("card create Flaky --body Words --board {board}"),
        &server,
    );

    assert_eq!(exit, 7);
    assert_eq!(said["args"]["key"], "k1");
    assert_eq!(
        first(&said),
        format!("firstorder card create <title> --body <body> --board {board} --key k1")
    );
}

/// A title that opens with `--` is read as a flag, so `card create` refuses it before any call, and its refusal and what it says of itself name the way to give one: by an edit of the card made with another title.
///
/// Scenario: `card create` is given the one word `--force is ignored`, and then `card edit ABC-1` the same word after `--title`, by a program whose server keeps each call that it is given; and `card create` is described.
///
/// Expected behavior:
/// - the create is refused `usage`, exit 2, as a flag that it does not take, with a fix that, whole, names its flags and then `card edit --title`, and calls nothing;
/// - the edit sends the title whole, by the one call;
/// - what `describe` says of `card create` holds that such a title is refused, and `card edit --title`.
#[test]
fn a_title_that_opens_with_two_dashes_is_given_by_an_edit() {
    let title = "--force is ignored";
    let server = recording(vec![Ok(answering(Committed::sample()))]);
    let program = Program {
        transport: &server,
        ..program()
    };
    let given = |line: &str| {
        let mut line = words(line);
        line.push(title.into());
        answered_json(&program, &line, std::io::empty()).unwrap()
    };

    let (refused, created) = given("card create");
    let before = server.calls().len();
    let (edited, _) = given("card edit ABC-1 --title");
    let (_, described) = answered("describe card create", &server);

    assert_eq!(
        (refused, &created["error"]["code"]),
        (2, &json!("usage")),
        "{created}"
    );
    assert_eq!(created["error"]["details"]["flag"], "--force");
    assert_eq!(
        created["fix"],
        "Give `card create` no flag but `--body`, `--board` or `--key`; give a title that opens with `--` by `card edit --title`, once the card is created with another."
    );
    assert_eq!(before, 0);
    assert_eq!(edited, 0);
    let calls = server.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["command"]["args"], json!({ "title": title }));
    let says = described["result"]["command"]["says"].as_str().unwrap();
    assert!(
        says.contains("opens with `--`") && says.contains("`card edit --title`"),
        "{says}"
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
    let server = recording(vec![Err(Box::new(nothing_answered()))]);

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

/// What a card command writes cannot be undone: no later command always puts it back whole. No command of the list takes a card or a link away, and a move may accept, decline or withdraw its card or give it an engineer, which a move back leaves standing. An edit may give a card its first type, and an assignment its first engineer, and no command takes either away; a hand back gives a card to the program alone, and a take to its caller alone, whoever held it before; a reopen takes a closed card to working or intake, whichever role it left, and a move back to its role puts it back, but may give an engineer to a card that had none; and a card closed again after a reopen is closed at a new time. The program's test of a served card shows the edit's, and where a reopen takes a closed card.
///
/// Scenario: each command of the list whose words open with `card`, and whose effect is not that it reads, is read for whether it declares that it can be undone.
///
/// Expected behavior:
/// - there is one at least;
/// - each declares that what it does cannot be undone.
#[test]
fn what_a_card_command_writes_cannot_be_undone() {
    let writing: Vec<&Command> = COMMANDS
        .iter()
        .filter(|command| command.words.starts_with("card ") && command.effect != Effect::Reads)
        .collect();

    assert!(!writing.is_empty());
    for command in writing {
        assert!(!command.reversible, "{}", command.words);
    }
}
