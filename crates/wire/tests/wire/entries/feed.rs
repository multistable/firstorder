// SPDX-License-Identifier: Apache-2.0
//! The feed's lines against `contracts/feed.json`: an item whole, without its words and of a newer kind, and a page's end; and a page as one object against `contracts/feed-page.json`.

use std::collections::BTreeSet;

use firstorder_wire::Sample;
use firstorder_wire::board::{ActorId, Addressee, CardId, NamedActor, Seq};
use firstorder_wire::log::{Entry, FeedEnd, FeedItem, FeedLine, FeedPage, FeedWhy};
use serde_json::{Value, json};

use crate::contracts::{FEED, FEED_PAGE, admits, definition, schema};

/// Returns the sample entry of the kind `kind`.
fn entry(kind: &str) -> Entry {
    Entry::samples()
        .into_iter()
        .find(|entry| entry.event.kind() == kind)
        .unwrap()
}

/// Returns the line of the feed that holds `item`, as it is written.
fn written(item: FeedItem) -> Value {
    serde_json::to_value(FeedLine::Item(Box::new(item))).unwrap()
}

/// An item whole is written as its entry is, so that a reader of entries reads the feed's too.
///
/// Scenario: each sample entry, one or more of each kind, is written alone and as an item whole.
///
/// Expected behavior:
/// - each line is one field, `item`, which holds what the entry alone is written as.
#[test]
fn an_item_whole_is_written_as_its_entry_is() {
    for entry in Entry::samples() {
        let alone = serde_json::to_value(&entry).unwrap();
        assert_eq!(written(FeedItem::whole(&entry)), json!({"item": alone}));
    }
}

/// An item without its words says who wrote them, when and for whom, and one that a newer program wrote says its number, its card and its kind alone.
///
/// Scenario: the sample comment is written as an item without its words, for the engineer and for an addressee that is not known; then a line of the kind `card.painted` is written on a card and on none.
///
/// Expected behavior:
/// - the first holds each field of the entry but `payload`, and `to`; the second holds neither;
/// - the newer line holds `seq`, `card` and `kind`, and the one on no card `seq` and `kind` alone.
#[test]
fn an_item_without_its_words_or_of_a_newer_kind_says_no_more_than_it_may() {
    let comment = entry("comment.added");
    let mut alone = serde_json::to_value(&comment).unwrap();
    alone.as_object_mut().unwrap().remove("payload");
    let mut told = alone.clone();
    told["to"] = json!("engineer");
    let (seq, card) = (Seq::new(9).unwrap(), CardId::numbered(1));
    let newer = |card| FeedItem::newer(seq, card, "card.painted".to_owned());

    assert_eq!(
        written(FeedItem::withheld(
            &comment,
            Some(Addressee::Engineer.into())
        )),
        json!({"item": told})
    );
    assert_eq!(
        written(FeedItem::withheld(&comment, None)),
        json!({"item": alone})
    );
    assert_eq!(
        written(newer(Some(card))),
        json!({"item": {"seq": 9, "card": card, "kind": "card.painted"}})
    );
    assert_eq!(
        written(newer(None)),
        json!({"item": {"seq": 9, "kind": "card.painted"}})
    );
}

/// A line of the feed is published open: one field named for its case, whose name may be one that no program writes yet.
///
/// Scenario: every sample line is given to the published definition of a line; then a line of a case that this program does not know, one that holds two cases, one that holds none, and an item with no number; and the end of a page is written for each reason, the first after the line 5 and naming one who acted, and the second of a log that holds none.
///
/// Expected behavior:
/// - each sample line is admitted, and so is the line of a newer case;
/// - the line of two cases, the empty one and the item with no number are refused;
/// - the ends are `{"end":{"why":"limit","after":5,"people":[…]}}`, whose one is an `actor` and a `name`, and `{"end":{"why":"closed"}}`;
/// - the fields that the definition of an item requires are `seq` and `kind`.
#[test]
fn a_line_of_the_feed_is_published_open() {
    let root = schema(FEED);
    let line = definition(&root, "FeedLine");
    let actor = ActorId::numbered(3);
    let grace = NamedActor {
        actor,
        name: "Grace".to_owned(),
    };
    let ends = [
        (FeedWhy::Limit, Seq::new(5), vec![grace]),
        (FeedWhy::Closed, None, Vec::new()),
    ]
    .map(|(why, after, people)| {
        let why = why.into();
        serde_json::to_value(FeedLine::End(FeedEnd { why, after, people })).unwrap()
    });
    let required: BTreeSet<&str> = root["$defs"]["FeedItem"]["required"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();

    for sample in FeedLine::samples() {
        let sample = serde_json::to_value(sample).unwrap();
        assert!(admits(&line, &sample), "{sample}");
    }
    assert!(admits(&line, &json!({"heartbeat": {}})));
    for malformed in [
        json!({"item": {"seq": 1, "kind": "card.moved"}, "end": {"why": "limit"}}),
        json!({}),
        json!({"item": {"kind": "card.moved"}}),
    ] {
        assert!(!admits(&line, &malformed), "{malformed}");
    }
    assert_eq!(
        ends,
        [
            json!({"end": {"why": "limit", "after": 5, "people": [{"actor": actor, "name": "Grace"}]}}),
            json!({"end": {"why": "closed"}})
        ]
    );
    assert_eq!(required, BTreeSet::from(["seq", "kind"]));
}

/// A page as one object is its items and its end alone, each as the feed's own contract states it, and its contract copies neither.
///
/// Scenario: each sample page is written and given to the published definition of a page; then the same with an item that has no number, with an end that says no reason, and with no end; and the contract's definitions are read.
///
/// Expected behavior:
/// - each sample is admitted, and holds `items` and `end` and no other field;
/// - each malformed one is refused, by what the feed's contract says of an item and of an end;
/// - the definitions of an item and of an end are each a reference to the feed's contract, and none of what those hold, as a line's number or why a page ended, is defined again.
#[test]
fn a_page_as_one_object_refers_to_the_feed_for_its_items_and_its_end() {
    let root = schema(FEED_PAGE);
    let page = definition(&root, "FeedPage");
    let whole = serde_json::to_value(&FeedPage::samples()[0]).unwrap();
    let mut unnumbered = whole.clone();
    unnumbered["items"][0]
        .as_object_mut()
        .unwrap()
        .remove("seq");
    let mut unsaid = whole.clone();
    unsaid["end"].as_object_mut().unwrap().remove("why");
    let mut endless = whole;
    endless.as_object_mut().unwrap().remove("end");
    let defined = &root["$defs"];

    for sample in FeedPage::samples() {
        let sample = serde_json::to_value(sample).unwrap();
        let fields: Vec<&String> = sample.as_object().unwrap().keys().collect();
        assert!(admits(&page, &sample), "{sample}");
        assert_eq!(fields, ["items", "end"]);
    }
    for malformed in [unnumbered, unsaid, endless] {
        assert!(!admits(&page, &malformed), "{malformed}");
    }
    for name in ["FeedItem", "FeedEnd"] {
        let referred = json!({"$ref": format!("feed.json#/$defs/{name}")});
        assert_eq!(defined[name], referred, "{name}");
    }
    for name in ["Seq", "FeedWhy", "CardId", "Via"] {
        assert!(defined.get(name).is_none(), "{name}");
    }
}
