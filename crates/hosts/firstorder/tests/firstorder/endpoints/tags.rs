// SPDX-License-Identifier: Apache-2.0
//! The reads of an organisation's tags, as `serve` answers them: a page of them and one, to their own organisation's caller alone; and a query that the list does not read.

use serde_json::{Value, json};

use super::runners::defined;
use crate::calls::{beta, by, http, pairs, served, tags_of};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// The definitions of what the reads of the tags answer, as the repository holds them.
const TAGS: &str = include_str!("../../../../../../contracts/tags.json");

/// Returns the ids of the tags that `answer`, a page of them, lists.
fn ids(answer: &Value) -> Vec<&str> {
    let items = answer["result"]["items"].as_array().unwrap();
    items
        .iter()
        .map(|tag| tag["id"].as_str().unwrap())
        .collect()
}

/// Whoever holds `admin` at an organisation lists its tags by a laptop's live token of it, a page at a time, by the address that each page gives of the next, and reads one as the list gives it; and reads no other organisation's.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy that declares three tags; the organisation `beta` is made there with a live token of its own; `local`'s token lists the tags with no query, and then one at a time, by the address that the page's guidance gives, as it stands; it reads `paused`, and `missing`, which no tag is; and `beta`'s token lists the tags of `local`.
///
/// Expected behavior:
/// - the whole list is 200, and holds `channel-night`, `paused` and `quarantined`, and has neither guidance nor `after`;
/// - the first page of one holds the first, whose id is its `after`, and its guidance is what this test writes out; the address in it, asked as it stands, answers a page that holds the second;
/// - `paused` is 200, and is the object that the list gives; `missing` is 404 `no_object`, with its fix; `beta`'s is 404 `no_organisation`;
/// - each answer is one that the contract defines for it.
#[tokio::test]
async fn an_organisations_tags_are_listed_and_read_by_its_own_token_alone() {
    let test = fresh().await;
    let policy = folder("tags read", "OPS", "grace@example.com");
    let server = served(&test, &policy, "tags", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    let theirs = beta(&test, &policy).await;

    let ours = |rest| tags_of(LOCAL, listen, &token, rest);
    let (whole, first) = (ours(""), ours("?limit=1"));
    let next = first.1["result"]["guidance"]
        .as_str()
        .and_then(|said| said.split('`').find_map(|part| part.strip_prefix("GET ")))
        .unwrap()
        .to_owned();
    let second = http(listen, "GET", &next, &pairs(&by(&token, None)), "");
    let (paused, missing) = (ours("/paused"), ours("/missing"));
    let others = tags_of(LOCAL, listen, &theirs, "");
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), expected, definition) in [
        (&whole, 200, "ListAnswered"),
        (&first, 200, "ListAnswered"),
        (&second, 200, "ListAnswered"),
        (&paused, 200, "ReadAnswered"),
        (&missing, 404, "Refused"),
        (&others, 404, "Refused"),
    ] {
        assert_eq!(*status, expected, "{answer}");
        assert!(defined(TAGS, definition, answer), "{answer}");
    }
    assert_eq!(ids(&whole.1), ["channel-night", "paused", "quarantined"]);
    assert_eq!(whole.1["result"].get("guidance"), None);
    assert_eq!(whole.1["result"].get("after"), None);
    assert_eq!(ids(&first.1), ["channel-night"]);
    assert_eq!(first.1["result"]["after"], "channel-night");
    assert_eq!(
        first.1["result"]["guidance"],
        "More of the 3 stand after `channel-night`: ask `GET /v1/orgs/local/tags?after=channel-night&limit=1` for the next page."
    );
    assert_eq!(ids(&second.1), ["paused"]);
    assert_eq!(paused.1["result"], whole.1["result"]["items"][1]);
    assert_eq!(
        (&missing.1["error"]["code"], &missing.1["fix"]),
        (
            &json!("no_object"),
            &json!("Name an object that the list of its collection holds, by its id.")
        )
    );
    assert_eq!(others.1["error"]["code"], "no_organisation");
}

/// A query that the list does not read is refused with what it holds, and never passed over, so that no caller takes a page for the one that they asked for.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; its tags are listed with a `limit` of 0, of 101 and of no number, `after` a text that is no id, with a name that the list does not read, and with `after` twice, as two ids and as one and then a text that is no id.
///
/// Expected behavior:
/// - each is 422 `bad_request`, which says what is wrong with it, and that the list's query holds `after` and `limit` and nothing else;
/// - the fix of each is what this test writes out.
#[tokio::test]
async fn a_query_that_the_list_does_not_read_is_refused() {
    let test = fresh().await;
    let policy = folder("tags query", "OPS", "grace@example.com");
    let server = served(&test, &policy, "tags query", &[]);
    let asked = [
        (
            "?limit=0",
            "gives `limit` a value that is no number of objects that a page holds",
        ),
        (
            "?limit=101",
            "gives `limit` a value that is no number of objects that a page holds",
        ),
        (
            "?limit=ten",
            "gives `limit` a value that is no number of objects that a page holds",
        ),
        (
            "?after=No-Id",
            "gives `after` a value that is no object's id",
        ),
        ("?page=2", "holds a name that the endpoint does not read"),
        ("?after=a&after=b", "gives `after` more than once"),
        ("?after=a&after=No-Id", "gives `after` more than once"),
    ];

    let answers = asked.map(|(query, _)| tags_of(LOCAL, server.listen, &server.token, query));
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), (query, wrong)) in answers.iter().zip(asked) {
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (422, &json!("bad_request")),
            "{query}"
        );
        assert_eq!(
            answer["error"]["message"],
            format!(
                "The list's query {wrong}: it holds `after`, with an object's id, and `limit`, with a whole number from 1 to 100, each at most once, and nothing else."
            )
        );
        assert_eq!(
            answer["fix"],
            "Ask for the first page with no query; for the next, with `?after=<id>`, the `after` of the last; and for a page of fewer than 100, with `limit=<number>`."
        );
    }
}
