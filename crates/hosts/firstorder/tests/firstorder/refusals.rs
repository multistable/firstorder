// SPDX-License-Identifier: Apache-2.0
//! What the board's endpoints refuse, as `serve` answers it: the status of each refusal's class, and the order in which a request's steps refuse it. Each refusal's own fix is in `fixes`; and what a command is refused for since it holds a credential, held to what a transcript is redacted of, in `leaks`.

mod fixes;
mod leaks;

use std::io::Write;
use std::net::{SocketAddr, TcpStream};

use serde_json::{Value, json};
use wire::endpoints::{EXPECT, LIMIT};

use crate::calls::{
    BETA, CARD, COMMITTED, OTHER, answer, by, create, http, pairs, read, read_in, served,
};
use crate::policy::folder;
use crate::running::WAIT;
use crate::schema::admitted;
use crate::serve::fresh;

/// The fix of `reserved_tag`.
pub(crate) const RESERVED_TAG: &str = "Leave the tag out. An engineer, or an agent on their laptop, sends `pause` to a card to put it there and `resume` to take it off.";

/// The fix of `already_paused` and of `not_paused`.
pub(crate) const AS_ASKED: &str = "Send nothing: the card stands as the command would leave it. Where it is paused, since when, by whom and why stand in the refusal's `details` and on the card itself, and its work goes on once it is resumed.";

/// The fix of `person_only`, whichever act of a person's own meets it, but the answer of an ask: it leaves the act to a person, and says where they do it.
pub(crate) const A_PERSON: &str = "Leave it to a person, who does it signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's.";

/// Creates the card 1 by `token` at `listen`, and then sends the requests that `each_refusal_answers_its_classs_status` tells, in its order; returns what each answers.
pub(crate) fn each_class(listen: SocketAddr, token: &str) -> [(u16, Value); 10] {
    create(listen, token, "create-1", CARD, "fo", "Export the log");
    let signed = by(token, None);
    let keyed = by(token, Some("create-1"));
    let comment =
        json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." }).to_string();
    let card = format!("/v1/orgs/local/cards/{CARD}");

    [
        http(listen, "GET", &card, &[], ""),
        read(listen, token, OTHER),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{CARD}/frobnicate"),
            &pairs(&keyed),
            "{}",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{CARD}/comment"),
            &pairs(&signed),
            &comment,
        ),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{CARD}/comment"),
            &pairs(&keyed),
            &comment,
        ),
        http(listen, "GET", "/v1/boards", &pairs(&signed), ""),
        http(listen, "DELETE", &card, &pairs(&signed), ""),
        http(
            listen,
            "GET",
            "/v1/orgs/local/cards/%FF",
            &pairs(&signed),
            "",
        ),
        http(
            listen,
            "POST",
            "/v1/orgs/local/cards/%FF/comment",
            &pairs(&by(token, Some("comment-1"))),
            &comment,
        ),
        read_in(BETA, listen, token, CARD),
    ]
}

/// Each refusal answers the HTTP status of its class, in an envelope that the contract admits, whatever endpoint refuses it, and a path that no endpoint reads among them.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and the card 1 is created; then are sent: a call with no token; a read of a card that no one created; a command that this program does not know; a comment with no key; a key given again with another command; a path that no endpoint holds; a method that its path does not take; a read and a comment whose `{card}` is no text of UTF-8 once its percent-encoding is read; a read of the card 1 at the address of the organisation `beta`, by the token of `local`.
///
/// Expected behavior:
/// - they answer 401 `not_signed_in`, 404 `no_card`, 422 `bad_request`, 422 `bad_key`, 409 `key_reused`, 422 `bad_request` for each of the next four, and 404 `no_organisation`, each with a fix;
/// - the contract admits each.
#[tokio::test]
async fn each_refusal_answers_its_classs_status() {
    let test = fresh().await;
    let policy = folder("endpoints statuses", "OPS", "grace@example.com");
    let server = served(&test, &policy, "statuses", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    let answers = each_class(listen, &token);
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
            (404, "no_organisation".to_owned()),
        ]
    );
    for (_, answer) in &answers {
        assert!(admitted(COMMITTED, answer), "{answer}");
        assert!(answer["fix"].is_string(), "{answer}");
    }
}

/// Sends to `listen` the requests that `a_request_that_breaks_two_steps_is_refused_by_the_first` tells, in its order, by `token` where one shows a token; returns what each answers.
pub(crate) fn two_steps(listen: SocketAddr, token: &str) -> [(u16, Value); 14] {
    let signed = by(token, None);
    let keyed = by(token, Some("comment-1"));
    let comment = format!("/v1/orgs/local/cards/{CARD}/comment");
    let expecting = format!("{comment}?{EXPECT}=0");

    [
        http(
            listen,
            "POST",
            "/v1/orgs/local/cards/%FF/comment",
            &[],
            "no JSON",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/%FF/cards/{CARD}/comment"),
            &[],
            "no JSON",
        ),
        http(
            listen,
            "GET",
            &format!("/v1/orgs/beta/cards/{CARD}"),
            &[],
            "",
        ),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/beta/cards/{CARD}/frobnicate"),
            &pairs(&signed),
            "no JSON",
        ),
        http(
            listen,
            "GET",
            &format!("/v1/orgs/local/cards/{OTHER}"),
            &[],
            "",
        ),
        http(listen, "GET", "/v1/orgs/local/cards/not-a-card", &[], ""),
        http(listen, "POST", "/v1/orgs/local/cards", &[], "no JSON"),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{CARD}/frobnicate"),
            &pairs(&signed),
            "no JSON",
        ),
        http(listen, "POST", &comment, &pairs(&signed), "no JSON"),
        stated_past(listen, token, "/v1/orgs/local/cards"),
        stated_past(listen, token, &comment),
        http(listen, "POST", &expecting, &pairs(&signed), "no JSON"),
        http(listen, "POST", &expecting, &pairs(&keyed), "no JSON"),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/local/cards/{OTHER}/comment"),
            &pairs(&keyed),
            "{}",
        ),
    ]
}

/// A request that breaks two steps at once is refused by the step that comes first, in the order of the endpoint's reading: the path, the token, the organisation, the command's name, its key, its query, its body, and then the board.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; then are sent: a comment, with no token, to a `{card}` that is no text of UTF-8, and one, with no token, to an `{org}` that is none; with no token, a read at the address of the organisation `beta`, which there is none of; by the first token, which is `local`'s, a command that the program does not know, at the address of `beta`, with no key; with no token, a read of a card that no one created, a read of a name that is no card, and a create with no key; a command that the program does not know, by the first token, with no key; a comment by it with no key and a body that is no JSON; a create and a comment by it, each with no key and a stated length past the limit, and no body; a comment by it with no key, whose query expects the revision 0, which is none, and a body that is no JSON; a comment by it, under a key, whose query expects the revision 0, which is none, and a body that is no JSON; a comment by it, under a key, of a body that is not a comment's arguments, to a card that no one created.
///
/// Expected behavior:
/// - each is refused by its first step: `bad_request`, twice, that no endpoint reads the path; `not_signed_in` at an organisation that is not the caller's, where no token says who the caller is; `no_organisation` before the command's name is read; `not_signed_in` for each of the three with no token at `local`, so that a caller with no token learns nothing of which cards exist; `bad_request` that the program knows no such command; `bad_key`, four times, before the query or any byte of the body is read; `bad_request` that the query expects no revision, before the body is read; `bad_request` that the body is not the comment's arguments.
#[tokio::test]
async fn a_request_that_breaks_two_steps_is_refused_by_the_first() {
    let test = fresh().await;
    let policy = folder("endpoints order", "OPS", "grace@example.com");
    let server = served(&test, &policy, "order", &[]);
    let token = server.token.clone();
    let listen = server.listen;
    let answers = two_steps(listen, &token);
    drop(server);
    test.remove().await.unwrap();

    for ((_, answer), (code, opening)) in answers.iter().zip(FIRST_STEPS) {
        let message = answer["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(self::code(answer), code, "{answer}");
        assert!(message.starts_with(opening), "{answer}");
    }
}

/// The code and the opening of the message that each request which breaks two steps meets, in the order in which `a_request_that_breaks_two_steps_is_refused_by_the_first` sends them.
const FIRST_STEPS: [(&str, &str); 14] = [
    (
        "bad_request",
        "No endpoint reads `POST /v1/orgs/local/cards/%FF/comment`",
    ),
    ("bad_request", "No endpoint reads `POST /v1/orgs/%FF/cards/"),
    ("not_signed_in", SIGNED_OUT),
    (
        "no_organisation",
        "The address names no organisation of the caller's.",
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

/// The message of a request that shows no token of ours.
const SIGNED_OUT: &str =
    "The request shows no token of ours that this endpoint takes and the program keeps.";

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
