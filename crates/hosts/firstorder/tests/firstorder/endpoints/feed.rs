// SPDX-License-Identifier: Apache-2.0
//! The pages of the feed, as `serve` answers them: to each caller the lines of its own organisation that it may read, after the line that its query names, and a refusal where the query holds what the endpoint does not read.

use serde_json::{Value, json};

use crate::calls::{BETA, CARD, beta, by, cards_of, feed_of, http, kept_token, pairs, served};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// The schema of what `GET /v1/orgs/{org}/feed` answers, as the repository holds it: of each line of a page, and of a refusal.
const FEED: &str = include_str!("../../../../../../contracts/feed.json");

/// Creates in the organisation `org` the card [`CARD`], by `token`, and returns the numbers of the lines that it wrote.
fn created(org: &str, listen: std::net::SocketAddr, token: &str) -> Vec<u64> {
    let body = json!({ "id": CARD, "title": "Export the log", "board": "fo", "tags": [] });
    let headers = by(token, Some("create-1"));
    let path = cards_of(org);
    let (status, answer) = http(listen, "POST", &path, &pairs(&headers), &body.to_string());
    assert_eq!(status, 200, "{answer}");
    serde_json::from_value(answer["result"]["seqs"].clone()).unwrap()
}

/// Returns the numbers of the lines that `page` holds, which each hold their payload, where it was answered 200, the contract admits each of its lines, and it ends for the reason `closed`, having read the log as far as `last`, the number of its last line, and names Grace, who wrote the last line of each page that holds one, and nobody else.
fn told((status, page): &(u16, Value), last: &[u64]) -> Vec<u64> {
    assert_eq!(*status, 200, "{page}");
    let lines = page.as_array().unwrap();
    assert!(lines.iter().all(|line| admitted(FEED, line)), "{page}");
    let (end, items) = lines.split_last().unwrap();
    let mut said = json!({"end": {"why": "closed", "after": last.last()}});
    if let Some(line) = items.last() {
        let grace = json!({"actor": line["item"]["actor"], "name": "Grace"});
        said["end"]["people"] = json!([grace]);
    }
    assert_eq!(end, &said);
    items
        .iter()
        .map(|line| {
            assert!(line["item"]["payload"].is_object(), "{line}");
            line["item"]["seq"].as_u64().unwrap()
        })
        .collect()
}

/// A page of the feed gives each caller the lines of its own organisation that it may read, one object of JSON a line, after the line that its query names, or of one card.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, so that its log holds its making and its first admin's grant; the organisation `beta` is made there, with a live token of its own; a card of one id is created in each. Then `local`'s feed is read by its first admin, whole, after its second line, of the card alone, and after the line that the end of the whole page says; whole by a laptop of `alan@example.com`, the policy's reporter; and by `beta`'s token; and `beta`'s by its own token and by `local`'s.
///
/// Expected behavior:
/// - the first admin reads the making, the grant and the card's lines; after the second, and of the card, the card's lines alone;
/// - after the end of the whole page, the first admin reads no line;
/// - the reporter reads the making and the card's lines, and not the grant;
/// - each page ends after the last line of its own organisation's log, and names whoever created the card, Grace, where it holds a line of it, and nobody else: not the platform, which made the organisation and gave the grant;
/// - `beta`'s caller reads the lines that its own create wrote, the log's first, and no other;
/// - each read of the other's feed is 404 `no_organisation`, in an envelope that the contract admits.
#[tokio::test]
async fn a_page_of_the_feed_is_answered_in_lines_to_its_own_organisations_callers() {
    let test = fresh().await;
    let policy = folder("feed pages", "OPS", "grace@example.com");
    let server = served(&test, &policy, "feed pages", &[]);
    let (listen, admin) = (server.listen, server.token.clone());
    let theirs = beta(&test, &policy).await;
    let reporter = kept_token(&local(&test), LOCAL, "alan@example.com").await;
    let card = created(LOCAL, listen, &admin);
    let other = created(BETA, listen, &theirs);

    let whole = feed_of(LOCAL, listen, &admin, "");
    let after = feed_of(LOCAL, listen, &admin, "?after=2");
    let of_card = feed_of(LOCAL, listen, &admin, &format!("?card={CARD}"));
    let end = whole.1.as_array().unwrap().last().unwrap();
    let next = format!("?after={}", end["end"]["after"]);
    let next = feed_of(LOCAL, listen, &admin, &next);
    let reporters = feed_of(LOCAL, listen, &reporter, "");
    let own = feed_of(BETA, listen, &theirs, "");
    let others = [
        feed_of(LOCAL, listen, &theirs, ""),
        feed_of(BETA, listen, &admin, ""),
    ];
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(card.first(), Some(&3));
    assert_eq!(told(&whole, &card), [&[1, 2], card.as_slice()].concat());
    assert_eq!(told(&after, &card), card);
    assert_eq!(told(&of_card, &card), card);
    assert_eq!(told(&next, &card), [0; 0]);
    assert_eq!(told(&reporters, &card), [&[1], card.as_slice()].concat());
    assert_eq!(other.first(), Some(&1));
    assert_eq!(told(&own, &other), other);
    assert_eq!(whole.1[1]["item"]["kind"], "grant.given");
    for (status, answer) in &others {
        assert!(admitted(FEED, answer), "{answer}");
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (404, &json!("no_organisation")),
            "{answer}"
        );
    }
}

/// A query that holds what the endpoint does not read is refused, and no page is answered in its place.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its feed is asked for with a name that the query does not hold, `follow` among them; with `after` twice, as two lines' numbers and as one and then no number, with no value, as 0 and as no number; and with `card` twice and as a card's key.
///
/// Expected behavior:
/// - each is 422 `bad_request`, in an envelope that the contract admits, whose sentence says which of the three it is and what the query holds;
/// - each says how the first page, the next and one card's lines are asked for.
#[tokio::test]
async fn a_query_that_the_feed_does_not_read_is_refused() {
    let test = fresh().await;
    let policy = folder("feed queries", "OPS", "grace@example.com");
    let server = served(&test, &policy, "feed queries", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    let twice = format!("?card={CARD}&card={CARD}");
    let unread = "holds a name that the endpoint does not read";
    let number = "gives `after` a value that is no line's number";
    let asked = [
        ("?follow=true", unread),
        ("?expect=1", unread),
        ("?after=1&after=2", "gives `after` more than once"),
        ("?after=1&after=first", "gives `after` more than once"),
        ("?after", number),
        ("?after=0", number),
        ("?after=first", number),
        (twice.as_str(), "gives `card` more than once"),
        ("?card=FO-1", "gives `card` a value that is no card's id"),
    ];

    let answers = asked.map(|(query, _)| feed_of(LOCAL, listen, &token, query));
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), (query, what)) in answers.iter().zip(asked) {
        assert!(admitted(FEED, answer), "{query}: {answer}");
        assert_eq!(
            (
                *status,
                &answer["error"]["code"],
                &answer["error"]["message"]
            ),
            (
                422,
                &json!("bad_request"),
                &json!(format!(
                    "The feed's query {what}: it holds `after`, with the number of a line, and `card`, with a card's id, each at most once, and nothing else."
                ))
            ),
            "{query}"
        );
        assert_eq!(
            answer["fix"],
            "Ask for the first page with no query; for the next, with `?after=<seq>`, the `after` of the last page's end; and for one card's lines, with `card=<id>`, the card's id and not its key.",
            "{query}"
        );
    }
}
