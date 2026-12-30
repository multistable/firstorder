// SPDX-License-Identifier: Apache-2.0
//! The page that a list is answered in: its bound, what it says where it was cut or lists nothing, and its published schema.

use firstorder_wire::Page;
use serde_json::{Value, json};

use crate::contracts::{PERMISSION_LIST, admits, definition, schema};

/// Returns the page of the numbers from 1 to `last`, `limit` of them at the most, as it is written, whose sentence says the total that it was given.
fn page(last: u32, limit: usize) -> Value {
    let page = Page::of((1..=last).collect(), limit, |total| format!("Of {total}."));
    serde_json::to_value(page).unwrap()
}

/// A page lists as many as its caller names, never more than a hundred, and says whether that left any out.
///
/// Scenario: a page of 2 at the most is made of two numbers and of three; and one of 100 at the most and one of 101 at the most are each made of 100 numbers and of 101.
///
/// Expected behavior:
/// - two of two is whole, and is written with no sentence;
/// - two of three lists the first two in their order, says that it lists 2 of 3 and that it was cut, and holds the sentence made of the 3;
/// - of 100 numbers each lists all, and is whole; of 101 each lists the first 100, and is cut, whichever of the two numbers its caller named.
#[test]
fn a_page_lists_as_many_as_it_is_asked_for_and_a_hundred_at_the_most() {
    assert_eq!(
        page(2, 2),
        json!({"items": [1, 2], "count": 2, "total": 2, "truncated": false})
    );
    assert_eq!(
        page(3, 2),
        json!({"items": [1, 2], "count": 2, "total": 3, "truncated": true, "guidance": "Of 3."})
    );
    let hundred: Vec<u32> = (1..=100).collect();
    for limit in [100, 101] {
        assert_eq!(
            page(100, limit),
            json!({"items": hundred, "count": 100, "total": 100, "truncated": false}),
            "{limit}"
        );
        assert_eq!(
            page(101, limit),
            json!({"items": hundred, "count": 100, "total": 101, "truncated": true, "guidance": "Of 101."}),
            "{limit}"
        );
    }
}

/// Returns the page of `all` that begins at the thing numbered `start` and holds `limit` of them and `bytes` bytes at the most, as it is written, whose `after` is the first character of the last that it lists, and whose sentence says the total and the last that it was given.
fn within(all: &[String], start: usize, limit: usize, bytes: u64) -> Value {
    let next = |last: &String| last.chars().take(1).collect();
    let page = Page::within(all.to_vec(), start, limit, bytes, next, |total, last| {
        format!("Of {total}, after {last:?}.")
    });
    serde_json::to_value(page).unwrap()
}

/// A page that begins past the first says how many there are in all, not how many are left, and that it was cut, and where the next begins, where any follows it.
///
/// Scenario: of the five texts `a` to `e`, a page of 2 at the most is made from the third on, one from the fourth on, and one from past the last.
///
/// Expected behavior:
/// - the first lists `c` and `d`, 2 of 5, was cut, says that the next begins after `d`, and holds the sentence made of the 5 and of `d`, the last that it lists;
/// - the second lists `d` and `e`, 2 of 5, and was not cut, and has no `after` and no sentence;
/// - the third lists none of 5, was not cut, has no `after`, and holds the sentence made of the 5 and of no last.
#[test]
fn a_page_that_begins_later_counts_the_whole_list() {
    let all = ["a", "b", "c", "d", "e"].map(str::to_owned);
    let page = |start| within(&all, start, 2, u64::MAX);

    assert_eq!(
        page(2),
        json!({"items": ["c", "d"], "count": 2, "total": 5, "truncated": true, "after": "d", "guidance": "Of 5, after Some(\"d\")."})
    );
    assert_eq!(
        page(3),
        json!({"items": ["d", "e"], "count": 2, "total": 5, "truncated": false})
    );
    assert_eq!(
        page(5),
        json!({"items": [], "count": 0, "total": 5, "truncated": false, "guidance": "Of 5, after None."})
    );
}

/// A page of a list that its store cut says the total that it is given, not how many things its store read, and reads back as it was written.
///
/// Scenario: of a list of 240 texts, the store read `c`, `d` and `e`, one more than the 2 that the page holds. The page is made of them, and one of nothing; each is written and read again.
///
/// Expected behavior:
/// - the first lists `c` and `d`, 2 of 240, was cut, and says that the next begins after `d`;
/// - the second lists none of 240, was not cut, and has no `after`;
/// - each reads back as the page that was written.
#[test]
fn a_page_of_a_list_that_its_store_cut_says_the_total_that_it_is_given() {
    let made = ["c", "d", "e"].map(str::to_owned).to_vec();
    let pages = [made, Vec::new()].map(|following| {
        Page::following(following, 240, 2, u64::MAX, String::clone, |total, last| {
            format!("Of {total}, after {last:?}.")
        })
    });

    let written = pages
        .each_ref()
        .map(|page| serde_json::to_value(page).unwrap());
    assert_eq!(
        written,
        [
            json!({"items": ["c", "d"], "count": 2, "total": 240, "truncated": true, "after": "d", "guidance": "Of 240, after Some(\"d\")."}),
            json!({"items": [], "count": 0, "total": 240, "truncated": false, "guidance": "Of 240, after None."}),
        ]
    );
    assert_eq!(pages.each_ref().map(Page::after), [Some("d"), None]);
    let read = written.map(|page| serde_json::from_value::<Page<String>>(page).unwrap());
    assert_eq!(read, pages);
}

/// A page lists as many things as fit in the bytes that its caller names, and ends before what it holds passes them, but lists one at the least, so that a reader who goes on from its last reaches the end of the list.
///
/// Scenario: of twenty texts, the eighth of 20000 characters and each other of 1000, the pages of 10000 bytes at the most, and of a hundred at the most, are made one after another, each from the one after the last before it, until one was not cut. JSON writes a text of 1000 in 1002 bytes, its two quotes counted, and a comma after it, so 1003. A page keeps 4096 bytes for the answer about its things, so five fill it to 9111, and a sixth would to 10114.
///
/// Expected behavior:
/// - the pages list 5, then the 2 before the longest, then the longest alone, and then 5, 5 and 2 of the twelve after it;
/// - they hold every text once, in the list's order;
/// - each is of 10000 bytes at the most as it is written, but the one that lists the longest, which lists nothing else;
/// - each but the last says that it was cut.
#[test]
fn a_page_ends_before_its_bytes_pass_the_most_and_lists_one_at_the_least() {
    let mut all = vec!["t".repeat(1000); 20];
    all[7] = "t".repeat(20_000);

    let mut pages: Vec<Value> = Vec::new();
    let mut read = Vec::new();
    while read.len() < all.len() && pages.len() < all.len() {
        let page = within(&all, read.len(), 100, 10_000);
        let items = page["items"].as_array().unwrap();
        read.extend(items.iter().map(|text| text.as_str().unwrap().to_owned()));
        pages.push(page);
    }

    let counts: Vec<&Value> = pages.iter().map(|page| &page["count"]).collect();
    assert_eq!(counts, [5, 2, 1, 5, 5, 2]);
    assert_eq!(read, all);
    for page in &pages {
        let longest = page["items"][0].as_str().unwrap().len() > 1000;
        if longest {
            assert_eq!(page["count"], 1);
        } else {
            assert!(page.to_string().len() <= 10_000, "{}", page["count"]);
        }
    }
    let cut: Vec<bool> = pages
        .iter()
        .map(|page| page["truncated"].as_bool().unwrap())
        .collect();
    let (last, before) = cut.split_last().unwrap();
    assert!(!last && before.iter().all(|cut| *cut), "{cut:?}");
}

/// A page of an empty list is whole, and holds its sentence, so that a reader learns what was read.
///
/// Scenario: a page is made of no number.
///
/// Expected behavior:
/// - it lists none of none, was not cut, and holds the sentence made of the 0.
#[test]
fn an_empty_page_says_its_sentence() {
    assert_eq!(
        page(0, 100),
        json!({"items": [], "count": 0, "total": 0, "truncated": false, "guidance": "Of 0."})
    );
}

/// The published schema of a page asks for each of its fields but its sentence and where the next begins, and says the most that a page lists.
///
/// Scenario: the definition `Page` of the committed contract of `permission list` is held to a page of one permission, whole and cut; then to the cut one with each field in turn left out, and with its sentence and its `after` each null; and its description is read.
///
/// Expected behavior:
/// - it admits the whole page, which has no sentence and no `after`, and the cut one;
/// - it refuses the page that leaves out its items, its count, its total or whether it was cut, admits the one that leaves out its sentence and the one that leaves out its `after`, and refuses each null;
/// - the description says that a page holds 100 things at the most.
#[test]
fn the_schema_of_a_page_asks_for_all_but_its_sentence() {
    let root = schema(PERMISSION_LIST);
    let published = definition(&root, "Page");
    let item = json!({"permission": "card.read", "personal": false, "configuration": false, "by_relation": true});
    let whole = json!({"items": [item], "count": 1, "total": 1, "truncated": false});
    let cut = json!({"items": [item], "count": 1, "total": 2, "truncated": true, "after": "card.read", "guidance": "One more stands after it."});

    assert!(admits(&published, &whole));
    assert!(admits(&published, &cut));
    for (field, needed) in [
        ("items", true),
        ("count", true),
        ("total", true),
        ("truncated", true),
        ("after", false),
        ("guidance", false),
    ] {
        let mut without = cut.clone();
        without.as_object_mut().unwrap().remove(field).unwrap();
        assert_eq!(admits(&published, &without), !needed, "{field}");
    }
    for field in ["after", "guidance"] {
        let mut null = cut.clone();
        null[field] = Value::Null;
        assert!(!admits(&published, &null), "{field}");
    }
    let said = root["$defs"]["Page"]["description"].as_str().unwrap();
    assert!(said.contains("100 of its things at the most"), "{said}");
}
