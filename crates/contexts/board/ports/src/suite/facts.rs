// SPDX-License-Identifier: Apache-2.0
//! The clauses of the given facts: a capped tag's count for the day, and the reporter of the card that a new card grows out of.

use std::collections::BTreeMap;

use wire::board::{ActorId, BoardId, CardId};

use crate::suite::given::{
    board, card, created, grown, instant, kept_policy, policy, reported, split, sure, tag, tagged,
    untagged, written,
};
use crate::suite::{ByHand, Stores};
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
    let tags = |card: CardId, ids: &[&str]| -> Vec<Line> {
        ids.iter().map(|id| tagged(card, id)).collect()
    };
    let make = |card: CardId, board: &BoardId, number: u32, ids: &[&str]| -> Vec<Line> {
        let mut lines = vec![created(card, board, number)];
        lines.extend(tags(card, ids));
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
    };
    let (_, facts) = sure(later.facts(unit, &wanted).await, "facts");

    assert_eq!(
        facts,
        Facts {
            today: BTreeMap::from([(tag("ops"), 2), (tag("docs"), 1), (tag("plan"), 0)]),
            from_reporter: None,
        }
    );
}

/// A capped tag's count goes past a line that does not read, and counts by the lines that do, so that a spoilt line of one card stops no create of another.
///
/// Scenario: on the board `main`, in one unit at noon, the cards 1, 2 and 3 are created, each with the tag `ops`, and the card 4 with none; then the card 4 is split into the piece 5, with `ops` as the split gives it. By hand, the texts of the card 1's creation and of the card 2's tag are made no JSON, and the time of the card 4's split is moved past what a time holds. A unit a second after noon locks `main` and asks the count of `ops`.
///
/// Expected behavior:
/// - `ops` has brought 3 cards: the card 1, whose tag still reads; the card 3; and the card 5, which no line that reads says is a piece. The card 2, whose tag no line that reads says, is not among them.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_capped_tags_count_goes_past_a_line_that_does_not_read<S: Stores>(stores: &S) {
    let main = board("main");
    let noon = stores.fixed(instant(DAY + 43_200, 0));
    let later = stores.fixed(instant(DAY + 43_201, 0));
    kept_policy(&noon, &policy(&["main"])).await;
    let mut lines = Vec::new();
    for (id, number) in [(card(1), 1), (card(2), 2), (card(3), 3)] {
        lines.extend([created(id, &main, number), tagged(id, "ops")]);
    }
    lines.push(created(card(4), &main, 4));
    let cards = [card(1), card(2), card(3), card(4)];
    written(&noon, Some(&main), &cards, &lines).await;
    let pieces = [
        split(card(4), &[card(5)]),
        grown(card(5), &main, 5, Some(card(4))),
        tagged(card(5), "ops"),
    ];
    written(&noon, Some(&main), &[card(4), card(5)], &pieces).await;
    let no_json = "swordfish".to_owned();
    for spoilt in [
        ByHand::Payload(1, no_json.clone()),
        ByHand::Payload(4, no_json),
        ByHand::Far(8),
    ] {
        stores.write_by_hand(spoilt).await;
    }

    let unit = sure(later.begin().await, "begin");
    let (unit, _) = sure(later.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(later.now(unit).await, "now");
    let wanted = Wanted {
        capped: Some((main, vec![tag("ops")])),
        from: None,
    };
    let (_, facts) = sure(later.facts(unit, &wanted).await, "facts");

    assert_eq!(facts.today, BTreeMap::from([(tag("ops"), 3)]));
}

/// The facts give the reporter of the card that a new card grows out of.
///
/// Scenario: the card 1 is created, its reporter an actor of its own. A unit locks the card 1 and reads its time, then asks three times: for the reporter of the card 1; for the reporter of the card 3, which is not there; and for nothing.
///
/// Expected behavior:
/// - the first answer is the card 1's reporter;
/// - the second and the third give no reporter, and none gives a count.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_facts_give_the_reporter_of_the_card_grown_out_of<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    let reporter = ActorId::numbered(0xe001);
    kept_policy(&store, &policy(&["main"])).await;
    let first = [reported(card(1), &main, 1, reporter)];
    written(&store, Some(&main), &[card(1)], &first).await;

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (mut unit, _) = sure(store.now(unit).await, "now");
    let mut answers = Vec::new();
    for from in [Some(card(1)), Some(card(3)), None] {
        let wanted = Wanted { capped: None, from };
        let (kept, facts) = sure(store.facts(unit, &wanted).await, "facts");
        answers.push((facts.from_reporter, facts.today.len()));
        unit = kept;
    }

    assert_eq!(answers, [(Some(reporter), 0), (None, 0), (None, 0)]);
}
