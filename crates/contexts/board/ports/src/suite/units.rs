// SPDX-License-Identifier: Apache-2.0
//! The clauses of a unit's whole: what one that is dropped or fails leaves, how the store reads a line that a newer program wrote, and how it reads a line that names no card; and, in `order`, the order of its calls.

mod order;

use std::collections::BTreeSet;
use std::num::{NonZeroU16, NonZeroU32};

use wire::Sample as _;
use wire::board::{BoardId, CardId, Seq};
use wire::log::Event;

use crate::suite::given::{
    about_none, board, card, case, created, fed, followed, kept_policy, locked, next_number, note,
    policy, read, sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Fed, Followed, Locking, Read, Replay, Store};

pub use order::a_call_out_of_the_units_order_is_misused;

/// A unit dropped before `finish`, or one that met a failure, writes nothing: no policy, board, card, line, number or head.
///
/// Scenario: a unit keeps a policy of the board `main` and is dropped; another keeps it and finishes. A unit creates a card and is dropped; another creates it, then locks a second card after the time, and is dropped with the failure that it meets. A last unit creates the card.
///
/// Expected behavior:
/// - after the first drop, the store keeps no policy, and `lock_board` of `main` is `Corrupt`;
/// - the policy then kept is numbered 1;
/// - after the second drop and after the failure, the card is not there, as `lock` and `read_card` read it, `main`'s next number is still 1, and the log holds no line and no head;
/// - the misordered lock is `Misused`;
/// - the last unit's line takes the `seq` 1 and the revision 1, and the log holds it as `append` returned it, and nothing else;
/// - the card reads as the fold of that line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_dropped_or_failed_writes_nothing<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    let files = policy(&["main"]);
    let unit = sure(store.begin().await, "begin");
    let unit = sure(store.lock_policy(unit).await, "lock_policy");
    drop(sure(store.keep_policy(unit, &files).await, "keep_policy"));
    let unit = sure(store.begin().await, "begin");
    assert_eq!(sure(store.policy(unit).await, "policy").1, None);
    let unit = sure(store.begin().await, "begin");
    let unkept = store.lock_board(unit, &main).await.err();
    assert_eq!(case(unkept.as_ref()), Some("Corrupt"), "{unkept:?}");
    assert_eq!(kept_policy(&store, &files).await, 1);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    drop(sure(
        store.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    ));
    assert!(locked(&store, card(1)).await.is_none());
    assert_eq!(next_number(&store, &main).await, 1);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock_board(unit, &main).await, "lock_board");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, _) = sure(
        store.append(unit, &[created(card(1), &main, 1)]).await,
        "append",
    );
    let misused = store.lock(unit, card(2)).await.err();
    assert_eq!(case(misused.as_ref()), Some("Misused"), "{misused:?}");
    assert!(locked(&store, card(1)).await.is_none());
    assert!(read(&store, card(1)).await.is_none());
    assert_eq!(next_number(&store, &main).await, 1);
    assert_eq!(
        sure(store.follow(None, NonZeroU16::MAX).await, "follow"),
        Followed {
            lines: Vec::new(),
            head: None
        }
    );

    let entries = written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1)],
    )
    .await;
    assert_eq!(super::given::places(&entries), [(1, 1)]);
    assert_eq!(followed(&store).await, fed(&entries));
    let fold = board_domain::replay(&entries).map(|card| Read::Card(Box::new(card)));
    assert_eq!(read(&store, card(1)).await, fold);
}

/// A card that holds a line of a kind, or of a shape of its kind, that this program does not know reads as the first such line, with the board that the store keeps of the card, through `lock`, `lock_if_free`, `read_card` and `read_numbered`; a follower is passed the line with its place, and a replay counts the card and leaves it unfolded.
///
/// Scenario: three cards are created and noted, the first and the third on `main` and the second on `side`; a line of the kind `card.unknown` in its first shape is written by hand on the first card, and one of `note.added` in its second shape on the second; each card is read in each of the four ways, the log is followed from its start, and replayed.
///
/// Expected behavior:
/// - in the four ways alike, the first reads as `Newer` with the board `main`, the kind `card.unknown` and the shape 1, and the second as `Newer` with the board `side`, the kind `note.added` and the shape 2;
/// - the third card, with no such line, reads as a card of revision 2 in each;
/// - the follower reads the six lines that `append` returned, then the 7th line, passed as `Newer` on the first card, and the 8th, on the second;
/// - the replay reads 8 lines, folds the third card, counts the two others as newer, and finds no drift.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_that_a_newer_program_wrote_reads_as_newer_and_a_follower_passes_it<
    S: Stores,
>(
    stores: &S,
) {
    let store = stores.store();
    let (main, side) = (board("main"), board("side"));
    kept_policy(&store, &policy(&["main", "side"])).await;
    let mut entries = Vec::new();
    for (each, on, number) in [(1, &main, 1), (3, &main, 2), (2, &side, 1)] {
        let made = [created(card(each), on, number), note(card(each), "noted")];
        entries.extend(written(&store, Some(on), &[card(each)], &made).await);
    }
    let second = NonZeroU16::MIN.saturating_add(1);
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(1)),
            kind: "card.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    stores
        .write_by_hand(ByHand::Line {
            card: Some(card(2)),
            kind: "note.added".to_owned(),
            v: second,
        })
        .await;
    let unknown = Read::Newer {
        board: main.clone(),
        kind: "card.unknown".to_owned(),
        v: NonZeroU16::MIN,
    };
    let newer_note = Read::Newer {
        board: side.clone(),
        kind: "note.added".to_owned(),
        v: second,
    };
    let mut passed = fed(&entries);
    passed.push(Fed::Newer {
        seq: sure(Seq::new(7).ok_or("zero"), "a seq"),
        card: Some(card(1)),
        kind: "card.unknown".to_owned(),
        v: NonZeroU16::MIN,
    });
    passed.push(Fed::Newer {
        seq: sure(Seq::new(8).ok_or("zero"), "a seq"),
        card: Some(card(2)),
        kind: "note.added".to_owned(),
        v: second,
    });

    let [first, noted, third] = [(1, &main, 1), (2, &side, 1), (3, &main, 2)]
        .map(|(each, on, number)| each_way(&store, card(each), on, number));
    assert_eq!(first.await, vec![Some(unknown); 4]);
    assert_eq!(noted.await, vec![Some(newer_note); 4]);
    let revisions: Vec<_> = third
        .await
        .iter()
        .map(|read| super::given::revision(read.as_ref()))
        .collect();
    assert_eq!(revisions, [Some(2); 4]);
    assert_eq!(followed(&store).await, passed);
    assert_eq!(
        sure(store.replay().await, "replay"),
        Replay {
            cards: 1,
            newer: 2,
            lines: 8,
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
}

/// Returns `card`, numbered `number` on `on`, as each of the store's four reads of a card reads it: `lock`, `lock_if_free`, `read_card` and `read_numbered`.
async fn each_way<S: Store>(
    store: &S,
    card: CardId,
    on: &BoardId,
    number: u32,
) -> Vec<Option<Read>> {
    let unit = sure(store.begin().await, "begin");
    let free = match sure(store.lock_if_free(unit, card).await, "lock_if_free") {
        Locking::Locked(_, read) => Some(read),
        Locking::Elsewhere(_) | Locking::NoCard(_) => None,
    };
    let number = sure(NonZeroU32::new(number).ok_or("zero"), "a number");
    vec![
        locked(store, card).await,
        free,
        read(store, card).await,
        sure(store.read_numbered(on, number).await, "read_numbered"),
    ]
}

/// A unit appends a line that names no card, as a line about the organisation does, beside a card's: it takes the next `seq` and the log's chain as any line does, and moves no card's revision.
///
/// Scenario: a unit that locks nothing appends the first line of the log, a grant given, which names no card. A card is created on `main`, and in one unit noted, a grant is given again, and it is noted once more. A follower reads the whole log, the log's chain is checked, and the log is replayed.
///
/// Expected behavior:
/// - `append` returns the grants' lines with the `seq` 1 and 4 and no spot, and the card's with the `seq` 2, 3 and 5, at its revisions 1, 2 and 3;
/// - the follower reads each line as `append` returned it;
/// - the check finds the chain whole, at the tip 5;
/// - the replay reads 5 lines, folds the one card, and finds no drift.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_that_names_no_card_is_appended_and_moves_no_revision<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let given: Vec<Event> = Event::samples()
        .into_iter()
        .filter(|event| event.kind() == "grant.given")
        .take(1)
        .collect();
    assert_eq!(given.len(), 1);
    let granted: Vec<_> = given.into_iter().map(about_none).collect();
    let mut entries = written(&store, None, &[], &granted).await;
    let made = [created(card(1), &main, 1)];
    entries.extend(written(&store, Some(&main), &[card(1)], &made).await);
    let mut beside = vec![note(card(1), "noted")];
    beside.extend(granted);
    beside.push(note(card(1), "again"));
    entries.extend(written(&store, None, &[card(1)], &beside).await);
    let run = sure(store.chained(None, NonZeroU16::MAX).await, "chained");
    let whole = sure(run.verify(None, &BTreeSet::new()), "the check");

    let spots: Vec<_> = entries
        .iter()
        .map(|entry| entry.spot.map(|spot| (spot.card, spot.revision.get())))
        .collect();
    let at = |revision| Some((card(1), revision));
    assert_eq!(spots, [None, at(1), at(2), None, at(3)]);
    let seqs: Vec<_> = entries.iter().map(|entry| entry.seq.get().get()).collect();
    assert_eq!(seqs, [1, 2, 3, 4, 5]);
    assert_eq!(followed(&store).await, fed(&entries));
    assert_eq!(whole.tip.map(|tip| tip.seq), Seq::new(5));
    assert_eq!(
        sure(store.replay().await, "replay"),
        Replay {
            cards: 1,
            newer: 0,
            lines: 5,
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
}

/// A line that names no card, as a line about the organisation does, is kept and read: a follower is passed it in its place, with no card; it moves no card's revision; and a replay counts it among the lines that it read and folds it into no card.
///
/// Scenario: a card is created on `main` and noted in one unit; a line about the organisation, of a kind that this program does not know, is written by hand; the card is noted again. A follower reads the whole log, the card is locked and read, and the log is replayed.
///
/// Expected behavior:
/// - the follower reads the two first lines as `append` returned them, then the 3rd, passed as `Newer` with no card, then the last;
/// - the last line is the card's 3rd revision, the 4th line of the log, and the card reads at its revision 3;
/// - the replay reads 4 lines, folds the one card, counts none newer, and finds no drift.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_that_names_no_card_is_fed_and_folds_into_no_card<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let first = written(
        &store,
        Some(&main),
        &[card(1)],
        &[created(card(1), &main, 1), note(card(1), "noted")],
    )
    .await;
    stores
        .write_by_hand(ByHand::Line {
            card: None,
            kind: "org.unknown".to_owned(),
            v: NonZeroU16::MIN,
        })
        .await;
    let last = written(&store, None, &[card(1)], &[note(card(1), "again")]).await;
    let mut passed = fed(&first);
    passed.push(Fed::Newer {
        seq: sure(Seq::new(3).ok_or("zero"), "a seq"),
        card: None,
        kind: "org.unknown".to_owned(),
        v: NonZeroU16::MIN,
    });
    passed.extend(fed(&last));
    let spots: Vec<_> = last
        .iter()
        .map(|entry| {
            (
                entry.seq.get().get(),
                entry.spot.map(|spot| spot.revision.get()),
            )
        })
        .collect();

    assert_eq!(followed(&store).await, passed);
    assert_eq!(spots, [(4, Some(3))]);
    assert_eq!(
        super::given::revision(locked(&store, card(1)).await.as_ref()),
        Some(3)
    );
    assert_eq!(
        super::given::revision(read(&store, card(1)).await.as_ref()),
        Some(3)
    );
    assert_eq!(
        sure(store.replay().await, "replay"),
        Replay {
            cards: 1,
            newer: 0,
            lines: 4,
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
}
