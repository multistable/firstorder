// SPDX-License-Identifier: Apache-2.0
//! How an answer is written alike at every endpoint, held to each byte of its body, to its status and to its media type.

use std::collections::BTreeMap;

use axum::body::to_bytes;
use axum::http::{Method, Uri, header};
use axum::response::Response;
use firstorder_http::{
    Asked, Failed, Stop, addresses, answered, bug, failed, judged, lines, not_looked_up, nowhere,
    refused, unread,
};
use serde_json::json;
use wire::endpoints::{COMMAND_AT, Endpoint, declared};
use wire::{Code, Open, Refusal};

/// A token's text, which whoever means its id puts into a path by mistake.
const TOKEN: &str = "fo_laptop_acme_abcdefghijklmnopqrstuvwxyz";

/// Returns the status of `response`, its media type, and its body as text.
async fn read(response: Response) -> (u16, String, String) {
    let status = response.status().as_u16();
    let media = response.headers()[header::CONTENT_TYPE].to_str().unwrap();
    let media = media.to_owned();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, media, String::from_utf8(body.into()).unwrap())
}

/// Returns what [`read`] gives of an answer of `status` whose body is `body`, one object of JSON.
fn object(status: u16, body: &str) -> (u16, String, String) {
    (status, "application/json".to_owned(), body.to_owned())
}

/// Returns what a request asks that sends the command `edit` to the card 1 of `acme`.
fn edit() -> Asked {
    let uri = Uri::from_static("/v1/orgs/acme/cards/1/edit");
    Asked::new("edit", COMMAND_AT, &uri)
}

/// Returns what [`read`] gives of the answer to the command [`edit`], which `stop` refused.
async fn stopped(stop: Stop) -> (u16, String, String) {
    read(refused(&edit(), stop)).await
}

/// A result is answered 200, in the envelope that every command answers.
///
/// Scenario: the command `edit` gives the revision 2.
///
/// Expected behavior:
/// - the answer is 200, and its one object of JSON says that `edit` did what was asked, with the result, and nothing to run next.
#[tokio::test]
async fn a_result_is_answered_in_the_envelope() {
    let answer = read(answered(&edit(), json!({ "revision": 2 })).unwrap()).await;

    let body = r#"{"ok":true,"command":"edit","result":{"revision":2},"next_actions":[]}"#;
    assert_eq!(answer, object(200, body));
}

/// A refusal is answered with the HTTP status of its class, in the envelope that every command answers, with its fix.
///
/// Scenario: the command `edit` is refused by a code of each class: `no_card`, `stale`, `not_signed_in`, `person_only`, `bad_request`, `busy`, `bug` and `usage`.
///
/// Expected behavior:
/// - the statuses are 404, 409, 401, 403, 422, 503, 500 and 400;
/// - the first answer's one object of JSON holds the command, the code, its class, the sentence, that it is not worth sending again, the fix, and nothing to run next.
#[tokio::test]
async fn a_refusal_is_answered_with_its_classs_status() {
    let mut answers = Vec::new();
    for code in [
        Code::NoCard,
        Code::Stale,
        Code::NotSignedIn,
        Code::PersonOnly,
        Code::BadRequest,
        Code::Busy,
        Code::Bug,
        Code::Usage,
    ] {
        let stop = Stop::new(code, "It was not done.", "Do it otherwise.");
        answers.push(stopped(stop).await);
    }

    let statuses: Vec<u16> = answers.iter().map(|(status, _, _)| *status).collect();
    assert_eq!(statuses, [404, 409, 401, 403, 422, 503, 500, 400]);
    let body = r#"{"ok":false,"command":"edit","error":{"code":"no_card","class":"not_found","message":"It was not done.","retryable":false},"fix":"Do it otherwise.","next_actions":[]}"#;
    assert_eq!(answers[0], object(404, body));
}

/// A page of lines is answered 200, each line one object of JSON that a line feed ends.
///
/// Scenario: a page of two lines is answered, and then one of none.
///
/// Expected behavior:
/// - the first holds the two in their order, each ended by a line feed, and the second nothing;
/// - each says that it is lines of JSON.
#[tokio::test]
async fn a_page_is_answered_as_lines() {
    let two = read(lines(&[json!({ "seq": 1 }), json!({ "seq": 2 })]).unwrap()).await;
    let none = read(lines::<u8>(&[]).unwrap()).await;

    let page = |text: &str| (200, "application/x-ndjson".to_owned(), text.to_owned());
    assert_eq!(two, page("{\"seq\":1}\n{\"seq\":2}\n"));
    assert_eq!(none, page(""));
}

/// What does not write as JSON is answered as a fault of the program's own, and never as a part of what was to be said.
///
/// Scenario: a map whose names are no text, which JSON cannot hold, is given as a command's result, and then as the second line of a page whose first line does write.
///
/// Expected behavior:
/// - each is refused as the `bug` of the code `unwritten`, and so with nothing of the first line;
/// - it is answered 500, and its one object of JSON holds the code as its reason, a sentence that names it, and to report the refusal.
#[tokio::test]
async fn an_answer_that_does_not_write_is_a_bug() {
    let unnamed = BTreeMap::from([((1, 2), 3)]);

    let result = answered(&edit(), &unnamed).unwrap_err();
    let page = lines(&[BTreeMap::new(), unnamed]).unwrap_err();
    let answer = stopped(result.clone()).await;

    let body = r#"{"ok":false,"command":"edit","error":{"code":"bug","class":"bug","message":"The request was not answered: it failed as `unwritten`.","retryable":false,"reason":"unwritten"},"fix":"Report the refusal, with the request that met it.","next_actions":[]}"#;
    assert_eq!([&result, &page], [&bug("unwritten"); 2]);
    assert_eq!(answer, object(500, body));
}

/// A path that is no text is refused in one sentence, which names the parts that such a path has, with the fix that the endpoint's context gives.
///
/// Scenario: a `GET` of `/v1/things/%FF?page=1` is answered as one whose path is no text, where the path of such an endpoint holds a `{thing}`.
///
/// Expected behavior:
/// - it is 422 `bad_request`, of the method and the path as they were sent, without the query;
/// - its sentence names the part, and its fix is the one that was given.
#[tokio::test]
async fn a_path_that_is_no_text_is_refused_in_one_sentence() {
    let uri = Uri::from_static("/v1/things/%FF?page=1");

    let answer = read(unread(
        &Method::GET,
        &uri,
        "a `{thing}`",
        "Name the thing by its id.",
    ))
    .await;

    let body = r#"{"ok":false,"command":"GET /v1/things/%FF","error":{"code":"bad_request","class":"invalid","message":"No endpoint reads `GET /v1/things/%FF`: a `{thing}` of its path is no text of UTF-8 once its percent-encoding is read.","retryable":false},"fix":"Name the thing by its id.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A path or a method that no endpoint holds is refused in one sentence, with the fix that says the endpoints that there are.
///
/// Scenario: a `PUT` of `/v1/things/1?page=1` is answered as one that no endpoint holds.
///
/// Expected behavior:
/// - it is 422 `bad_request`, of the method and the path as they were sent, without the query, with the fix that was given.
#[tokio::test]
async fn a_path_that_no_endpoint_holds_is_refused_in_one_sentence() {
    let uri = Uri::from_static("/v1/things/1?page=1");

    let answer = read(nowhere(&Method::PUT, &uri, "Send another.")).await;

    let body = r#"{"ok":false,"command":"PUT /v1/things/1","error":{"code":"bad_request","class":"invalid","message":"No endpoint answers `PUT /v1/things/1`.","retryable":false},"fix":"Send another.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A path that holds no token's text is said back as it was sent, by each byte of it.
///
/// Scenario: a `PUT` of a path that no endpoint holds is answered, one part of which holds `fo_` further in, one is `fo`, one is percent-encoded and opens otherwise once it is read, and the last is empty.
///
/// Expected behavior:
/// - what was asked, and the sentence, hold the path as it was sent.
#[tokio::test]
async fn a_path_that_holds_no_token_is_said_back_as_it_was_sent() {
    let uri = Uri::from_static("/v1/orgs/acme/tokens/info_1/fo/%66o-1/");

    let answer = read(nowhere(&Method::PUT, &uri, "Send another.")).await;

    let body = r#"{"ok":false,"command":"PUT /v1/orgs/acme/tokens/info_1/fo/%66o-1/","error":{"code":"bad_request","class":"invalid","message":"No endpoint answers `PUT /v1/orgs/acme/tokens/info_1/fo/%66o-1/`.","retryable":false},"fix":"Send another.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A token's text in a path whose method no endpoint holds is said back nowhere in the answer.
///
/// Scenario: a `GET` of the path of one token, which names it by its text, is answered as one that no endpoint holds.
///
/// Expected behavior:
/// - the text is nowhere in the answer;
/// - what was asked, and the sentence, hold `{token}` in its place.
#[tokio::test]
async fn a_tokens_text_is_not_said_back_where_no_endpoint_holds_the_method() {
    let uri = format!("/v1/orgs/acme/tokens/{TOKEN}").parse().unwrap();

    let answer = read(nowhere(&Method::GET, &uri, "Send another.")).await;

    assert!(!answer.2.contains(TOKEN), "{}", answer.2);
    let body = r#"{"ok":false,"command":"GET /v1/orgs/acme/tokens/{token}","error":{"code":"bad_request","class":"invalid","message":"No endpoint answers `GET /v1/orgs/acme/tokens/{token}`.","retryable":false},"fix":"Send another.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A token's text in a path that no endpoint holds, since a `/` follows it, is said back nowhere in the answer.
///
/// Scenario: a `DELETE` of the path of one token, which names it by its text and ends with a `/`, is answered as one that no endpoint holds.
///
/// Expected behavior:
/// - the text is nowhere in the answer;
/// - what was asked, and the sentence, hold `{token}` in its place, and the last `/`.
#[tokio::test]
async fn a_tokens_text_that_a_slash_follows_is_not_said_back() {
    let uri = format!("/v1/orgs/acme/tokens/{TOKEN}/").parse().unwrap();

    let answer = read(nowhere(&Method::DELETE, &uri, "Send another.")).await;

    assert!(!answer.2.contains(TOKEN), "{}", answer.2);
    let body = r#"{"ok":false,"command":"DELETE /v1/orgs/acme/tokens/{token}/","error":{"code":"bad_request","class":"invalid","message":"No endpoint answers `DELETE /v1/orgs/acme/tokens/{token}/`.","retryable":false},"fix":"Send another.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A token's text that bytes which are no text follow, in the same part of a path, is said back nowhere in the answer.
///
/// Scenario: a `DELETE` of the path of one token, which names it by its text and `%FF` after it, is answered as one whose path is no text.
///
/// Expected behavior:
/// - the text is nowhere in the answer;
/// - what was asked, and the sentence, hold `{token}` in the place of the whole part.
#[tokio::test]
async fn a_tokens_text_that_no_text_follows_is_not_said_back() {
    let uri = format!("/v1/orgs/acme/tokens/{TOKEN}%FF").parse().unwrap();

    let answer = read(unread(
        &Method::DELETE,
        &uri,
        "a `{token}`",
        "Name it by its id.",
    ))
    .await;

    assert!(!answer.2.contains(TOKEN), "{}", answer.2);
    let body = r#"{"ok":false,"command":"DELETE /v1/orgs/acme/tokens/{token}","error":{"code":"bad_request","class":"invalid","message":"No endpoint reads `DELETE /v1/orgs/acme/tokens/{token}`: a `{token}` of its path is no text of UTF-8 once its percent-encoding is read.","retryable":false},"fix":"Name it by its id.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A token's text whose first letter is percent-encoded is said back nowhere in the answer, in that form or in its own.
///
/// Scenario: a `GET` of the path of one token, which names it by its text with `%66` for its first letter, is answered as one that no endpoint holds.
///
/// Expected behavior:
/// - what follows the first letter, which both forms hold, is nowhere in the answer;
/// - what was asked, and the sentence, hold `{token}` in its place.
#[tokio::test]
async fn a_tokens_text_that_is_percent_encoded_is_not_said_back() {
    let rest = TOKEN.strip_prefix('f').unwrap();
    let uri = format!("/v1/orgs/acme/tokens/%66{rest}").parse().unwrap();

    let answer = read(nowhere(&Method::GET, &uri, "Send another.")).await;

    assert!(!answer.2.contains(rest), "{}", answer.2);
    let body = r#"{"ok":false,"command":"GET /v1/orgs/acme/tokens/{token}","error":{"code":"bad_request","class":"invalid","message":"No endpoint answers `GET /v1/orgs/acme/tokens/{token}`.","retryable":false},"fix":"Send another.","next_actions":[]}"#;
    assert_eq!(answer, object(422, body));
}

/// A credential that the store did not look up is refused as what may pass, in a sentence that says what the store did not say, and that nothing was done.
///
/// Scenario: a request whose token was not looked up is refused.
///
/// Expected behavior:
/// - it is 503 `busy`, worth sending again, and says so.
#[tokio::test]
async fn a_token_that_was_not_looked_up_is_busy() {
    let answer = stopped(not_looked_up("whose the request's token is")).await;

    let body = r#"{"ok":false,"command":"edit","error":{"code":"busy","class":"transient","message":"The store did not answer in time, or the connection to it went, before it said whose the request's token is, so nothing that the request asks was done.","retryable":true},"fix":"Make the same request again once the store answers.","next_actions":[]}"#;
    assert_eq!(answer, object(503, body));
}

/// A failure is answered `busy`, in the words of whoever asks, where the same request may pass, and never else: one that no trying mends is a `bug`, by its code alone, so that nobody is asked to try it again.
///
/// Scenario: a request fails as `timed_out`, which may pass, and another as `refused`, which may not; each comes with the same words for a store that is busy.
///
/// Expected behavior:
/// - the first is 503 `busy`, worth sending again, in those words, and its code is not told;
/// - the second is 500 `bug`, not worth sending again, whose reason and sentence name its code, and which holds none of those words.
#[tokio::test]
async fn a_failure_that_may_not_pass_is_a_bug_and_never_busy() {
    let busy = Stop::new(Code::Busy, "It may have been kept.", "Ask for it again.");
    let of = |code, may_pass| failed(Failed { code, may_pass }, busy.clone());

    let passing = stopped(of("timed_out", true)).await;
    let lasting = stopped(of("refused", false)).await;

    let body = r#"{"ok":false,"command":"edit","error":{"code":"busy","class":"transient","message":"It may have been kept.","retryable":true},"fix":"Ask for it again.","next_actions":[]}"#;
    assert_eq!(passing, object(503, body));
    let body = r#"{"ok":false,"command":"edit","error":{"code":"bug","class":"bug","message":"The request was not answered: it failed as `refused`.","retryable":false,"reason":"refused"},"fix":"Report the refusal, with the request that met it.","next_actions":[]}"#;
    assert_eq!(lasting, object(500, body));
}

/// What a use case refused is answered in its own words, with what its code says to do about it; but a failure of a store's is answered as every failure is, and its sentence, which may hold what somebody wrote, is not said.
///
/// Scenario: a use case refuses with `no_card`; with a `bug` whose reason is the failure's code `timed_out`, and whose sentence holds the word `Flaky`; and with a `bug` of no reason; and the context says of `no_card` to name another, and of any other code to report it.
///
/// Expected behavior:
/// - the first is refused in its sentence, with the context's fix;
/// - the second is refused as the failure `timed_out`, in a sentence that does not hold the word;
/// - the third is refused in its sentence, with what the context says of `bug`.
#[test]
fn a_use_cases_refusal_has_its_codes_fix_and_a_stores_failure_none_of_its_words() {
    let fix = |code: &Open<Code>| {
        if *code == Code::NoCard {
            "Name another."
        } else {
            "Tell its maker."
        }
    };
    let no_card = Refusal::new(Code::NoCard, "There is no card 1.");
    let failed = Refusal::new(Code::Bug, "It timed out on Flaky.").with_reason("timed_out");
    let broken = Refusal::new(Code::Bug, "The card has no title.");

    let answers = [no_card, failed, broken].map(|refusal| judged(refusal, fix));

    assert_eq!(
        answers,
        [
            Stop::new(Code::NoCard, "There is no card 1.", "Name another."),
            Stop::of(
                Refusal::new(
                    Code::Bug,
                    "The request was not answered: it failed as `timed_out`."
                )
                .with_reason("timed_out"),
                "Report the refusal, with the request that met it."
            ),
            Stop::new(Code::Bug, "The card has no title.", "Tell its maker."),
        ]
    );
}

/// The addresses of some rows of the table are named in the rows' order, each once, as a sentence names several things, or one.
///
/// Scenario: the addresses are named of the rows of the collections `deliveries`, `tags` and `cards`, each alone, and of no row.
///
/// Expected behavior:
/// - each address stands in marks of its own, two joined by `and`, and more by commas with an `and` before the last;
/// - the one address of every command on a card is named once;
/// - no row has nothing named.
#[test]
fn the_addresses_of_rows_are_named_each_once_in_their_order() {
    let of = |collection| {
        let rows = declared().filter(|row: &&Endpoint| row.collection == collection);
        addresses(rows)
    };

    assert_eq!(of("deliveries"), "`POST /v1/deliveries/{app}`");
    assert_eq!(
        of("tags"),
        "`GET /v1/orgs/{org}/tags` and `GET /v1/orgs/{org}/tags/{tag}`"
    );
    assert_eq!(
        of("cards"),
        "`GET /v1/orgs/{org}/cards`, `POST /v1/orgs/{org}/cards`, `POST /v1/orgs/{org}/cards/{card}/{command}`, `GET /v1/orgs/{org}/cards/{card}` and `GET /v1/orgs/{org}/cards/{card}/why`"
    );
    assert_eq!(of("none"), "");
}
