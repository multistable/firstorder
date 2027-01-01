// SPDX-License-Identifier: Apache-2.0
//! The query of a read of the feed, of one of the list of asks, of one of a list of objects and of one of the list of cards, as the transport writes each. Held here since a test of this row opens no socket, so no caller can show the path that a call is made to.

use wire::board::{ActorId, CardFilter, CardId, Holder, Role, Seq};
use wire::object::Id;

use super::{asked, narrowed, paged};

/// A read of the feed asks for where its page begins and for its card under the names that the endpoint reads, and for neither where neither is given.
///
/// Scenario: the query is written for a read after the line 120 of the card numbered 1, for one with the line alone, for one with the card alone and for one with neither.
///
/// Expected behavior:
/// - the first holds `after` and then `card`, the second and the third the one that they were given, each after one `?`;
/// - the last is no query at all.
#[test]
fn a_read_of_the_feed_asks_for_its_line_and_its_card() {
    let (after, card) = (Seq::new(120), CardId::numbered(1));

    let written = [
        asked(after, Some(card), None),
        asked(after, None, None),
        asked(None, Some(card), None),
        asked(None, None, None),
    ];

    assert_eq!(
        written,
        [
            format!("?after=120&card={card}"),
            "?after=120".to_owned(),
            format!("?card={card}"),
            String::new(),
        ]
    );
}

/// A read of the list of asks asks for the card whose asks it holds, for where its page begins and for how many it holds, under the names that the endpoint reads, and for nothing that is not given.
///
/// Scenario: the query is written for a page of 20 of the asks of the card numbered 1, after the line 120; and for one of 100 of those that wait for the caller, from the first.
///
/// Expected behavior:
/// - the first holds each name once, with its value, after one `?`;
/// - the second holds `limit` alone.
#[test]
fn a_read_of_the_list_of_asks_asks_for_its_card_and_its_page() {
    let card = CardId::numbered(1);

    let written = [
        asked(Seq::new(120), Some(card), Some(20)),
        asked(None, None, Some(100)),
    ];

    assert_eq!(
        written,
        [
            format!("?after=120&card={card}&limit=20"),
            "?limit=100".to_owned(),
        ]
    );
}

/// A read of a list of objects asks for where its page begins, by the id of an object, and for how many it holds, under the names that the endpoint reads.
///
/// Scenario: the query is written for a page of 20 after the object `core`, and for one of 100 from the first.
///
/// Expected behavior:
/// - the first holds each name once, with its value, after one `?`;
/// - the second holds `limit` alone.
#[test]
fn a_read_of_a_list_of_objects_asks_for_its_page() {
    let core: Id = "core".parse().unwrap();

    assert_eq!(paged(Some(&core), 20), "?after=core&limit=20");
    assert_eq!(paged(None::<&Id>, 100), "?limit=100");
}

/// A read of the list of cards asks for each of what narrows it, under the name that the endpoint reads, and for nothing that is not given; and a value holds no character that a query sets apart.
///
/// Scenario: the query is written for a page of 20 after the line 120 of a list narrowed in every way, by the board `a&b`, whose name a query would end at its `&`; for one of a list that nothing narrows, from the newest; and for one of each of the types `bug fix`, `bug+fix`, `bug%2Bfix` and `défaut`.
///
/// Expected behavior:
/// - the first holds each name once, with its value, the holder as the endpoint reads one, and then the page's `after` and `limit`;
/// - the second holds `limit` alone;
/// - each type's value is written in letters, digits, `-`, `.`, `_` and `~`, and any other byte as `%` and its two hex digits: a space as `%20`, a plus as `%2B`, and a percent sign as `%25`.
#[test]
fn a_read_of_the_list_asks_for_what_narrows_it_in_what_a_query_may_hold() {
    let actor = ActorId::numbered(5);
    let whole = CardFilter {
        board: Some("a&b".parse().unwrap()),
        role: Some(Role::NeedsPerson),
        owner: Some(actor),
        holder: Some(Holder::NoOne),
        tag: Some("needs-word".parse().unwrap()),
        r#type: Some("bug".parse().unwrap()),
    };
    let of_type = |named: &str| CardFilter {
        r#type: Some(named.parse().unwrap()),
        ..CardFilter::default()
    };

    assert_eq!(
        narrowed(&whole, Seq::new(120), 20),
        format!(
            "?board=a%26b&role=needs_person&owner={actor}&holder=no_one&tag=needs-word&type=bug&after=120&limit=20"
        )
    );
    assert_eq!(narrowed(&CardFilter::default(), None, 100), "?limit=100");
    assert_eq!(
        ["bug fix", "bug+fix", "bug%2Bfix", "d\u{e9}faut"].map(|named| narrowed(
            &of_type(named),
            None,
            1
        )),
        [
            "?type=bug%20fix&limit=1",
            "?type=bug%2Bfix&limit=1",
            "?type=bug%252Bfix&limit=1",
            "?type=d%C3%A9faut&limit=1",
        ]
    );
}
