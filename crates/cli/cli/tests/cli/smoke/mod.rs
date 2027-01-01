// SPDX-License-Identifier: Apache-2.0
//! `smoke` as the command line walks a card: which line of the card's log passes a step, how long it waits for one, what ends the walk, and that the card is closed whatever the end was. The server is a stand-in of [`server`], and the time is one that passes only as the command rests. The walk over a served program is held by the built program's tests, in `crates/hosts/firstorder/`.

mod again;
mod kept;
mod lasting;
mod server;
mod turns;

use std::io::{self, ErrorKind, Write};

use client::Transport;
use firstorder_cli::testing::{self, Rests, program, words};
use firstorder_cli::{Pace, Program, run};
use serde_json::{Value, json};
use wire::Code;

use server::{BEFORE, CARD, Keyed, Server, line, played};

/// The line that each test walks a card by.
const LINE: &str = "smoke --board smoke --pool scripted";

/// Walks a card by `typed` over `server`, with a time that asks the program to end after `before` rests, where it is given, and returns the exit status, each line said before the answer, and the answer.
fn walked(typed: &str, server: &Server, before: Option<u32>) -> (u8, Vec<Value>, Value) {
    paced(typed, server, &Rests { before })
}

/// Walks a card by `typed` over `server`, in the time that `pace` counts, and returns what [`walked`] does.
fn paced(typed: &str, server: &dyn Transport, pace: &dyn Pace) -> (u8, Vec<Value>, Value) {
    let program = Program {
        transport: server,
        keys: &Keyed::default(),
        pace,
        ..program()
    };
    let (exit, text) = testing::answered(&program, typed, io::empty()).unwrap();
    let mut lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let answer = lines.pop().unwrap();
    (exit, lines, answer)
}

/// Returns what the refusal `answer` says of the walk: its code, its reason, the steps seen, and the line by which the card was closed; each empty where the answer is no refusal.
fn failed(answer: &Value) -> (&str, &str, Vec<&str>, Option<u64>) {
    let error = &answer["error"];
    let details = &error["details"];
    let steps = details["steps"].as_array().into_iter().flatten();
    (
        error["code"].as_str().unwrap_or_default(),
        error["reason"].as_str().unwrap_or_default(),
        steps
            .map(|walked| walked["step"].as_str().unwrap_or_default())
            .collect(),
        details["closed"].as_u64(),
    )
}

/// A walk passes each step by its line, says it as it comes, and closes the card that it created.
///
/// Scenario: the server gives the card's lines over five reads, one of them with none; the attempt is heard to run, line 104, before its claim is written, line 105; and the close writes line 109.
///
/// Expected behavior:
/// - it exits 0, and says six steps as their lines came, each with its line and the time since the creation by the lines' own times;
/// - it answers the card, the first turn and attempt, the pool, and the six steps in the walk's order, with the feed of the card to run next;
/// - it created one card on the board `smoke`, read the feed on from the line before the create's, each time from the end of the page before, and closed the card as answered, under a key of its own.
#[test]
fn a_walk_passes_each_step_by_its_line_and_closes_its_card() {
    let server = Server::giving([
        played(&["created"]),
        played(&["begun"]),
        Vec::new(),
        played(&["started", "claimed"]),
        played(&["ended"]),
        vec![line(109, "card.closed", json!({"how": "answer"}))],
    ]);

    let (exit, said, answer) = walked(LINE, &server, None);

    let step = |step: &str, seq: u64, after_ms: u64| json!({"step": step, "seq": seq, "after_ms": after_ms});
    let (created, begun) = (step("created", 101, 0), step("begun", 103, 20));
    let (started, claimed) = (step("started", 104, 30), step("claimed", 105, 40));
    let (ended, closed) = (step("ended", 108, 70), step("closed", 109, 80));
    let came = [&created, &begun, &started, &claimed, &ended, &closed];
    let saying = came.map(|step| {
        let mut said = step.clone();
        said["said"] = json!("step");
        said
    });
    assert_eq!(exit, 0, "{answer}");
    assert_eq!(said, saying);
    assert_eq!(
        answer["result"],
        json!({
            "card": *CARD,
            "turn": 1,
            "attempt": 1,
            "pool": "scripted",
            "steps": [created, begun, claimed, started, ended, closed],
        })
    );
    assert_eq!(
        answer["args"],
        json!({"board": "smoke", "pool": "scripted", "card": *CARD})
    );
    let feed = format!("firstorder feed --card {}", *CARD);
    assert_eq!(testing::next_lines(&answer), [feed.as_str()]);
    let made = server.creates();
    let of = (&made[0]["key"], &made[0]["create"]["board"]);
    assert_eq!((made.len(), of), (1, (&json!("k1"), &json!("smoke"))));
    let sent = server.closes();
    let how = (&sent[0]["key"], &sent[0]["command"]["args"]["how"]);
    assert_eq!((sent.len(), how), (1, (&json!("k2"), &json!("answer"))));
    assert_eq!(server.feeds(), [BEFORE, 101, 103, 103, 105, 108]);
}

/// A line passes a step only where it is the walk's own: of its card, of a command that it sent, and of the first attempt of the card's first turn. Time alone passes none.
///
/// Scenario: the lines up to a step are given, and then in the place of that step's line one that is not the walk's: another command's create; another turn's start; a claim, a start and an end of another attempt; those of another turn; the step's own line of another card; a line of a kind that no program knows; and a close that the walk did not send. Each walk may wait for 3 seconds.
///
/// Expected behavior:
/// - each fails `smoke_failed`, exit 6, with the step as its reason, and has seen no step but those before it.
#[test]
fn a_line_that_is_not_the_walks_own_passes_no_step() {
    let of = |turn: u32, attempt: u32| json!({"turn": turn, "attempt": attempt});
    let claim = |turn: u32, attempt: u32| json!({"turn": turn, "attempt": attempt, "pool": "scripted", "runner": "r"});
    let end = |turn: u32, attempt: u32| json!({"turn": turn, "attempt": attempt, "how": "completed", "spend": {"usd_micros": 0}});
    let begin =
        |turn: u32| json!({"turn": turn, "session": 1, "kind": "investigate", "occasion": "first"});
    let others = |step: &str| {
        let mut line = played(&[step]).remove(0);
        line["card"] = json!("00000000-0000-4000-8000-000000000099");
        line
    };
    let mut unasked = played(&["created"]).remove(0);
    unasked["seq"] = json!(103);
    let runs = [
        ("created", 0, unasked),
        ("created", 0, others("created")),
        ("begun", 1, line(103, "turn.started", begin(2))),
        ("begun", 1, line(103, "card.newer", json!({}))),
        ("begun", 1, others("begun")),
        ("claimed", 2, line(105, "attempt.claimed", claim(1, 2))),
        ("claimed", 2, line(105, "attempt.claimed", claim(2, 1))),
        ("claimed", 2, others("claimed")),
        ("started", 3, line(106, "attempt.started", of(1, 2))),
        ("started", 3, line(106, "attempt.started", of(2, 1))),
        ("started", 3, others("started")),
        ("ended", 4, line(108, "turn.ended", end(1, 2))),
        ("ended", 4, line(108, "turn.ended", end(2, 1))),
        ("ended", 4, others("ended")),
        (
            "closed",
            5,
            line(108, "card.closed", json!({"how": "answer"})),
        ),
    ];

    for (step, before, line) in runs {
        let names = ["created", "begun", "claimed", "started", "ended"];
        let mut lines = played(&names[..before]);
        lines.push(line.clone());
        let server = Server::giving([lines]);

        let (exit, _, answer) = walked(&format!("{LINE} --within 3"), &server, None);

        let seen = names[..before].to_vec();
        assert_eq!(
            (exit, failed(&answer)),
            (6, ("smoke_failed", step, seen, Some(109))),
            "{line}"
        );
    }
}

/// A line that shows that the walk cannot pass ends it at once, and the card is closed in words that say why.
///
/// Scenario: a walk whose turn began meets a claim by another pool; one whose attempt was claimed meets its loss; and one whose attempt runs meets its turn's end by a stop, its end as failed, and its end as completed with 5 millionths of a dollar spent.
///
/// Expected behavior:
/// - each fails `smoke_failed`, exit 6, with its own reason, the steps seen before the line, and the line by which the card was closed;
/// - each read the feed once, and sent one close, whose words hold the reason;
/// - each says what it found: the other pool, how the attempt was lost, how the turn ended, or what it spent;
/// - the fix after another pool's claim names the organisation's first pool, and the one after a spend the whole organisation, since that pool takes the cards of every board.
#[test]
fn a_line_that_fails_the_walk_ends_it_at_once() {
    let end = |how: &str, spent: u64| {
        let end = json!({"turn": 1, "attempt": 1, "how": how, "spend": {"usd_micros": spent}});
        line(108, "turn.ended", end)
    };
    let claim = json!({"turn": 1, "attempt": 1, "pool": "real", "runner": "r"});
    let lost = json!({"turn": 1, "attempt": 1, "how": "never_started"});
    let runs = [
        (
            2,
            line(105, "attempt.claimed", claim),
            "other_pool",
            "`real`",
        ),
        (
            3,
            line(106, "attempt.lost", lost),
            "lost",
            "`never_started`",
        ),
        (4, end("stopped", 0), "ended_otherwise", "`stopped`"),
        (4, end("failed", 7), "ended_otherwise", "`failed`"),
        (4, end("completed", 5), "spent", "spent 5 millionths"),
    ];

    for (before, line, reason, found) in runs {
        let names = ["created", "begun", "claimed", "started"];
        let mut lines = played(&names[..before]);
        lines.push(line);
        let server = Server::giving([lines]);

        let (exit, said, answer) = walked(LINE, &server, None);

        let seen = names[..before].to_vec();
        assert_eq!(
            (exit, failed(&answer)),
            (6, ("smoke_failed", reason, seen, Some(109)))
        );
        assert_eq!(said.len(), before, "{reason}");
        assert_eq!(server.feeds(), [BEFORE], "{reason}");
        let closes = server.closes();
        let words = closes[0]["command"]["args"]["words"].as_str().unwrap();
        assert!(closes.len() == 1 && words.contains(reason), "{closes:?}");
        let message = answer["error"]["message"].as_str().unwrap();
        assert!(message.contains(found), "{message}");
        let fix = answer["fix"].as_str().unwrap();
        let whose = match reason {
            "other_pool" => "the organisation's first pool, which takes the cards of every board",
            "spent" => "no card in this organisation, on any board",
            _ => "ask whoever runs the pool",
        };
        assert!(fix.to_lowercase().contains(whose), "{fix}");
    }
}

/// A step that does not come fails the walk once its longest wait is past, counted from the step before it, and the refusal says why it may not have come and whom to ask.
///
/// Scenario: a server gives the lines of a walk up to a step, and then none, for each of the six steps; and one whose turn does not begin is walked with `--within 5`, and with `--within 600`.
///
/// Expected behavior:
/// - each fails `smoke_failed`, exit 6, with the step as its reason, once it waited 30, 60, 300, 300, 120 and 10 seconds, with the card closed;
/// - the four steps whose lines the engine alone writes are said with a stopped engine among their causes, and the operator in their fixes; the start with its machine and its image; and the end with a real agent, and no more cards in the organisation;
/// - the turn that does not begin is said with its three causes, and its fix names an admin and the operator;
/// - `--within 5` ends the wait after 5 seconds, and is said to have cut it, with the same three causes and too few seconds as a fourth, and with the same fix before more seconds are named; `--within 600` leaves it whole.
#[test]
fn a_step_that_does_not_come_fails_the_walk_at_its_longest_wait() {
    let names = ["created", "begun", "claimed", "started", "ended", "closed"];
    let waits = [30, 60, 300, 300, 120, 10];
    for (before, (step, wait)) in names.into_iter().zip(waits).enumerate() {
        let server = Server::giving([played(&names[..before])]);

        let (exit, _, answer) = walked(LINE, &server, None);

        assert_eq!(
            (exit, failed(&answer)),
            (
                6,
                ("smoke_failed", step, names[..before].to_vec(), Some(109))
            )
        );
        let message = answer["error"]["message"].as_str().unwrap();
        let said = format!("The step `{step}` did not come within {wait} seconds: ");
        assert!(message.starts_with(&said), "{message}");
        let (causes, fixes): (&[&str], &[&str]) = match step {
            "begun" | "claimed" => (&["engine"], &["whether the engine runs"]),
            "started" => (
                &["engine", "a machine", "its image"],
                &["whether the engine runs", "a machine and the image"],
            ),
            "ended" => (
                &["engine", "a real agent"],
                &["whether the engine runs", "no card in this organisation"],
            ),
            _ => (&[], &[]),
        };
        let fix = answer["fix"].as_str().unwrap();
        assert!(
            causes.iter().all(|cause| message.contains(cause)),
            "{message}"
        );
        assert!(fixes.iter().all(|asked| fix.contains(asked)), "{fix}");
    }

    let late = |within: &str| {
        let server = Server::giving([played(&["created"])]);
        let (_, _, answer) = walked(&format!("{LINE}{within}"), &server, None);
        (server.feeds().len(), answer)
    };
    let ((whole, begun), (cut, short), (longer, _)) =
        (late(""), late(" --within 5"), late(" --within 600"));
    assert_eq!(
        begun["error"]["message"],
        "The step `begun` did not come within 60 seconds: the organisation has no pool, or is paused, or its engine is stopped."
    );
    assert_eq!(
        begun["fix"],
        "Ask an admin of the organisation whether it has a pool and is not paused, and its operator whether the engine runs."
    );
    assert_eq!(
        short["error"]["message"],
        "The step `begun` did not come within the 5 seconds that `--within` left it, of the 60 that it may take: the organisation has no pool, or is paused, or its engine is stopped; or those seconds were too few."
    );
    assert_eq!(
        short["fix"],
        "Ask an admin of the organisation whether it has a pool and is not paused, and its operator whether the engine runs. Only then give `--within` more seconds, or leave it out, and only where the pool plays scripted turns."
    );
    assert_eq!((whole, cut, longer), (whole, whole - 55, whole));
}

/// A walk that is asked to end closes its card, and never passes, and so does one whose lines cannot be written.
///
/// Scenario: a walk whose turn began is asked to end at its third rest; another is, on a server that does not answer its close; and the output of a third takes no byte, since its disk is full.
///
/// Expected behavior:
/// - the first fails `smoke_failed`, exit 6, `interrupted`, with the two steps that it saw and its card closed by one close;
/// - the second sent its close once, says no line that closed the card, and offers first to close it;
/// - the third ends with the output's own failure, having read the feed once and closed its card.
#[test]
fn a_walk_that_is_asked_to_end_closes_its_card() {
    let begun = || Server::giving([played(&["created", "begun"])]);
    let (server, silent) = (begun(), begun().closing([Code::Away]));

    let (exit, _, answer) = walked(LINE, &server, Some(2));
    let (_, _, unclosed) = walked(LINE, &silent, Some(2));

    let seen = || vec!["created", "begun"];
    assert_eq!(
        (exit, failed(&answer)),
        (6, ("smoke_failed", "interrupted", seen(), Some(109)))
    );
    assert_eq!((server.feeds().len(), server.closes().len()), (4, 1));
    assert_eq!(
        failed(&unclosed),
        ("smoke_failed", "interrupted", seen(), None)
    );
    assert_eq!(silent.closes().len(), 1);
    let close = format!("firstorder card close {} --how answer", *CARD);
    assert_eq!(testing::next_lines(&unclosed)[0], close);

    let unwritten = begun();
    let program = Program {
        transport: &unwritten,
        keys: &Keyed::default(),
        ..program()
    };
    let ended = run(&program, &words(LINE), io::empty(), &mut Full);
    assert_eq!(ended.unwrap_err().kind(), ErrorKind::StorageFull);
    assert_eq!((unwritten.feeds().len(), unwritten.closes().len()), (1, 1));
}

/// An output that takes no byte.
struct Full;

impl Write for Full {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(ErrorKind::StorageFull.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A server that is away for a while is asked again, each command under its own key, and one that stays away ends the walk as away.
///
/// Scenario: a server does not answer the create twice, then a read, then the close once, and answers each when it is asked again; another answers the create and one read, and nothing after, once with no `--within` and once with 5 seconds.
///
/// Expected behavior:
/// - the first walk passes, having sent the create three times under one key, and the close twice under another;
/// - the second is refused `away`, exit 7, after the 60 seconds that the next step may take and the 10 that the close may, and says to read its card's lines, to close it and to make sure of its pool before the same line is run again; with `--within 5` it is so after 5 and the same 10;
/// - it offers first to close the card, which may be open, then its feed, the same line and `describe`.
#[test]
fn a_server_that_is_away_is_asked_again_for_as_long_as_the_step_may_take() {
    let steps = ["created", "begun", "claimed", "started", "ended"];
    let back = Server::giving([
        Vec::new(),
        played(&steps),
        vec![line(109, "card.closed", json!({"how": "answer"}))],
    ])
    .creating([Code::Away; 2])
    .reading([Code::Away])
    .closing([Code::Away]);
    let gone = || Server::giving([played(&["created"])]).then_away();
    let (gone, cut) = (gone(), gone());

    let (passed, _, whole) = walked(LINE, &back, None);
    let (exit, _, answer) = walked(LINE, &gone, None);
    walked(&format!("{LINE} --within 5"), &cut, None);

    assert_eq!(passed, 0, "{whole}");
    let keys = |calls: Vec<Value>| -> Vec<Value> {
        calls.iter().map(|call| call["key"].clone()).collect()
    };
    assert_eq!(keys(back.creates()), ["k1", "k1", "k1"]);
    assert_eq!(keys(back.closes()), ["k2", "k2"]);
    assert_eq!((exit, &answer["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        answer["fix"],
        "Once the server answers, read the card's lines with `feed --card`, and close it where it stands open; where its turn had begun, make sure that the pool plays scripted turns; then run the same line again: each run walks a card of its own."
    );
    assert_eq!((gone.feeds().len(), gone.closes().len()), (62, 11));
    assert_eq!((cut.feeds().len(), cut.closes().len()), (7, 11));
    let id = &*CARD;
    let next = [
        format!("firstorder card close {id} --how answer"),
        format!("firstorder feed --card {id}"),
        format!("firstorder {LINE}"),
        "firstorder describe".to_owned(),
    ];
    assert_eq!(testing::next_lines(&answer), next);
}

/// What the server refuses ends the walk by that refusal, whole, and the card is closed where there is one that is open.
///
/// Scenario: a server refuses the create as not allowed; another refuses a read so, once the card is created; another the close, once the turn ended; and on another somebody closed the card first, which stopped its turn.
///
/// Expected behavior:
/// - each of the first three is refused by the server's code, exit 4, with its sentence and its fix;
/// - the first sent no close, and offers `describe` alone; the second closed its card; the third offers first to close it;
/// - the fourth fails as `ended_otherwise`, and neither says that it closed the card nor offers to.
#[test]
fn a_refusal_of_the_server_ends_the_walk_whole() {
    let steps = ["created", "begun", "claimed", "started", "ended"];
    let created = Server::giving([]).creating([Code::NotPermitted]);
    let read = Server::giving([]).reading([Code::NotPermitted]);
    let closed = Server::giving([played(&steps)]).closing([Code::NotPermitted]);
    let feed = format!("firstorder feed --card {}", *CARD);
    let close = format!("firstorder card close {} --how answer", *CARD);
    for (server, first) in [
        (&created, "firstorder describe"),
        (&read, feed.as_str()),
        (&closed, close.as_str()),
    ] {
        let (exit, _, answer) = walked(LINE, server, None);

        assert_eq!(
            (exit, &answer["error"]["code"]),
            (4, &json!("not_permitted"))
        );
        assert_eq!(answer["error"]["message"], "The server's sentence.");
        assert_eq!(answer["fix"], "The server's fix.");
        assert_eq!(testing::next_lines(&answer)[0], first);
    }
    assert_eq!(created.closes().len(), 0);
    assert_eq!(read.closes().len(), 1);

    let end = json!({"turn": 1, "attempt": 1, "how": "stopped", "spend": {"usd_micros": 0}});
    let mut lines = played(&steps[..4]);
    lines.push(line(108, "turn.ended", end));
    let another = Server::giving([lines]).closing([Code::Duplicate]);
    let (_, _, answer) = walked(LINE, &another, None);
    let (_, reason, _, by) = failed(&answer);
    assert_eq!((reason, by), ("ended_otherwise", None));
    assert_eq!(testing::next_lines(&answer)[0], feed);
}

/// A line that `smoke` does not take is refused before any call, so that no card is made of it.
///
/// Scenario: `smoke` is run with neither flag, without `--pool`, without `--board`, with a pool's id that is none, with `--within` 0, and with one that is no number.
///
/// Expected behavior:
/// - each is refused, exit 2, by the one line that it prints, and no call is made.
#[test]
fn a_line_that_smoke_does_not_take_is_refused_before_any_call() {
    for typed in [
        "smoke",
        "smoke --board smoke",
        "smoke --pool scripted",
        "smoke --board smoke --pool Scripted",
        "smoke --board smoke --pool scripted --within 0",
        "smoke --board smoke --pool scripted --within soon",
    ] {
        let server = Server::giving([]);

        let (exit, said, answer) = walked(typed, &server, None);

        assert_eq!((exit, said.len()), (2, 0), "{typed}: {answer}");
        assert_eq!(answer["error"]["code"], "usage", "{typed}");
        assert_eq!(server.creates(), Vec::<Value>::new(), "{typed}");
    }
}
