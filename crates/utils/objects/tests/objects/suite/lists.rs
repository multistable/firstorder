// SPDX-License-Identifier: Apache-2.0
//! The clauses of a listing: the order of the keys, and a prefix of text.

use firstorder_objects::{Key, Mode, Objects, Put};

use super::given::key;

/// Writes an object under each of `keys`, in their order.
async fn written<O: Objects>(objects: &O, keys: &[&str]) {
    for text in keys {
        let put = objects
            .put(&key(text), b"x".to_vec(), Mode::Create)
            .await
            .unwrap();
        assert_eq!(put, Put::Written, "{text}");
    }
}

/// Returns the text of each key.
fn texts(keys: &[Key]) -> Vec<&str> {
    keys.iter().map(Key::as_str).collect()
}

/// A listing answers in the order of the keys' bytes, whatever the order in which they were written.
///
/// Scenario: an empty store is written `log/2`, `log/10`, `log/1/a`, `log/1-a`, `log/0`, `log/a` and `log/_`, in that order, then lists `log/`.
///
/// Expected behavior:
/// - the listing is `log/0`, `log/1-a`, `log/1/a`, `log/10`, `log/2`, `log/_`, `log/a`: by bytes, and not by segments, so that `-` sorts before `/`, `/` before digits, digits before `_`, and `_` before letters.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_listing_is_in_the_order_of_the_keys_whatever_the_order_of_their_writes<
    O: Objects,
>(
    objects: &O,
) {
    written(
        objects,
        &[
            "log/2", "log/10", "log/1/a", "log/1-a", "log/0", "log/a", "log/_",
        ],
    )
    .await;

    let listed = objects.list("log/").await.unwrap();

    assert_eq!(
        texts(&listed),
        [
            "log/0", "log/1-a", "log/1/a", "log/10", "log/2", "log/_", "log/a"
        ]
    );
}

/// A listing's prefix is text: it may end inside a segment, and it finds only the keys whose text begins with all of it.
///
/// Scenario: an empty store is written `turns/a-1/record.json`, `turns/a-2/segments/0.jsonl`, `turns/ab/record.json`, `turns/b-1/record.json` and `turnsx`, then lists six prefixes.
///
/// Expected behavior:
/// - `turns/a-` finds the two keys under `turns/a-1` and `turns/a-2`;
/// - `turns/a` finds those and `turns/ab/record.json`;
/// - `turns` finds all five, `turnsx` among them, since its text begins with the prefix;
/// - `turns/` finds the four under `turns`;
/// - the empty prefix finds all five;
/// - `turns/c` finds none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub(crate) async fn a_listing_takes_a_prefix_of_text_that_may_end_inside_a_segment<O: Objects>(
    objects: &O,
) {
    let keys = [
        "turns/a-1/record.json",
        "turns/a-2/segments/0.jsonl",
        "turns/ab/record.json",
        "turns/b-1/record.json",
        "turnsx",
    ];
    written(objects, &keys).await;
    let [a1, a2, ab, b1, x] = keys;

    let cases: [(&str, &[&str]); 6] = [
        ("turns/a-", &[a1, a2]),
        ("turns/a", &[a1, a2, ab]),
        ("turns", &[a1, a2, ab, b1, x]),
        ("turns/", &[a1, a2, ab, b1]),
        ("", &[a1, a2, ab, b1, x]),
        ("turns/c", &[]),
    ];
    for (prefix, expected) in cases {
        let listed = objects.list(prefix).await.unwrap();
        assert_eq!(texts(&listed), expected, "the prefix `{prefix}`");
    }
}
