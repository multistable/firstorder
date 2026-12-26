// SPDX-License-Identifier: Apache-2.0
//! What the board's endpoints refuse, as `serve` answers it: the status of each refusal's class, the order in which a request's steps refuse it, and each refusal's own fix.

use std::io::Write;
use std::net::{SocketAddr, TcpStream};

use serde_json::{Value, json};
use wire::endpoints::{EXPECT, LIMIT};

use crate::calls::{
    CARD, COMMITTED, First, OTHER, answer, by, create, ended_token, http, pairs, read, served,
};
use crate::policy::folder;
use crate::running::WAIT;
use crate::schema::admitted;
use crate::serve::fresh;

/// Each refusal answers the HTTP status of its class, in an envelope that the contract admits, whatever endpoint refuses it, and a path that no endpoint reads among them.
///
/// Scenario: the program serves on an empty test database and the card 1 is created; then are sent: a call with no token; a read of a card that no one created; a command that this program does not know; a comment with no key; a key given again with another command; a path that no endpoint holds; a method that its path does not take; a read and a comment whose `{card}` is no text of UTF-8 once its percent-encoding is read.
///
/// Expected behavior:
/// - they answer 401 `not_signed_in`, 404 `no_card`, 422 `bad_request`, 422 `bad_key`, 409 `key_reused`, and 422 `bad_request` for each of the last four, each with a fix;
/// - the contract admits each.
#[tokio::test]
async fn each_refusal_answers_its_classs_status() {
    let test = fresh().await;
    let policy = folder("endpoints statuses", "OPS", "grace@example.com");
    let server = served(&test, &policy, "statuses", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    let signed = by(&token, None);
    let keyed = by(&token, Some("create-1"));
    let comment =
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." }).to_string();

    let answers = [
        http(listen, "GET", &format!("/v1/cards/{CARD}"), &[], ""),
        read(listen, &token, OTHER),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/frobnicate"),
            &pairs(&keyed),
            "{}",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment"),
            &pairs(&signed),
            &comment,
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment"),
            &pairs(&keyed),
            &comment,
        ),
        http(listen, "GET", "/v1/boards", &pairs(&signed), ""),
        http(
            listen,
            "DELETE",
            &format!("/v1/cards/{CARD}"),
            &pairs(&signed),
            "",
        ),
        http(listen, "GET", "/v1/cards/%FF", &pairs(&signed), ""),
        http(
            listen,
            "POST",
            "/v1/cards/%FF/comment",
            &pairs(&by(&token, Some("comment-1"))),
            &comment,
        ),
    ];
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(
        answers.iter().map(status).collect::<Vec<_>>(),
        [
            (401, "not_signed_in".to_owned()),
            (404, "no_card".to_owned()),
            (422, "bad_request".to_owned()),
            (422, "bad_key".to_owned()),
            (409, "key_reused".to_owned()),
            (422, "bad_request".to_owned()),
            (422, "bad_request".to_owned()),
            (422, "bad_request".to_owned()),
            (422, "bad_request".to_owned()),
        ]
    );
    for (_, answer) in &answers {
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert!(answer["fix"].is_string(), "{answer}");
    }
}

/// A request that breaks two steps at once is refused by the step that comes first, in the order of the endpoint's reading: the path, the token, the command's name, its key, its query, its body, and then the board.
///
/// Scenario: the program serves on an empty test database and writes the first token; then are sent: a comment, with no token, to a `{card}` that is no text of UTF-8; with no token, a read of a card that no one created, a read of a name that is no card, and a create with no key; a command that the program does not know, by the first token, with no key; a comment by it with no key and a body that is no JSON; a create and a comment by it, each with no key and a stated length past the limit, and no body; a comment by it with no key, whose query expects the revision 0, which is none, and a body that is no JSON; a comment by it, under a key, whose query expects the revision 0, which is none, and a body that is no JSON; a comment by it, under a key, of a body that is not a comment's arguments, to a card that no one created.
///
/// Expected behavior:
/// - each is refused by its first step: `bad_request` that no endpoint reads the path; `not_signed_in` for each of the three with no token, so that a caller with no token learns nothing of which cards exist; `bad_request` that the program knows no such command; `bad_key`, four times, before the query or any byte of the body is read; `bad_request` that the query expects no revision, before the body is read; `bad_request` that the body is not the comment's arguments.
#[tokio::test]
async fn a_request_that_breaks_two_steps_is_refused_by_the_first() {
    let test = fresh().await;
    let policy = folder("endpoints order", "OPS", "grace@example.com");
    let server = served(&test, &policy, "order", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;

    let answers = [
        http(listen, "POST", "/v1/cards/%FF/comment", &[], "no JSON"),
        http(listen, "GET", &format!("/v1/cards/{OTHER}"), &[], ""),
        http(listen, "GET", "/v1/cards/not-a-card", &[], ""),
        http(listen, "POST", "/v1/cards", &[], "no JSON"),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/frobnicate"),
            &pairs(&by(&token, None)),
            "no JSON",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment"),
            &pairs(&by(&token, None)),
            "no JSON",
        ),
        stated_past(listen, &token, "/v1/cards"),
        stated_past(listen, &token, &format!("/v1/cards/{CARD}/comment")),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment?{EXPECT}=0"),
            &pairs(&by(&token, None)),
            "no JSON",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{CARD}/comment?{EXPECT}=0"),
            &pairs(&by(&token, Some("comment-1"))),
            "no JSON",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/cards/{OTHER}/comment"),
            &pairs(&by(&token, Some("comment-1"))),
            "{}",
        ),
    ];
    drop(server);
    test.remove().await.unwrap();

    let expected = [
        (
            "bad_request",
            "No endpoint reads `POST /v1/cards/%FF/comment`",
        ),
        ("not_signed_in", SIGNED_OUT),
        ("not_signed_in", SIGNED_OUT),
        ("not_signed_in", SIGNED_OUT),
        ("bad_request", "This program knows no command `frobnicate`"),
        ("bad_key", NO_KEY),
        ("bad_key", NO_KEY),
        ("bad_key", NO_KEY),
        ("bad_key", NO_KEY),
        ("bad_request", "The command's query gives `expect` a value"),
        ("bad_request", "The body is not the arguments of `comment`"),
    ];
    for ((_, answer), (code, opening)) in answers.iter().zip(expected) {
        let message = answer["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(self::code(answer), code, "{answer}");
        assert!(message.starts_with(opening), "{answer}");
    }
}

/// The message of a request that shows no token of ours.
const SIGNED_OUT: &str = "The request shows no token of ours that the program keeps.";

/// The message of a command's request that holds no key.
const NO_KEY: &str = "The request holds no key for its command.";

/// Sends by `token`, to `path`, a `POST` with no key whose stated length is one byte past the limit, and no byte of its body; returns what it answers, read while the connection stays open.
fn stated_past(listen: SocketAddr, token: &str, path: &str) -> (u16, Value) {
    let mut stream = TcpStream::connect(listen).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: firstorder\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        LIMIT + 1
    )
    .unwrap();
    answer(&mut stream)
}

/// Each refusal that a request meets today answers its own code's fix, true for the first owner's laptop that meets it, and a read's fix asks for no key.
///
/// Scenario: the program serves on an empty test database and writes the first token; the card 1 is created, and asked, by its laptop, a question that it then withdraws; a token of the reporter's that has ended is kept; then the requests of [`met`] are sent, the first by no token and the second by the ended one, the rest by the first token.
///
/// Expected behavior:
/// - each answers the code and the fix that [`met`] gives it.
#[tokio::test]
async fn each_refusal_that_a_request_meets_answers_its_own_fix() {
    let test = fresh().await;
    let policy = folder("endpoints fixes", "OPS", "grace@example.com");
    let server = served(&test, &policy, "fixes", First::Token, &[]);
    let token = server.token.clone().unwrap();
    let listen = server.listen;
    let ended = ended_token(&test).await;
    create(listen, &token, "create-1", CARD, "fo", "Export the log");
    for (n, command, args) in [(1, "ask", ask()), (2, "withdraw-ask", withdrawal())] {
        let keyed = by(&token, Some(&format!("ask-{n}")));
        let path = format!("/v1/cards/{CARD}/{command}");
        assert_eq!(http(listen, "POST", &path, &pairs(&keyed), &args).0, 200);
    }

    let mut answers = Vec::new();
    for (n, (code, method, path, args, _)) in met().iter().enumerate() {
        let shown = match n {
            0 => None,
            1 => Some(ended.as_str()),
            _ => Some(token.as_str()),
        };
        let mut headers = shown.map_or_else(Vec::new, |shown| by(shown, None));
        if *method == "POST" {
            headers.push(("Idempotency-Key", format!("met-{n}")));
        }
        let (_, answer) = http(listen, method, path, &pairs(&headers), args);
        answers.push((*code, code_and_fix(&answer)));
    }
    drop(server);
    test.remove().await.unwrap();

    for ((code, said), (_, _, _, _, fix)) in answers.iter().zip(met()) {
        assert_eq!(said, &(code.to_string(), fix.to_owned()), "{code}");
    }
}

/// A request that meets one refusal, with what it answers: its code, its method, path and body, and its fix.
type Met = (&'static str, &'static str, String, String, &'static str);

/// The requests that each meet one refusal, with the code and the fix that each answers: those of a token, a read and a create, then those of a command sent to a card, and last one that expects a revision that the card has passed.
fn met() -> Vec<Met> {
    [read_and_create(), sent(), unlisted_owner(), stale()].concat()
}

/// The fix of a command that names what is not there: a board that the policy does not state, and a channel that the board does not have.
const NAMES_NOTHING: &str = "Name, under a new key, each thing of the sort that the refusal asks for: a board that the policy states, a channel that the board has, a card by its id or its key, an option that the ask offers. No endpoint stores a file's bytes yet, so `attach` is not sent here.";

/// The requests of a token, of a read and of a create that each meet one refusal.
fn read_and_create() -> Vec<Met> {
    let card = format!("/v1/cards/{CARD}");
    vec![
        (
            "not_signed_in",
            "GET",
            card.clone(),
            String::new(),
            "Call with a live token of ours: today the first token alone, which `serve --first-token` writes, with the server's address, for the first owner.",
        ),
        (
            "token_ended",
            "GET",
            card.clone(),
            String::new(),
            "Call with a token of ours that has not ended: today a new first token, which `serve --first-token` writes for the first owner once no owner holds a live one.",
        ),
        (
            "bad_ref",
            "GET",
            "/v1/cards/not-a-card".to_owned(),
            String::new(),
            "Read the card by its id or by its key, as its card view gives both.",
        ),
        (
            "no_card",
            "GET",
            format!("/v1/cards/{OTHER}"),
            String::new(),
            "Name a card that the board holds, by its id or its key: the command `create` makes one.",
        ),
        (
            "bad_ref",
            "POST",
            "/v1/cards".to_owned(),
            json!({ "id": OTHER, "title": "Elsewhere", "board": "nowhere", "tags": [] })
                .to_string(),
            NAMES_NOTHING,
        ),
        (
            "bad_ref",
            "POST",
            "/v1/cards".to_owned(),
            json!({ "id": OTHER, "title": "By chat", "board": "fo", "tags": [], "channel": "chat" })
                .to_string(),
            NAMES_NOTHING,
        ),
        (
            "duplicate",
            "POST",
            "/v1/cards".to_owned(),
            json!({ "id": CARD, "title": "Again", "board": "fo", "tags": [] }).to_string(),
            "Send nothing where the card holds what was asked already, as its card view shows; where the command makes a thing of an id that exists, make a new id of your own for it, and where it names one thing twice, name it once, and send it again under a new key.",
        ),
    ]
}

/// The requests of a command sent to the card 1, or to a card that no one created, that each meet one refusal.
fn sent() -> Vec<Met> {
    let to = |command: &str| format!("/v1/cards/{CARD}/{command}");
    let comment = |body: &str| {
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": body }).to_string()
    };
    let ask = "00000000-0000-4000-8000-0000000000a5";
    vec![
        (
            "no_card",
            "POST",
            format!("/v1/cards/{OTHER}/comment"),
            comment("Words."),
            "Name a card that the board holds, by its id or its key, and send the command again under a new key: the command `create` makes a card.",
        ),
        (
            "empty_words",
            "POST",
            to("comment"),
            comment(" "),
            "Give the words that the refusal names, and send the command again under a new key.",
        ),
        (
            "no_comment",
            "POST",
            to("edit-comment"),
            comment("Words."),
            "Name a comment that the card holds, by an id that its card view lists under `comments`, and send the command again under a new key.",
        ),
        (
            "no_tag",
            "POST",
            to("untag"),
            json!({ "name": "plain" }).to_string(),
            "Send nothing, or name under a new key a tag that the card carries, by a name that its card view lists under `tags`.",
        ),
        (
            "person_only",
            "POST",
            to("check"),
            check("signoff", "passed"),
            "Leave it to a person, in a session of their own: every token that this door reads is a laptop's session, an agent's, the owner's own among them.",
        ),
        (
            "person_only",
            "POST",
            to("tag"),
            json!({ "name": "channel:night" }).to_string(),
            "Leave it to a person, in a session of their own: every token that this door reads is a laptop's session, an agent's, the owner's own among them.",
        ),
        (
            "never_waivable",
            "POST",
            to("check"),
            check("ci", "not_needed"),
            "Send nothing: no one waives the check or says that it is not needed, and it settles as its own runs say.",
        ),
        (
            "no_ask",
            "POST",
            to("withdraw-ask"),
            json!({ "ask": "00000000-0000-4000-8000-0000000000a6", "reason": "Asked twice." })
                .to_string(),
            "Name an ask that the card holds, by an id that its card view lists under `asks`, and send the command again under a new key.",
        ),
        (
            "already_settled",
            "POST",
            to("withdraw-ask"),
            json!({ "ask": ask, "reason": "Asked twice." }).to_string(),
            "Send nothing: the ask is settled, as its card view shows under `asks`.",
        ),
        (
            "not_yours",
            "POST",
            to("confirm-shown"),
            json!({ "ask": ask, "where": "laptop" }).to_string(),
            "Leave it to whom the refusal's sentence names: the same command from this token is refused again.",
        ),
    ]
}

/// The request that gives the card 1 to an actor whom the policy does not list, and meets `not_an_owner`.
fn unlisted_owner() -> Vec<Met> {
    vec![(
        "not_an_owner",
        "POST",
        format!("/v1/cards/{CARD}/set-owner"),
        json!({ "owner": "00000000-0000-4000-8000-0000000000d1" }).to_string(),
        "Name a person whom the policy in force lists as an `owner`, an `engineer` or a `reporter`, never a `guest`, and send the command again under a new key.",
    )]
}

/// The request of a comment to the card 1, which stands past its first revision, that expects that revision, and meets `stale`.
fn stale() -> Vec<Met> {
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    vec![(
        "stale",
        "POST",
        format!("/v1/cards/{CARD}/comment?{EXPECT}=1"),
        comment.to_string(),
        "Read the card again and decide on it as it stands; send what is still wanted under a new key, expecting the revision that its card view now shows.",
    )]
}

/// The arguments of a `check` that sets the check `name` of the card to `state`.
fn check(name: &str, state: &str) -> String {
    json!({ "check": name, "subject": "card", "state": state }).to_string()
}

/// The arguments of the question that the first owner's laptop asks the card's reporter.
fn ask() -> String {
    json!({
        "ask": "00000000-0000-4000-8000-0000000000a5",
        "kind": "question",
        "to": "reporter",
        "question": "Does the export keep the policy column?",
        "options": [],
        "need": "missing_context",
    })
    .to_string()
}

/// The arguments of that question's withdrawal.
fn withdrawal() -> String {
    json!({ "ask": "00000000-0000-4000-8000-0000000000a5", "reason": "Asked in error." })
        .to_string()
}

/// Returns the status and the code of a refusal's `answer`.
fn status((status, answer): &(u16, Value)) -> (u16, String) {
    (*status, code(answer))
}

/// Returns the code of a refusal's `answer`.
fn code(answer: &Value) -> String {
    answer["error"]["code"]
        .as_str()
        .unwrap_or_default()
        .to_owned()
}

/// Returns the code of a refusal's `answer`, and its fix.
fn code_and_fix(answer: &Value) -> (String, String) {
    (
        code(answer),
        answer["fix"].as_str().unwrap_or_default().to_owned(),
    )
}
