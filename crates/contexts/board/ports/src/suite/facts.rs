// SPDX-License-Identifier: Apache-2.0
//! The clauses of the given facts: a capped tag's count for the day, the reporter of the card that a new card grows out of, and the line that wrote the cited words.

use std::collections::BTreeMap;
use std::str::FromStr;

use wire::board::{ActorId, BoardId, CardId, Seq};
use wire::log::Event;

use crate::suite::Stores;
use crate::suite::given::{
    board, card, comment, commented, created, edited, grown, instant, kept_policy, policy, split,
    sure, tag, tagged, untagged, written,
};
use crate::{Facts, Line, Store, Wanted};

/// The first second of 1 January 2000, UTC, in seconds since the Unix epoch: the day that the clause counts. It is long past, so that a count of the day that the server's clock reads, and not of the unit's time, fails the clause on every run.
const DAY: i64 = 946_684_800;

/// A capped tag's count is the cards that a create brought on the board on the UTC day of the unit's time with the tag among the tags that it gave: a tag removed since still counts, and neither a tag added since nor a split's pieces do.
///
/// Scenario: the boards `main` and `other`. Each unit writes at a fixed time, on the day or by it:
/// - in the last microsecond before the day, the card 1 is created with the tag `ops`, and the card 5 with `ops`;
/// - at its first microsecond, the card 2, with `ops`;
/// - at noon, the card 3 with `docs`, the card 4 with none, and the card 10, grown out of the card 1, with `ops`; then the card 5 is split into the pieces 6 and 7, each with `ops` as the split gives it; and the card 8 is created on `other` with `ops`;
/// - a second after noon, `docs` is removed from the card 3, and `plan` added to the card 4;
/// - at the first microsecond of the next day, the card 9 is created with `ops`.
///
/// A unit a second after noon locks `main` and asks the counts of `ops`, `docs` and `plan`.
///
/// Expected behavior:
/// - `ops` has brought 2 cards, the cards 2 and 10;
/// - `docs` has brought 1, the card 3, though it was removed since;
/// - `plan`, which no create gave, has brought 0;
/// - no reporter and no cause are given, since none was wanted.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_capped_tags_count_is_the_cards_that_a_create_brought_that_day_with_it<S: Stores>(
    stores: &S,
) {
    let (main, other) = (board("main"), board("other"));
    let at = |seconds: i64, micros: i32| stores.fixed(instant(DAY + seconds, micros));
    let (before, first, noon, later, next) = (
        at(-1, 999_999),
        at(0, 0),
        at(43_200, 0),
        at(43_201, 0),
        at(86_400, 0),
    );
    kept_policy(&first, &policy(&["main", "other"])).await;
    let tags = |card: CardId, names: &[&str]| -> Vec<Line> {
        names.iter().map(|name| tagged(card, name)).collect()
    };
    let make = |card: CardId, board: &BoardId, number: u32, names: &[&str]| -> Vec<Line> {
        let mut lines = vec![created(card, board, number)];
        lines.extend(tags(card, names));
        lines
    };

    let both = [
        make(card(1), &main, 1, &["ops"]),
        make(card(5), &main, 2, &["ops"]),
    ]
    .concat();
    written(&before, Some(&main), &[card(1), card(5)], &both).await;
    let ops = make(card(2), &main, 3, &["ops"]);
    written(&first, Some(&main), &[card(2)], &ops).await;
    let mut three = make(card(3), &main, 4, &["docs"]);
    three.extend(make(card(4), &main, 5, &[]));
    three.push(grown(card(10), &main, 6, Some(card(1))));
    three.extend(tags(card(10), &["ops"]));
    written(&noon, Some(&main), &[card(3), card(4), card(10)], &three).await;
    let mut pieces = vec![split(card(5), &[card(6), card(7)])];
    pieces.push(grown(card(6), &main, 7, Some(card(5))));
    pieces.extend(tags(card(6), &["ops"]));
    pieces.push(grown(card(7), &main, 8, Some(card(5))));
    pieces.extend(tags(card(7), &["ops"]));
    written(&noon, Some(&main), &[card(5), card(6), card(7)], &pieces).await;
    written(
        &noon,
        Some(&other),
        &[card(8)],
        &make(card(8), &other, 1, &["ops"]),
    )
    .await;
    let since = [untagged(card(3), "docs"), tagged(card(4), "plan")];
    written(&later, None, &[card(3), card(4)], &since).await;
    written(
        &next,
        Some(&main),
        &[card(9)],
        &make(card(9), &main, 9, &["ops"]),
    )
    .await;

    let unit = sure(later.begin().await, "begin");
    let (unit, _) = sure(later.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(later.now(unit).await, "now");
    let wanted = Wanted {
        capped: Some((main, vec![tag("ops"), tag("docs"), tag("plan")])),
        from: None,
        cites: None,
    };
    let (_, facts) = sure(later.facts(unit, &wanted).await, "facts");

    assert_eq!(
        facts,
        Facts {
            today: BTreeMap::from([(tag("ops"), 2), (tag("docs"), 1), (tag("plan"), 0)]),
            from_reporter: None,
            cause: None,
        }
    );
}

/// The facts give the reporter of the card that a new card grows out of, and the `seq` of the line that last wrote the cited words, on the card that the command acts on.
///
/// Scenario: the card 1 is created, its reporter an actor of its own; its comment 1 is written and then edited. The card 2 is created, with its comment 2. A unit locks the card 1 and reads its time, then asks three times: for the reporter of the card 1 and the comment 1; for the reporter of the card 3, which is not there, and the comment 2 on the card 1; for the comment 3 on the card 1, which no line writes; and once for nothing.
///
/// Expected behavior:
/// - the first answer is the card 1's reporter, and the `seq` 3 of the edit;
/// - the second gives no reporter and no cause, since the card 3 is not there and the comment 2 is on another card;
/// - the third and the fourth give no cause and no reporter, and no count.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_facts_give_the_reporter_grown_out_of_and_the_line_of_the_cited_words<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    let reporter = sure(
        ActorId::from_str("00000000-0000-0000-0000-00000000e001"),
        "an actor's id",
    );
    kept_policy(&store, &policy(&["main"])).await;
    let mut made = created(card(1), &main, 1);
    if let Event::CardCreated(creation) = &mut made.event {
        creation.reporter = reporter;
    }
    let first = [
        made,
        commented(card(1), comment(1)),
        edited(card(1), comment(1)),
    ];
    written(&store, Some(&main), &[card(1)], &first).await;
    let second = [created(card(2), &main, 2), commented(card(2), comment(2))];
    written(&store, Some(&main), &[card(2)], &second).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (mut unit, _) = sure(store.now(unit).await, "now");
    let mut answers = Vec::new();
    for (from, cited) in [
        (Some(card(1)), Some(comment(1))),
        (Some(card(3)), Some(comment(2))),
        (None, Some(comment(3))),
        (None, None),
    ] {
        let wanted = Wanted {
            capped: None,
            from,
            cites: cited.map(|cited| (card(1), cited)),
        };
        let (kept, facts) = sure(store.facts(unit, &wanted).await, "facts");
        answers.push((facts.from_reporter, facts.cause, facts.today.len()));
        unit = kept;
    }

    assert_eq!(
        answers,
        [
            (Some(reporter), Seq::new(3), 0),
            (None, None, 0),
            (None, None, 0),
            (None, None, 0),
        ]
    );
}
