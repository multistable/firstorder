// SPDX-License-Identifier: Apache-2.0
//! The one reader of a command, at the two addresses whose path names one, a card's and a turn's, and at the one that makes a card.

use std::num::NonZeroU32;

use axum::body::Body;
use axum::http::Request;
use axum::http::request::Parts;
use firstorder_http::{Asked, CommandSent, Stop, command, creation};
use serde_json::json;
use wire::Code;
use wire::board::{Command, Create};
use wire::endpoints::{Address, COMMAND_AT, CREATE_AT, TURN_COMMAND_AT};

/// The arguments of `tag`, which add the tag `urgent`.
const URGENT: &str = r#"{"tag":"urgent"}"#;

/// The arguments of `create`, which make a card of the title `Flaky`.
const FLAKY: &str = r#"{"id":"00000000-0000-4000-8000-000000000001","title":"Flaky","tags":[]}"#;

/// Returns the head and the body of a request under the key `key`, or none, whose query is `query`, with its `?`, and whose body is `args`.
fn request(key: Option<&str>, query: &str, args: &str) -> (Parts, Body) {
    let mut request = Request::builder().uri(format!("/v1/orgs/acme/cards{query}"));
    if let Some(key) = key {
        request = request.header("idempotency-key", key);
    }
    let request = request.body(Body::from(args.to_owned())).unwrap();
    request.into_parts()
}

/// Returns what is read of the request of [`request`] as the command `name`, at the address `at`.
async fn sent(
    (name, at): (&str, Address),
    key: Option<&str>,
    query: &str,
    args: &str,
) -> Result<CommandSent, Stop> {
    let (head, args) = request(key, query, args);
    command(&Asked::new(name, at, &head.uri), &head, args).await
}

/// Returns what is read of the request of [`request`] as the making of a card.
async fn made(key: Option<&str>, args: &str) -> Result<(String, Create), Stop> {
    let (head, args) = request(key, "", args);
    let made = creation(&Asked::new("create", CREATE_AT, &head.uri), &head, args).await;
    made.map(|(key, create)| (key.as_str().to_owned(), create))
}

/// Returns the refusal of a command's request by `code`, which says `message`, with `fix`.
fn refused<T>(code: Code, message: &str, fix: &str) -> Result<T, Stop> {
    Err(Stop::new(code, message, fix))
}

/// A command is read alike whoever sends it, with its key and with the revision of its card where it names one; and a create names none, since the card that it makes has none yet, whatever its query says.
///
/// Scenario: a person sends `tag` to a card that they expect at the revision 4; a turn sends the same with no query, and a `create` whose query says the revision 4; and a person makes the same card. Each request has a key of its own.
///
/// Expected behavior:
/// - each command is read with its arguments and its key;
/// - the first expects the revision 4, and the two others none.
#[tokio::test]
async fn a_command_is_read_alike_whoever_sends_it() {
    let persons = sent(("tag", COMMAND_AT), Some("tag-1"), "?expect=4", URGENT).await;
    let turns = sent(("tag", TURN_COMMAND_AT), Some("tag-2"), "", URGENT).await;
    let create = ("create", TURN_COMMAND_AT);
    let create = sent(create, Some("create-1"), "?expect=4", FLAKY).await;
    let made = made(Some("create-2"), FLAKY).await;

    let flaky: Create = serde_json::from_str(FLAKY).unwrap();
    let tag = json!({ "command": "tag", "args": { "tag": "urgent" } });
    let tag: Command = serde_json::from_value(tag).unwrap();
    let read = |command: &Command, key: &str, expect| {
        Ok(CommandSent {
            command: command.clone(),
            key: key.parse().unwrap(),
            expect,
        })
    };
    assert_eq!(persons, read(&tag, "tag-1", NonZeroU32::new(4)));
    assert_eq!(turns, read(&tag, "tag-2", None));
    assert_eq!(
        create,
        read(&Command::Create(flaky.clone()), "create-1", None)
    );
    assert_eq!(made, Ok(("create-2".to_owned(), flaky)));
}

/// A command is refused by the first thing that is wrong with it, in one sentence for each, which is the same whoever sends it; and a key that is none is not said back.
///
/// Scenario: at the address of a card's commands, and at that of a turn's, is sent a command of no name of ours, with no key, a query that expects the revision 0 and a body that is no JSON; and then `tag` with each of these mended in its turn, a key that holds a space before the key that is one, and a body of no fields before the last.
///
/// Expected behavior:
/// - each is refused by its first fault: that there is no such command; that it holds no key, and then that the key is none; the query; that the body is no JSON; and that it is not what `tag` takes;
/// - each refusal is the one that this test writes out.
#[tokio::test]
async fn a_command_is_refused_by_its_first_fault_in_one_sentence() {
    for at in [COMMAND_AT, TURN_COMMAND_AT] {
        let (named, tag) = (("frobnicate", at), ("tag", at));
        let answers = [
            sent(named, None, "?expect=0", "no").await,
            sent(tag, None, "?expect=0", "no").await,
            sent(tag, Some("no key"), "?expect=0", "no").await,
            sent(tag, Some("tag-1"), "?expect=0", "no").await,
            sent(tag, Some("tag-1"), "", "no").await,
            sent(tag, Some("tag-1"), "", "{}").await,
        ];

        let [unknown, no_key, bad_key, query, no_json, no_tag] = answers;
        let a_key = "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, and the same key again only with the same command.";
        let arguments = "Send the arguments of `tag` as JSON, as the contract `contracts/commands.json` states them.";
        let unknown = format!("{:?}", unknown.unwrap_err());
        assert!(
            unknown.contains("knows no command `frobnicate`"),
            "{unknown}"
        );
        assert_eq!(
            no_key,
            refused(
                Code::BadKey,
                "The request holds no key for its command.",
                a_key
            )
        );
        assert_eq!(
            bad_key,
            refused(
                Code::BadKey,
                "The request's `Idempotency-Key` is not a key: a key is 1 to 255 characters of visible ASCII.",
                a_key
            )
        );
        assert_eq!(
            query,
            refused(
                Code::BadRequest,
                "The command's query gives `expect` a value that is no revision: it holds `expect` alone, at most once, with the revision of the card that the command expects.",
                "Send the command with no query, or with `?expect=<revision>`, a whole number from 1, as the card view shows the card's `revision`."
            )
        );
        assert_eq!(
            no_json,
            refused(
                Code::BadRequest,
                "The body of the `tag` is no JSON: expected ident at line 1 column 2.",
                arguments
            )
        );
        assert_eq!(
            no_tag,
            refused(
                Code::BadRequest,
                "The body is not what `tag` takes: missing field `tag`.",
                arguments
            )
        );
    }
}

/// A command that is none of ours is told which its address sends, and, where that sends no create, where one is made.
///
/// Scenario: the command `frobnicate` is sent to a card, and by a turn; and then `create` to a card.
///
/// Expected behavior:
/// - each is refused `bad_request`, by its name and its address;
/// - the fix of the first and the third names every command but `create`, in their order, with its address, and then where a card is made; that of the second names them all, and no other address.
#[tokio::test]
async fn a_command_that_is_none_is_told_which_its_address_sends() {
    let (key, query, body) = (Some("one"), "", "{}");
    let to_a_card = sent(("frobnicate", COMMAND_AT), key, query, body).await;
    let by_a_turn = sent(("frobnicate", TURN_COMMAND_AT), key, query, body).await;
    let create = sent(("create", COMMAND_AT), key, query, body).await;

    let all = Command::NAMES.join("`, `");
    let others = all.strip_prefix("create`, `").unwrap();
    let others = format!(
        "Send one of the commands `{others}` to `POST /v1/orgs/{{org}}/cards/{{card}}/{{command}}`, or `create` to `POST /v1/orgs/{{org}}/cards`."
    );
    let all = format!(
        "Send one of the commands `{all}` to `POST /v1/orgs/{{org}}/turns/{{card}}/{{turn}}/commands/{{command}}`."
    );
    let none = |message, fix: &str| refused(Code::BadRequest, message, fix);
    assert_eq!(
        to_a_card,
        none(
            "This program knows no command `frobnicate` that `POST /v1/orgs/{org}/cards/{card}/{command}` sends.",
            &others
        )
    );
    assert_eq!(
        by_a_turn,
        none(
            "This program knows no command `frobnicate` that `POST /v1/orgs/{org}/turns/{card}/{turn}/commands/{command}` sends.",
            &all
        )
    );
    assert_eq!(
        create,
        none(
            "This program knows no command `create` that `POST /v1/orgs/{org}/cards/{card}/{command}` sends.",
            &others
        )
    );
}

/// The making of a card is refused as a command is, by its key and then by its body.
///
/// Scenario: a card is made with no key and a body that is no JSON, and then under a key with that body, and with a body of no fields.
///
/// Expected behavior:
/// - the first is refused `bad_key`, and the two others `bad_request`, each in the sentence and with the fix that this test writes out.
#[tokio::test]
async fn a_making_is_refused_as_a_command_is() {
    let answers = [
        made(None, "no").await,
        made(Some("create-1"), "no").await,
        made(Some("create-1"), "{}").await,
    ];

    let arguments = "Send the arguments of `create` as JSON, as the contract `contracts/commands.json` states them.";
    assert_eq!(
        answers,
        [
            refused(
                Code::BadKey,
                "The request holds no key for its command.",
                "Send the command with a key of its own, of 1 to 255 characters of visible ASCII, and the same key again only with the same command."
            ),
            refused(
                Code::BadRequest,
                "The body of the `create` is no JSON: expected ident at line 1 column 2.",
                arguments
            ),
            refused(
                Code::BadRequest,
                "The body is not what `create` takes: missing field `id` at line 1 column 2.",
                arguments
            ),
        ]
    );
}

/// A person's making of a card passes over a field that it does not know, whatever stands in it.
///
/// Scenario: a person makes a card by a body whose field `x`, which is none of a card's, is a number past the greatest that a program keeps.
///
/// Expected behavior:
/// - the card is read as it is from the same body without `x`.
#[tokio::test]
async fn a_making_passes_over_a_field_that_it_does_not_know() {
    let fields = FLAKY.strip_suffix('}').unwrap();

    let read = made(Some("create-1"), &format!(r#"{fields},"x":1e999}}"#)).await;

    assert_eq!(read, made(Some("create-1"), FLAKY).await);
    assert!(read.is_ok(), "{read:?}");
}

/// A text that stands in the place of a list is said back by neither reader, that of a command and that of the making of a card: it may be words that somebody put in the wrong place.
///
/// Scenario: a turn sends a `create`, and a person makes a card, each under a key and with words of a card in the place of its tags, which are a list.
///
/// Expected behavior:
/// - each is refused in the sentence that this test writes out, which says that a text was there, and holds none of its words.
#[tokio::test]
async fn neither_reader_says_back_a_text_in_the_place_of_a_list() {
    let worded = FLAKY.replace("[]", r#""Grace said no""#);
    let (create, key) = (("create", TURN_COMMAND_AT), Some("create-1"));

    let by_a_turn = sent(create, key, "", &worded).await.map(|_| ());
    let by_a_person = made(key, &worded).await.map(|_| ());

    let arguments = "Send the arguments of `create` as JSON, as the contract `contracts/commands.json` states them.";
    for (answer, place) in [(by_a_turn, ""), (by_a_person, " at line 1 column 83")] {
        let message = format!(
            "The body is not what `create` takes: invalid type: string \"\u{2026}\", expected a sequence{place}."
        );
        assert_eq!(answer, refused(Code::BadRequest, &message, arguments));
    }
}
