// SPDX-License-Identifier: Apache-2.0
//! What `serve` prints while its endpoints answer: no header's value and no body, on either stream, in any line of its own, at any level; no attempt token, which the answer that hands it alone holds; and nothing of what a report says that its turn does.

use std::net::SocketAddr;
use std::str::FromStr;

use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::LOG_VARIABLE;
use serde_json::{Value, json};
use wire::Sample as _;
use wire::board::CardId;
use wire::flow::WorkOrder;

use crate::calls::attempts::signed;
use crate::calls::{
    CARD, Served, by, cards_of, create, ended_token, http, made_up, pairs, read, read_in, served,
};
use crate::endpoints::runners::{path, pool, token};
use crate::launched::offered;
use crate::logged::{logged, ours};
use crate::policy::folder;
use crate::running::Running;
use crate::serve::{LOCAL, beating, engine_of, fresh, local, signalled};
use crate::served_engine::due_long_ago;

/// What each report of these tests says that its turn does, by a marked word.
const DOING: &str = "Narwhalwords in what the turn does.";

/// Fails unless the row of the one attempt keeps what its reports said that the turn does, and no arrival and no line (of the log) holds it.
const ON_ITS_ROW_ALONE: &str = "DO $$ BEGIN
    ASSERT (SELECT doing LIKE 'Narwhalwords%' FROM attempts), 'the row keeps another';
    ASSERT (SELECT count(*) > 0 FROM inbox WHERE body IS NOT NULL), 'nothing arrived';
    ASSERT NOT EXISTS (SELECT FROM inbox WHERE key || coalesce(body, '') LIKE '%Narwhalwords%'),
        'an arrival holds it';
    ASSERT NOT EXISTS (SELECT FROM events WHERE body LIKE '%Narwhalwords%'), 'a line holds it';
END $$";

/// The status of each answer that hands no token: of the pool's registering and of its claim that names the attempt; of the card, which is not there, and of the report, by the first token, of the card alone by the near one, and of both by the one given anew; of the card's creation, of the card then, and of the attempt's return and the runner's retiring; and of a text that is too long, and of three requests that take no attempt token.
const STATUSES: [u16; 15] = [
    200, 200, 404, 200, 404, 404, 200, 200, 200, 200, 200, 422, 401, 401, 401,
];

/// The server prints no token and no words of a request, at its most talkative level, whether it answers the request or refuses it.
///
/// Scenario: a test database is brought to the program's tables with a card due long ago that the board does not hold, so that the engine writes a log line; the program's front serves on it, and its engine beats beside, each with `FIRSTORDER_LOG` at `trace`, every line of the program's own targets, and a token of the reporter's that has ended is kept; the card 1 is created by the first token with a title of marked words, read, and sent a comment of marked words; two asks of marked words are put on it, of which one is answered in marked words and the other withdrawn for a reason of marked words, and it is read again, with the answer and the reason in what is answered; then are refused: a comment whose body is no JSON, and one whose body is JSON of another shape, each of marked words; a command whose name is a marked word; a read whose `{card}` is a marked word, and a comment to a `{card}` that is another; a read by a made-up token, and one by the ended token; reads, and comments, whose `{card}` is the made-up token, and the ended one; comments whose body holds the made-up token, and the ended one; and reads whose `{org}` is the made-up token, the ended one, and a marked word; both are stopped.
///
/// Expected behavior:
/// - neither stream of either holds the first token, the made-up one, the ended one, or any marked word;
/// - standard output holds two lines of each, the front's where it listens, the engine's that it beats, and the answer;
/// - standard error holds at least one line of the engine's, and each line of either is a log line of the program's own targets.
#[tokio::test]
async fn the_server_prints_no_token_and_no_words() {
    let test = fresh().await;
    let due = CardId::from_str("00000000-0000-0000-0000-000000000097").unwrap();
    due_long_ago(&test, &[(LOCAL, due)]).await;
    let policy = folder("endpoints quiet", "OPS", "grace@example.com");
    let server = served(&test, &policy, "quiet", &[(LOG_VARIABLE, "trace")]);
    let engine = beating(engine_of(&test).env(LOG_VARIABLE, "trace"));
    let token = server.token.clone();
    let listen = server.listen;
    let made_up = made_up(LOCAL);
    let ended = ended_token(&test).await;

    create(
        listen,
        &token,
        "create-1",
        CARD,
        "fo",
        "Tapirwords in the title",
    );
    read(listen, &token, CARD);
    http(
        listen,
        "POST",
        &format!("/v1/orgs/local/cards/{CARD}/comment"),
        &pairs(&by(&token, Some("comment-1"))),
        &json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Okapiwords in the comment." }).to_string(),
    );
    let settled = settled(listen, &token);
    refused(listen, &token, &[made_up.as_str(), ended.as_str()]);
    let Served { running, .. } = server;
    let [front, engine] = [running, engine].map(printed);
    test.remove().await.unwrap();

    assert_eq!(settled, ["Pangolinwords", "Kinkajouwords"]);
    let printed = [front.concat(), engine.concat()].concat();
    for secret in [
        token.as_str(),
        made_up.as_str(),
        ended.as_str(),
        "Tapirwords",
        "Okapiwords",
        "Aardvarkwords",
        "Pangolinwords",
        "Kinkajouwords",
        "Zebuwords",
        "Zorillawords",
        "Quokkawords",
        "Quaggawords",
        "Numbatwords",
        "Gerenukwords",
        "Dikdikwords",
    ] {
        assert!(!printed.contains(secret), "{printed}");
    }
    let [[front, front_errors], [engine, engine_errors]] = [front, engine];
    let said = [front, engine].map(|text| text.lines().count());
    assert_eq!(said, [2, 2], "{printed}");
    assert!(!engine_errors.is_empty(), "{printed}");
    let errors = [front_errors, engine_errors].concat();
    let lines: Vec<Value> = errors.lines().map(logged).collect();
    assert!(lines.iter().all(ours), "{printed}");
}

/// Puts two asks of marked words on the card by `token`, answers the first in marked words and withdraws the second for a reason of marked words, and returns the words and the reason as a read of the card then answers them.
fn settled(listen: SocketAddr, token: &str) -> [Value; 2] {
    let id = |n: u8| format!("00000000-0000-4000-8000-0000000000a{n}");
    let ask = |n: u8| {
        json!({
            "ask": id(n),
            "kind": "question",
            "to": "reporter",
            "question": "Aardvarkwords in the question?",
            "options": [],
            "need": "product_decision",
        })
    };
    for (key, name, args) in [
        ("ask-1", "ask", ask(1)),
        ("ask-2", "ask", ask(2)),
        (
            "answer-1",
            "answer",
            json!({"ask": id(1), "words": "Pangolinwords"}),
        ),
        (
            "withdraw-1",
            "withdraw-ask",
            json!({"ask": id(2), "reason": "Kinkajouwords"}),
        ),
    ] {
        let path = format!("/v1/orgs/local/cards/{CARD}/{name}");
        let headers = by(token, Some(key));
        let (status, answer) = http(listen, "POST", &path, &pairs(&headers), &args.to_string());
        assert_eq!(status, 200, "{answer}");
    }
    let view = read(listen, token, CARD).1;
    let asks = &view["result"]["asks"];
    [asks[0]["words"].clone(), asks[1]["reason"].clone()]
}

/// Tells the program that `running` runs to end, and returns what it printed, on standard output and on standard error.
fn printed(running: Running) -> [String; 2] {
    signalled(&running, "TERM");
    let output = running.output();
    [output.stdout, output.stderr].map(|text| String::from_utf8(text).unwrap())
}

/// An attempt token is in the answer that hands it alone, of a `claim` or of a report: no other answer holds it, of the calls that a pool makes of the attempt, of what the token opens or of an endpoint that is shown the token and refuses it, and no line that either part prints, at its most talkative level. Nor does any of them, or what a report tells the engine, hold what the report says that its turn does, which is an agent's own text.
///
/// Scenario: the program's front serves the organisation `local`, made on an empty test database, and its engine beats beside, each with `FIRSTORDER_LOG` at `trace`; a pool `main` and its live token are kept by hand, and an attempt is offered to it. A runner registers, and claims twice, each time saying that its pool holds nothing, as where the first answer was lost; it claims once more, saying that it holds the attempt; the attempt's card, which the board does not hold, so that what arrives stays as it came, is asked for, and a report is made of the attempt, by the first token, by one that the test writes, which ends in ten minutes, and by the one that the answer to that report gives anew, each saying by a marked word what the turn does; the laptop creates the card, which is asked for once more; and the runner returns the attempt as crashed, and retires. A report by the first token says what the turn does by the marked words six times over, which is longer than such a text may be. Then the first token is shown, as a call's token, to `register`, to a read of a card and to a read of the list of the cards; and it is put in the place of a card and of an organisation, and in a comment's body, by the laptop's token; both are stopped.
///
/// Expected behavior:
/// - each of the first two claims is answered with the attempt under a token, the second under another than the first;
/// - each report is answered, 200, as the attempt is live then, and so is the last read of the card, each earlier one being refused, 404, as the card is not there;
/// - the second report is given a token that is none of the others;
/// - the row of the attempt keeps what the reports said that the turn does, and nothing that arrived, no line (of the log), no answer and nothing that either part printed holds it, the refusal, 422, of the text that is too long among them;
/// - the list of the cards refuses the token as the read of a card does, 401, by one error and one fix;
/// - no token is in any answer but the one that hands it; those to the calls whose address the first was put in are not looked at, since an answer may say its call's address back;
/// - none is in what either part printed, which is a line of the engine's at least.
#[tokio::test]
async fn an_attempts_token_is_in_the_answer_that_hands_it_alone() {
    let test = fresh().await;
    let policy = folder("endpoints quiet of a claim", "OPS", "grace@example.com");
    let talkative = (LOG_VARIABLE, "trace");
    let server = served(&test, &policy, "quiet of a claim", &[talkative]);
    let engine = beating(engine_of(&test).env(talkative.0, talkative.1));
    let (listen, laptop) = (server.listen, server.token.clone());
    let bound = local(&test);
    pool(&bound, "main").await;
    let own = token(&bound, LOCAL, "main", 1).await;
    let mut order = WorkOrder::samples().remove(0);
    order.org = LOCAL.parse().unwrap();
    order.pool = "main".parse().unwrap();
    offered(&test, &order).await;

    let attempt = json!({"card": order.card, "turn": order.turn, "attempt": order.attempt});
    let call = |token: &str, name: &str, more: &Value| {
        let mut body = json!({"runner": "runner-1", "version": "1.2.3", "build": "1a2b3c4"});
        let more = more.as_object().unwrap().clone();
        body.as_object_mut().unwrap().extend(more);
        let headers = by(token, None);
        let headers = pairs(&headers);
        http(listen, "POST", &path(name), &headers, &body.to_string())
    };
    let claim = |held: &[&Value]| call(&own, "claim", &json!({"attempts": held, "wait_s": 1}));
    let mut others = vec![call(&own, "register", &json!({}))];
    let handed = [claim(&[]), claim(&[])];
    others.push(claim(&[&attempt]));
    let [first, second] = handed.map(|(status, answer)| {
        assert_eq!(status, 200, "{}", answer["error"]);
        let token = &answer["result"]["claims"][0]["attempt_token"];
        token.as_str().unwrap().to_owned()
    });
    others.extend(of_its_turn(listen, &order, &first));
    let board = PostgresStore::new(bound.clone());
    let (_, now) = board.now(board.begin().await.unwrap()).await.unwrap();
    let soon = json!(now.plus_seconds(600));
    let near = signed(LOCAL, &order.card.to_string(), soon.as_str().unwrap());
    let [read_by_near, (status, gives)] = of_its_turn(listen, &order, &near);
    assert_eq!(status, 200, "{}", gives["error"]);
    let anew = gives["result"]["attempt_token"]
        .as_str()
        .unwrap()
        .to_owned();
    others.push(read_by_near);
    others.extend(of_its_turn(listen, &order, &anew));
    let kept = test.kept(ON_ITS_ROW_ALONE).await;
    others.extend(of_its_card(listen, &laptop, &order, &anew));
    let mut returned = attempt.clone();
    returned["how"] = json!("crashed");
    others.push(call(&own, "return", &returned));
    others.push(call(&own, "retire", &json!({})));
    let long = json!({ "doing": DOING.repeat(6), "spend": { "usd_micros": 0 } });
    let [_, too_long] = told_of_its_turn(listen, &order, &first, &long);
    others.push(too_long);
    others.push(call(&first, "register", &json!({})));
    others.push(read(listen, &first, CARD));
    let shown = by(&first, None);
    others.push(http(listen, "GET", &cards_of(LOCAL), &pairs(&shown), ""));
    refused(listen, &laptop, &[&first]);
    let [front, engine] = [server.running, engine].map(printed);
    test.remove().await.unwrap();

    let statuses: Vec<u16> = others.iter().map(|(status, _)| *status).collect();
    assert_eq!(statuses, STATUSES);
    assert_eq!(kept, Ok(()));
    let [.., (_, card), (_, cards)] = others.as_slice() else {
        panic!("a card and the cards were read by the token");
    };
    assert_eq!(
        (&cards["error"], &cards["fix"]),
        (&card["error"], &card["fix"])
    );
    let mut tokens = vec![first, second, near, anew];
    tokens.sort_unstable();
    tokens.dedup();
    assert_eq!(tokens.len(), 4, "a token was handed twice");
    assert!(!gives.to_string().contains("Narwhalwords"), "{gives}");
    tokens.push("Narwhalwords".to_owned());
    let answers = others.iter().map(|(_, answer)| answer.to_string());
    let said: Vec<String> = answers.chain(front).chain(engine.clone()).collect();
    held_by_none(&tokens, &said);
    assert_ne!(engine[1], "", "the engine writes a line at least");
}

/// Fails where one of `texts` holds one of `secrets`.
fn held_by_none(secrets: &[String], texts: &[String]) {
    for text in texts {
        for secret in secrets {
            assert!(!text.contains(secret), "{text}");
        }
    }
}

/// Creates by `laptop` at `listen` the card of the turn that `order` is of, asks for it by the attempt token `shown`, and returns what each answers.
fn of_its_card(
    listen: SocketAddr,
    laptop: &str,
    order: &WorkOrder,
    shown: &str,
) -> [(u16, Value); 2] {
    let card = order.card.to_string();
    let created = create(listen, laptop, "create-1", &card, "fo", "Export the log");
    let path = format!("/v1/orgs/{LOCAL}/turns/{card}/{}/card", order.turn);
    let read = http(listen, "GET", &path, &pairs(&by(shown, None)), "");
    [created, read]
}

/// Asks at `listen`, by the attempt token `shown`, for the card of the turn that `order` is of, and then reports that its attempt has spent nothing and that the turn does [`DOING`], and returns what each answers.
fn of_its_turn(listen: SocketAddr, order: &WorkOrder, shown: &str) -> [(u16, Value); 2] {
    let says = json!({ "doing": DOING, "spend": { "usd_micros": 0 } });
    told_of_its_turn(listen, order, shown, &says)
}

/// Asks what [`of_its_turn`] asks, whose report says `says`.
fn told_of_its_turn(
    listen: SocketAddr,
    order: &WorkOrder,
    shown: &str,
    says: &Value,
) -> [(u16, Value); 2] {
    let turn = format!("/v1/orgs/{LOCAL}/turns/{}/{}", order.card, order.turn);
    let signed = by(shown, None);
    let asks = [
        ("GET", "card", String::new()),
        ("POST", "report", says.to_string()),
    ];
    asks.map(|(method, act, body)| {
        let path = format!("{turn}/{act}");
        http(listen, method, &path, &pairs(&signed), &body)
    })
}

/// Sends by `token` the requests that each endpoint refuses, each of marked words: a comment whose body is no JSON, and one whose body is JSON of another shape; a command whose name is a marked word; a read whose `{card}` is a marked word, and one whose `{org}` is; and, for each of `shown`, a read by it, one whose `{card}` it is, and one whose `{org}` it is, and a comment to a `{card}` that it is, and one whose body holds it, which is refused `leak` in an answer that does not hold it.
fn refused(listen: SocketAddr, token: &str, shown: &[&str]) {
    let comment = format!("/v1/orgs/local/cards/{CARD}/comment");
    let keyed = |key: &str| by(token, Some(key));
    http(
        listen,
        "POST",
        &comment,
        &pairs(&keyed("comment-2")),
        "Zebuwords, and no JSON",
    );
    http(
        listen,
        "POST",
        &comment,
        &pairs(&keyed("comment-3")),
        &json!({ "Zorillawords": "Quokkawords" }).to_string(),
    );
    http(
        listen,
        "POST",
        &format!("/v1/orgs/local/cards/{CARD}/Quaggawords"),
        &pairs(&keyed("command-1")),
        "{}",
    );
    read(listen, token, "Numbatwords");
    read_in("Dikdikwords", listen, token, CARD);
    let words =
        json!({ "comment": "00000000-0000-4000-8000-0000000000c9", "body": "Words." }).to_string();
    let to = |card: &str| format!("/v1/orgs/local/cards/{card}/comment");
    http(
        listen,
        "POST",
        &to("Gerenukwords"),
        &pairs(&keyed("comment-4")),
        &words,
    );
    for (n, shown) in shown.iter().enumerate() {
        read(listen, shown, CARD);
        read(listen, token, shown);
        read_in(shown, listen, token, CARD);
        let key = format!("comment-{}", n + 5);
        http(listen, "POST", &to(shown), &pairs(&keyed(&key)), &words);
        let holding = json!({
            "comment": "00000000-0000-4000-8000-0000000000c9",
            "body": format!("The token is {shown}."),
        });
        let key = format!("holding-{n}");
        let headers = keyed(&key);
        let (_, answer) = http(
            listen,
            "POST",
            &comment,
            &pairs(&headers),
            &holding.to_string(),
        );
        assert_eq!(answer["error"]["code"], "leak", "{}", answer["error"]);
        assert!(!answer.to_string().contains(shown), "{}", answer["error"]);
    }
}
