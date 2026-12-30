// SPDX-License-Identifier: Apache-2.0
//! The clauses of the feed: a follower reads every kept line once, in `seq` order, no more at a time than it asked for, and never a line of a unit that is not kept yet, nor past a line whose number is none; in `cell`, the cell's side reads every organisation's head, by which a follower of them all finds the logs that moved; and, in `page`, a page gives each line with its board.

mod cell;
mod page;

use std::cell::Cell;
use std::num::NonZeroU16;

use wire::board::{GREATEST_EXACT, Seq};

use crate::suite::given::{
    board, card, case, created, fed, followed, kept_policy, note, policy, sure, written,
};
use crate::suite::{ByHand, Stores};
use crate::{Fed, Followed, Store};

pub use self::cell::the_cells_side_reads_every_organisations_head;
pub use self::page::a_page_gives_each_line_with_its_board_or_one_cards_lines_alone;

/// A follower reads the kept lines after its place, in `seq` order and no more than it asked for, with the head; a line whose unit is not kept yet is not read, and the follower reads it from the same place once it is.
///
/// Scenario: an empty log is followed. Two units write five lines: the cards 1 and 2 created, the first noted twice and the second once. A third unit notes the card 1 and holds its line unkept, while the log is followed from its start two lines at a time, and once more as a whole; the third unit finishes, and the log is followed from the fifth line.
///
/// Expected behavior:
/// - the empty log answers no line and no head;
/// - the steps answer the lines 1 and 2, 3 and 4, 5, then none, each with the head 5;
/// - the whole log, while the third unit holds its line, is the five lines that `append` returned, whole;
/// - after the third unit finishes, the follower reads its line, the 6th, with the head 6.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_follower_reads_the_kept_lines_after_its_place_within_its_limit<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    let two = NonZeroU16::MIN.saturating_add(1);
    let empty = sure(store.follow(None, two).await, "follow");
    kept_policy(&store, &policy(&["main"])).await;
    let mut entries = written(
        &store,
        Some(&main),
        &[card(1), card(2)],
        &[created(card(1), &main, 1), created(card(2), &main, 2)],
    )
    .await;
    let noted = [
        note(card(1), "one"),
        note(card(1), "two"),
        note(card(2), "one"),
    ];
    entries.extend(written(&store, None, &[card(1), card(2)], &noted).await);

    let unit = sure(store.begin().await, "begin");
    let (unit, _) = sure(store.lock(unit, card(1)).await, "lock");
    let (unit, _) = sure(store.now(unit).await, "now");
    let (unit, held) = sure(store.append(unit, &[note(card(1), "held")]).await, "append");
    let mut steps = Vec::new();
    let mut place = None;
    for _ in 0..4 {
        let step = sure(store.follow(place, two).await, "follow");
        place = last(&step.lines).or(place);
        steps.push(step);
    }
    let whole = followed(&store).await;
    sure(store.finish(unit).await, "finish");
    let after = sure(store.follow(place, two).await, "follow");

    assert_eq!(
        empty,
        Followed {
            lines: Vec::new(),
            head: None
        }
    );
    assert_eq!(
        steps
            .iter()
            .map(|step| (seqs(&step.lines), step.head))
            .collect::<Vec<_>>(),
        [
            (vec![1, 2], Seq::new(5)),
            (vec![3, 4], Seq::new(5)),
            (vec![5], Seq::new(5)),
            (vec![], Seq::new(5)),
        ]
    );
    assert_eq!(whole, fed(&entries));
    assert_eq!(
        after,
        Followed {
            lines: fed(&held),
            head: Seq::new(6)
        }
    );
}

/// A follower beside two writers reads every line once, in `seq` order, however their units and its reads fall.
///
/// Scenario: the cards 1 and 2 are created. Two writers each note one of them in ten units, one after the other, while a follower follows from its place three lines at a time, until the writers have ended and it reads nothing more.
///
/// Expected behavior:
/// - the follower reads the lines 1 to 22, each once and in order;
/// - no answer holds more than three lines, and each answer's head is at least its last line.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_follower_beside_writers_reads_every_line_once_in_seq_order<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    let three = NonZeroU16::MIN.saturating_add(2);
    kept_policy(&store, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&store, Some(&main), &[card(1), card(2)], &made).await;
    let ended = Cell::new(false);
    let writer = |n: u8| {
        let store = &store;
        async move {
            for _ in 0..10 {
                written(store, None, &[card(n)], &[note(card(n), "noted")]).await;
            }
        }
    };
    let writers = async {
        stores.both(Box::pin(writer(1)), Box::pin(writer(2))).await;
        ended.set(true);
    };
    let follower = async {
        let (mut read, mut answers) = (Vec::new(), Vec::new());
        // A store that answers a line twice would keep the follower going: it stops past
        // the lines that there are.
        while read.len() <= 22 {
            let last = ended.get();
            let step = sure(store.follow(read.last().copied(), three).await, "follow");
            read.extend(seqs(&step.lines).into_iter().filter_map(Seq::new));
            if last && step.lines.is_empty() {
                break;
            }
            answers.push((step.lines.len(), last_seq(&step.lines), step.head));
        }
        (read, answers)
    };
    let ((), (read, answers)) = stores.both(Box::pin(writers), Box::pin(follower)).await;

    assert_eq!(
        read.iter().map(|seq| seq.get().get()).collect::<Vec<_>>(),
        (1..=22).collect::<Vec<_>>()
    );
    for (count, last, head) in answers {
        assert!(count <= 3, "{count} lines in one answer");
        assert!(
            last <= head.map(|head| head.get().get()),
            "{last:?} {head:?}"
        );
    }
}

/// A line whose number is no line's fails each read that meets it, since nobody could then say which line was passed: a follower does not go past it, and no page is given without it.
///
/// Scenario: a card is created on `main` and noted. By hand, the note, the line 2, is moved to 2^53, one past the greatest number of a line, and the head stays at 2, which is a line's number, so that a failure is the line's alone. The log is followed from its start; a page is read of it whole, and one of the card alone.
///
/// Expected behavior:
/// - each of the three is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_line_without_a_number_fails_the_read<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let made = [created(card(1), &main, 1), note(card(1), "noted")];
    written(&store, Some(&main), &[card(1)], &made).await;
    let past = ByHand::Seq(2, GREATEST_EXACT + 1);
    stores.write_by_hand(past).await;

    let follow = store.follow(None, NonZeroU16::MAX).await.err();
    let whole = store.page(None, None, NonZeroU16::MAX).await.err();
    let of_card = store.page(None, Some(card(1)), NonZeroU16::MAX).await.err();

    let met = [follow, whole, of_card];
    assert_eq!(
        met.each_ref().map(|failure| case(failure.as_ref())),
        [Some("Corrupt"); 3],
        "{met:?}"
    );
}

/// Returns the `seq` of the last of `lines`, where there is one.
fn last(lines: &[Fed]) -> Option<Seq> {
    seqs(lines).last().copied().and_then(Seq::new)
}

/// Returns the `seq` of the last of `lines` as a number, where there is one.
fn last_seq(lines: &[Fed]) -> Option<u64> {
    seqs(lines).last().copied()
}

/// Returns the `seq` of each of `lines`, in their order.
fn seqs(lines: &[Fed]) -> Vec<u64> {
    lines
        .iter()
        .map(|line| match line {
            Fed::Line(entry) => entry.seq.get().get(),
            Fed::Newer {
                seq,
                card: _,
                kind: _,
                v: _,
            }
            | Fed::Unread {
                seq,
                card: _,
                kind: _,
            } => seq.get().get(),
        })
        .collect()
}
