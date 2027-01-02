// SPDX-License-Identifier: Apache-2.0
//! The forge's answers that give no token, or that revoke none, each read as what whoever asked can do next, as law 30 of `docs/spec/landing.md` states them.

use firstorder_landing_infrastructure::{ADDRESS, GitHubTokens};
use jiff::Timestamp;
use landing_domain::ForgeRights;
use landing_ports::{Failed, ForgeTokens as _, Unminted, Unrevoked};
use outward::{Does, TestServer};
use serde_json::{Value, json};

use super::{answers, app, asked_of, body, key, made_up, mint, reading, revoke, since_made, token};

/// The header of the planted answers' time: 31 December 2026, 12:00:01 UTC.
pub(super) const DATE: &str = "date: Thu, 31 Dec 2026 12:00:01 GMT\r\n";

/// Returns an answer of `status` with `headers`, whose body is a sentence of the forge's.
pub(super) fn refusal(status: &str, headers: &str) -> Does {
    answers(status, headers, &json!({"message": "planted"}).to_string())
}

/// Returns the failure of a forge that takes no question until `seconds` past the planted answers' time.
pub(super) fn limited(seconds: i64) -> Failed {
    let until = Timestamp::from_second(1_798_718_401 + seconds).unwrap();
    Failed::Limited {
        until: until.into(),
    }
}

/// Each answer of the forge that gives no token is what whoever asked can do next, and the forge is asked no second time.
///
/// Scenario: a token is asked for, and the forge answers each in turn: 401; 403, as for an installation that is suspended; 403 with a date and `retry-after: 30`; 429 with a date; 404; 422, as for a repository that the installation does not cover; 408; 503; 302 to another address; 201 with a body that is no JSON; and 201 with a token of no end, with an empty one, and with one that holds a line's end.
///
/// Expected behavior:
/// - 401 is a refused proof;
/// - the first 403, the 404 and the 422 say that the forge gives no such token;
/// - the second 403 is a limit until 30 seconds after the date, and the 429 one until a minute after it;
/// - 408 and 503 are a forge that did not answer, and each of the rest an answer that the program cannot read;
/// - each was one question.
#[tokio::test]
async fn each_answer_that_gives_no_token_is_its_failure() {
    let given = |change: &dyn Fn(&mut Value)| {
        let mut body = body(&made_up(), &reading());
        change(&mut body);
        answers("201 Created", "", &body.to_string())
    };
    let retried = format!("{DATE}retry-after: 30\r\n");
    let unreadable = Unminted::Failed(Failed::Unreadable);
    let unreachable = Unminted::Failed(Failed::Unreachable);

    for (case, planted, expected) in [
        (
            "401",
            refusal("401 Unauthorized", ""),
            Unminted::Failed(Failed::Refused),
        ),
        ("403", refusal("403 Forbidden", ""), Unminted::NotGiven),
        (
            "403 with retry-after",
            refusal("403 Forbidden", &retried),
            Unminted::Failed(limited(30)),
        ),
        (
            "429",
            refusal("429 Too Many Requests", DATE),
            Unminted::Failed(limited(60)),
        ),
        ("404", refusal("404 Not Found", ""), Unminted::NotGiven),
        (
            "422",
            refusal("422 Unprocessable Entity", ""),
            Unminted::NotGiven,
        ),
        ("408", refusal("408 Request Timeout", ""), unreachable),
        ("503", refusal("503 Service Unavailable", ""), unreachable),
        (
            "302",
            refusal("302 Found", "location: http://127.0.0.1/elsewhere\r\n"),
            unreadable,
        ),
        ("no JSON", answers("201 Created", "", "made up"), unreadable),
        (
            "no end",
            given(&|body| {
                body.as_object_mut().unwrap().remove("expires_at");
            }),
            unreadable,
        ),
        (
            "empty",
            given(&|body| body["token"] = json!("")),
            unreadable,
        ),
        (
            "a line's end",
            given(&|body| body["token"] = json!("made\nup")),
            unreadable,
        ),
    ] {
        let (mut server, tokens) = asked_of(vec![planted], Some(key()));

        let minted = mint(&tokens, ForgeRights::Reading).await;

        assert_eq!(minted, Err(expected), "{case}");
        assert_eq!(server.heard().len(), 1, "{case}");
    }
}

/// No token is asked for at an address where a proof or a token could be read on the way.
///
/// Scenario: the tokens of an app are made at a name asked in the clear, and then at GitHub's own address.
///
/// Expected behavior:
/// - the first is refused, and the refusal says which addresses may be asked;
/// - GitHub's own address makes them.
#[tokio::test]
async fn tokens_are_asked_for_at_no_address_where_one_could_be_read_on_the_way() {
    let made_at = |address: &str| {
        let (_server, outward) = TestServer::start(vec![], None).unwrap();
        GitHubTokens::new(outward, address, Some(app(key()))).err()
    };

    assert_eq!(
        made_at("http://forge.example").unwrap().to_string(),
        "GitHub's client could not be made: its address is none of https, nor of http at a loopback address, written as an address, or it names a user"
    );
    assert_eq!(made_at(ADDRESS), None);
}

/// A token that the forge takes no more is revoked.
///
/// Scenario: a made-up token that was made half an hour ago is revoked, which the forge answers with 401, as it answers a token that ended or was revoked before.
///
/// Expected behavior:
/// - the token is revoked, and that is no failure;
/// - the forge was asked once.
#[tokio::test]
async fn a_token_that_is_gone_already_is_revoked() {
    let (mut server, tokens) = asked_of(vec![refusal("401 Unauthorized", "")], Some(key()));

    assert_eq!(revoke(&tokens).await, Ok(()));

    assert_eq!(server.heard().len(), 1);
}

/// A new token that the forge does not take is one that it does not know yet, and not one that is gone, since it works a moment later.
///
/// Scenario: a made-up token that ends at 13:00, and so was made at 12:00, is revoked as soon as it was made, and then 59, 60 and 61 seconds after, each of which the forge answers with 401.
///
/// Expected behavior:
/// - up to 60 seconds after it was made, the forge does not know the token yet;
/// - at 61 seconds, it is revoked;
/// - each was one question.
#[tokio::test]
async fn a_token_that_the_forge_does_not_know_yet_is_not_taken_for_gone() {
    for (seconds, expected) in [
        (0, Err(Unrevoked::NotKnownYet)),
        (59, Err(Unrevoked::NotKnownYet)),
        (60, Err(Unrevoked::NotKnownYet)),
        (61, Ok(())),
    ] {
        let (mut server, tokens) = asked_of(vec![refusal("401 Unauthorized", "")], Some(key()));

        let revoked = tokens.revoke(&token(&made_up()), since_made(seconds)).await;

        assert_eq!(revoked, expected, "{seconds} seconds after it was made");
        assert_eq!(server.heard().len(), 1, "{seconds} seconds after");
    }
}

/// Each answer of the forge that does not say that a token is gone is a failure, since the token may still open what it opened.
///
/// Scenario: a made-up token that was made half an hour ago is revoked, and the forge answers each in turn: 403; 403 with a date and `retry-after: 30`; 429 with a date; 404; 422; 503; and 302 to another address.
///
/// Expected behavior:
/// - the second is a limit until 30 seconds after the date, and the third one until a minute after it;
/// - 503 is a forge that did not answer, and each of the rest an answer that the program cannot read;
/// - each was one question.
#[tokio::test]
async fn each_answer_that_revokes_nothing_is_its_failure() {
    let retried = format!("{DATE}retry-after: 30\r\n");
    for (case, planted, expected) in [
        ("403", refusal("403 Forbidden", ""), Failed::Unreadable),
        (
            "403 with retry-after",
            refusal("403 Forbidden", &retried),
            limited(30),
        ),
        ("429", refusal("429 Too Many Requests", DATE), limited(60)),
        ("404", refusal("404 Not Found", ""), Failed::Unreadable),
        (
            "422",
            refusal("422 Unprocessable Entity", ""),
            Failed::Unreadable,
        ),
        (
            "503",
            refusal("503 Service Unavailable", ""),
            Failed::Unreachable,
        ),
        (
            "302",
            refusal("302 Found", "location: http://127.0.0.1/elsewhere\r\n"),
            Failed::Unreadable,
        ),
    ] {
        let (mut server, tokens) = asked_of(vec![planted], Some(key()));

        let revoked = revoke(&tokens).await;

        assert_eq!(revoked, Err(Unrevoked::Failed(expected)), "{case}");
        assert_eq!(server.heard().len(), 1, "{case}");
    }
}
