// SPDX-License-Identifier: Apache-2.0
//! The query of a read of the feed, as the transport writes it. Held here since a test of this row opens no socket, so no caller can show the path that a call is made to.

use wire::board::{CardId, Seq};

use super::asked;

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
        asked(after, Some(card)),
        asked(after, None),
        asked(None, Some(card)),
        asked(None, None),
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
