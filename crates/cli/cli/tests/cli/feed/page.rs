// SPDX-License-Identifier: Apache-2.0
//! `feed`: a page of the feed as a caller meets it, over a stand-in server that answers lines, a card or a refusal.

use client::Stop;
use client::testing::{Answering, response};
use firstorder_cli::Program;
use firstorder_cli::testing::{answered_json, describe_action, next_lines, program, words};
use serde_json::{Value, json};
use wire::board::CardView;
use wire::{Code, Envelope, Refusal, Sample};

/// Returns the line of the feed that holds the item of the number `seq`.
fn item(seq: u64) -> Value {
    json!({"item": {"seq": seq, "kind": "card.moved"}})
}

/// Returns the items of the numbers from 1 to `last`, each a line of the feed.
fn items(last: u64) -> Vec<Value> {
    (1..=last).map(item).collect()
}

/// Returns the body whose lines are `lines` and then the page's end `end`.
fn ending(lines: &[Value], end: &Value) -> Vec<u8> {
    let end = json!({"end": end});
    let lines = lines.iter().chain([&end]);
    let lines: Vec<String> = lines.map(|line| format!("{line}\n")).collect();
    lines.concat().into_bytes()
}

/// Returns the server that answers `bodies`, in their order.
fn answering(bodies: Vec<Vec<u8>>) -> Answering {
    Answering::new(bodies.into_iter().map(|body| Ok(response(body))).collect())
}

/// Runs the words of `line` against `server`, and returns the exit status and the one line printed, parsed.
fn answered(line: &str, server: &Answering) -> (u8, Value) {
    let program = Program {
        transport: server,
        ..program()
    };
    answered_json(&program, &words(line), std::io::empty()).unwrap()
}

/// `feed` reads a page from the log's first line, and prints each item and the end as the server wrote them, a kind, a field and a reason of a newer server among them.
///
/// Scenario: `feed` runs with nothing after it against a server that answers an item of the kind `card.painted` with a field `colour`, and an end for `rested` with an `after`.
///
/// Expected behavior:
/// - its one call names neither a line nor a card;
/// - it exits 0, and prints one envelope whose result is `items` and `end` alone, each as written, with no argument;
/// - it offers nothing to run next, since what comes after a reason that it does not know is not known either.
#[test]
fn a_page_is_printed_as_the_server_wrote_it() {
    let painted = json!({"seq": 7, "kind": "card.painted", "colour": "red"});
    let rested = json!({"why": "rested", "after": 7, "until": "morning"});
    let server = answering(vec![ending(&[json!({"item": painted})], &rested)]);

    let (exit, said) = answered("feed", &server);

    assert_eq!(exit, 0, "{said}");
    assert_eq!(
        said,
        json!({
            "ok": true,
            "command": "firstorder feed",
            "result": {"items": [painted], "end": rested},
            "next_actions": [],
        })
    );
    assert_eq!(
        server.calls(),
        [json!({"feed": {"after": null, "card": null}})]
    );
}

/// What the command says of itself says who meets it first: a team, since the feed is the log as whoever follows the work across cards reads it, and a newcomer's lines are a card's own.
///
/// Scenario: `feed --help` is answered.
///
/// Expected behavior:
/// - it reads, and is met first by those of level 2;
/// - it takes `--after`, `--card` and `--limit` alone, each of which a line may leave out.
#[test]
fn it_reads_and_is_met_first_by_a_team() {
    let (exit, said) = answered("feed --help", &answering(Vec::new()));
    let command = &said["result"]["command"];
    let flags = command["flags"].as_array().unwrap();
    let flags: Vec<(&Value, &Value)> = flags
        .iter()
        .map(|flag| (&flag["name"], &flag["required"]))
        .collect();

    assert_eq!(exit, 0, "{said}");
    assert_eq!(command["effect"], "reads");
    assert_eq!(command["level"], 2);
    assert_eq!(
        flags,
        [
            (&json!("--after"), &json!(false)),
            (&json!("--card"), &json!(false)),
            (&json!("--limit"), &json!(false)),
        ]
    );
}

/// A page that the limit cuts ends after its last item, and offers the line that reads the next page, which runs as it is written; so does one that ended since the log held no more, with the server's own `after`.
///
/// Scenario: `feed --limit 2 --card <id> --after 1` runs against a server that answers the items 1 to 4 and then an end; the line that it offers is run against one that answers an item and an end for `closed` after 9; and `feed` against one whose log holds nothing, so that its end names no line.
///
/// Expected behavior:
/// - the first holds the items 1 and 2, ends for `limit` after 2, and offers `feed --after 2` with the same card and limit, alone;
/// - that line calls the server for what follows 2, of the same card, and offers itself with `--after 9`;
/// - the last ends for `closed`, and offers nothing.
#[test]
fn a_page_offers_the_line_that_reads_the_next() {
    let card = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let server = answering(vec![
        ending(&items(4), &json!({"why": "limit", "after": 4})),
        ending(&items(1), &json!({"why": "closed", "after": 9})),
        ending(&[], &json!({"why": "closed"})),
    ]);

    let (exit, cut) = answered(&format!("feed --limit 2 --card {card} --after 1"), &server);
    let next = next_lines(&cut);
    let (_, closed) = answered(next[0].strip_prefix("firstorder ").unwrap(), &server);
    let (_, empty) = answered("feed", &server);

    assert_eq!(exit, 0, "{cut}");
    assert_eq!(
        cut["result"],
        json!({
            "items": [item(1)["item"], item(2)["item"]],
            "end": {"why": "limit", "after": 2},
        })
    );
    assert_eq!(
        cut["args"],
        json!({"after": "1", "card": card, "limit": "2"})
    );
    assert_eq!(
        next,
        [format!("firstorder feed --after 2 --card {card} --limit 2")]
    );
    assert_eq!(
        server.calls(),
        [
            json!({"feed": {"after": 1, "card": card}}),
            json!({"feed": {"after": 2, "card": card}}),
            json!({"feed": {"after": null, "card": null}}),
        ]
    );
    assert_eq!(
        next_lines(&closed),
        [format!("firstorder feed --after 9 --card {card} --limit 2")]
    );
    assert_eq!(
        empty["result"],
        json!({"items": [], "end": {"why": "closed"}})
    );
    assert_eq!(empty["next_actions"], json!([]));
}

/// `--limit` takes a whole number from 1 to 100, and a page holds 100 items at the most where it is left out; `--after` takes a line's number; any other value of either is refused before any call.
///
/// Scenario: `feed` runs with no limit, with 100 and with 1 against a server that answers 101 items and then an end; then with a limit of 0, of 101, of `+5` and of `ten`, and with `--after` of 0, of `-1`, of `x` and of 2^53, against one that answers nothing.
///
/// Expected behavior:
/// - with none and with 100 the page holds 100 items and ends for `limit` after 100, and with 1 it holds one;
/// - each other line is refused `usage`, exit 2, with the flag and how its value is written in the details; its fix says how to write it, and, for `--after`, where to find one; and it calls nothing.
#[test]
fn a_limit_is_from_1_to_100_and_a_line_is_named_by_its_number() {
    let full = ending(&items(101), &json!({"why": "closed", "after": 101}));
    let server = answering(vec![full; 3]);
    for (line, count) in [
        ("feed", 100),
        ("feed --limit 100", 100),
        ("feed --limit 1", 1),
    ] {
        let (exit, said) = answered(line, &server);

        let result = &said["result"];
        let held = result["items"].as_array().map(Vec::len);
        assert_eq!((exit, held), (0, Some(count)), "{line}");
        assert_eq!(
            result["end"],
            json!({"why": "limit", "after": count}),
            "{line}"
        );
    }

    let nothing = answering(Vec::new());
    let limit = ("--limit", "a whole number from 1 to 100", "");
    let after = (
        "--after",
        "a line's number, from 1",
        ", as an earlier page's `end` gives it under `after`",
    );
    let wrong = [
        (limit, ["0", "101", "+5", "ten"]),
        (after, ["0", "-1", "x", "9007199254740992"]),
    ];
    for ((flag, how, found), values) in wrong {
        for value in values {
            let (exit, said) = answered(&format!("feed {flag} {value}"), &nothing);

            assert_eq!(
                (exit, &said["error"]["code"], &said["error"]["details"]),
                (
                    2,
                    &json!("usage"),
                    &json!({"argument": flag, "written": how})
                ),
                "{flag} {value}"
            );
            assert_eq!(
                said["fix"],
                format!("Give `feed` each `{flag}` written `{how}`{found}."),
                "{value}"
            );
        }
    }
    assert_eq!(nothing.calls(), Vec::<Value>::new());
}

/// `--card` takes a card's id or its key: the feed is asked for the id, which the card is read for where a key is given; and a refusal of that read is the command's own.
///
/// Scenario: `feed --card` runs with an id; then with the key `ABC-1`, against a server that answers the sample card and then a page; then with `ABC-9`, against one that refuses the read of the card `no_card`.
///
/// Expected behavior:
/// - with the id, the one call is the feed's;
/// - with the key, the card is read first, and the feed is asked for that card's id; the line offered next names the card by its key, as the line did;
/// - the last is the server's refusal, its sentence and its fix, exit 3, and the feed is not asked for.
#[test]
fn a_card_is_named_by_its_id_or_its_key() {
    let page = || ending(&items(1), &json!({"why": "closed", "after": 1}));
    let id = "6f9619ff-8b86-4011-b42d-00c04fc964ff";
    let view = CardView::sample();
    let card = json!(view.id);
    let shown = serde_json::to_vec(&Envelope::answered("card", view, Vec::new())).unwrap();
    let refusal = Refusal::new(Code::NoCard, "The server's sentence.");
    let refused = Envelope::<()>::refused("card", refusal, "The server's fix.", Vec::new());
    let by_id = answering(vec![page()]);
    let by_key = answering(vec![shown, page()]);
    let missing = answering(vec![serde_json::to_vec(&refused).unwrap()]);

    let (first, _) = answered(&format!("feed --card {id}"), &by_id);
    let (second, said) = answered("feed --card ABC-1", &by_key);
    let (third, none) = answered("feed --card ABC-9", &missing);

    assert_eq!((first, second), (0, 0), "{said}");
    assert_eq!(
        by_id.calls(),
        [json!({"feed": {"after": null, "card": id}})]
    );
    assert_eq!(
        by_key.calls(),
        [
            json!({"read": "ABC-1"}),
            json!({"feed": {"after": null, "card": card}}),
        ]
    );
    assert_eq!(
        next_lines(&said),
        ["firstorder feed --after 1 --card ABC-1"]
    );
    assert_eq!(missing.calls(), [json!({"read": "ABC-9"})]);
    assert_eq!(
        (third, none),
        (
            3,
            json!({
                "ok": false,
                "command": "firstorder feed",
                "args": {"card": "ABC-9"},
                "error": {"code": "no_card", "class": "not_found", "message": "The server's sentence.", "retryable": false},
                "fix": "The server's fix.",
                "next_actions": [describe_action()],
            })
        )
    );
}

/// An answer that breaks off before the page's end is refused as the client says, never printed as a page, and a call that nothing answered is offered to be run again.
///
/// Scenario: `feed --after 5` runs against a server whose answer is two items and no end; and then against one that nothing answered.
///
/// Expected behavior:
/// - the first is the client's `usage`, its sentence and its fix, exit 2, with `describe` alone to run next and no word of the items;
/// - the second is the transport's `away`, exit 7, with `feed --after 5` and then `describe` to run next.
#[test]
fn an_answer_with_no_end_is_refused_and_never_a_page() {
    let whole = String::from_utf8(ending(&items(2), &json!({"why": "closed"}))).unwrap();
    let broken = whole.split_once("{\"end\"").unwrap().0;
    let away = Stop::new(Code::Away, "Nothing answered.", "Read it again.");
    let server = Answering::new(vec![
        Ok(response(broken.as_bytes().to_vec())),
        Err(Box::new(away)),
    ]);

    let (exit, said) = answered("feed --after 5", &server);
    let (status, unanswered) = answered("feed --after 5", &server);

    let refused = (&said["error"]["code"], &said["error"]["message"]);
    assert_eq!(refused, (&json!("usage"), &json!("No envelope.")));
    assert_eq!((exit, &said["fix"]), (2, &json!("Mend the address.")));
    assert_eq!(next_lines(&said), ["firstorder describe"]);
    assert!(!said.to_string().contains("card.moved"), "{said}");
    assert_eq!((status, &unanswered["error"]["code"]), (7, &json!("away")));
    assert_eq!(
        next_lines(&unanswered),
        ["firstorder feed --after 5", "firstorder describe"]
    );
}
