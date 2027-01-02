// SPDX-License-Identifier: Apache-2.0
//! The clauses of the lookups outside any unit: a card by its board and its number, the same card with its lines in a unit that reads one moment, and the cards that hold a link to an address, with what a replay finds of the links; in `begun`, that of a unit's question whether a turn was ever begun; and, in `listed`, those of a list of cards, and, in `asked`, those of a list of asks.

mod asked;
mod begun;
mod listed;

use std::num::NonZeroU32;

use wire::board::{CardId, Target};

use crate::suite::given::{
    board, card, created, incompressible, kept_policy, linked, linked_to, policy, read, sure,
    unlinked, written,
};
use crate::suite::{ByHand, Stores};
use crate::{CardNamed, Line, Read, Replay, Store, WithLines};

pub use asked::{
    a_cards_asks_are_listed_whomever_they_wait_for,
    a_person_is_listed_the_asks_that_wait_for_them_and_no_other,
    asks_are_listed_by_when_each_was_put_a_page_at_a_time,
};
pub use begun::a_turn_was_begun_where_its_organisations_log_holds_a_start;
pub use listed::{
    a_list_read_while_cards_are_written_tells_none_twice,
    a_list_tells_what_a_cards_lines_fold_into_whatever_text_they_hold,
    a_reader_is_listed_and_counted_the_open_cards_that_they_read_and_no_other,
    each_filter_narrows_a_list_and_its_counts_but_the_role_its_page_alone,
};

/// A card is read by its board and its number, as `read_card` reads it, and none is read where the store holds no card of that number on that board.
///
/// Scenario: a policy keeps the boards `main` and `other`; the cards 1 and 2 are created on `main`, numbered 1 and 2, and the card 3 on `other`, numbered 1. The cards numbered 1 and 2 on `main` and 1 on `other` are read, then the card numbered 3 on `main`, and the card numbered 1 on `none`, a board that the store does not keep.
///
/// Expected behavior:
/// - each of the three cards reads by its board and its number as `read_card` reads it;
/// - the number that `main` has given no card, and the board that the store does not keep, each read none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_card_is_read_by_its_board_and_its_number<S: Stores>(stores: &S) {
    let store = stores.store();
    let (main, other) = (board("main"), board("other"));
    kept_policy(&store, &policy(&["main", "other"])).await;
    let on_main = [card(1), card(2)];
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    written(&store, Some(&main), &on_main, &made).await;
    written(
        &store,
        Some(&other),
        &[card(3)],
        &[created(card(3), &other, 1)],
    )
    .await;

    let mut reads = Vec::new();
    for (each, on, number) in [
        (card(1), &main, 1),
        (card(2), &main, 2),
        (card(3), &other, 1),
    ] {
        reads.push((
            each,
            numbered(&store, on, number).await,
            read(&store, each).await,
        ));
    }
    let unnumbered = numbered(&store, &main, 3).await;
    let unkept = numbered(&store, &board("none"), 1).await;

    for (each, by_number, by_id) in reads {
        assert!(by_id.is_some(), "{each}: no card");
        assert_eq!(by_number, by_id, "{each}");
    }
    assert_eq!(unnumbered, None);
    assert_eq!(unkept, None);
}

/// Returns the card numbered `number` on `board`, as `read_numbered` reads it.
async fn numbered<S: Store>(store: &S, board: &wire::board::BoardId, number: u32) -> Option<Read> {
    let number = sure(NonZeroU32::new(number).ok_or(number), "a card's number");
    sure(store.read_numbered(board, number).await, "read_numbered")
}

/// A unit that is begun on a card reads the card, by its id and by its board and number alike, with every line of it, and goes on at that moment: what another unit keeps after it began it does not read. A card that the store does not hold is none.
///
/// Scenario: a policy keeps the boards `main` and `other`, and the card 1 is created on `main`, numbered 1, and then, in a unit of its own, linked to the address `a`. A unit is begun on the card by its id, and another by its number. Then a third unit links the card to the address `b`, and a second policy, of `main` alone, is kept; and the last policy is read in the first two. One more unit is begun on the card by its id. Then units are begun on the card 2, on the card numbered 2 on `main`, and on the card numbered 1 on `other` and on `none`, a board that the store does not keep.
///
/// Expected behavior:
/// - the first two read the card as `read_card` read it before the third unit, with its two lines, in the order in which they were kept;
/// - each reads the first policy as the last;
/// - the one begun after reads the card with its three lines;
/// - each of the last four reads none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_begun_on_a_card_reads_it_and_its_lines_at_one_moment<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main", "other"])).await;
    let made = [created(card(1), &main, 1)];
    let mut lines = written(&store, Some(&main), &[card(1)], &made).await;
    let first = [linked_to(card(1), 1, Target::Address("a".to_owned()))];
    lines.extend(written(&store, None, &[card(1)], &first).await);
    let before = read(&store, card(1)).await;
    let numbered = |on: &str, number| {
        let number = sure(NonZeroU32::new(number).ok_or(number), "a card's number");
        CardNamed::Numbered(board(on), number)
    };
    let by_id = sure(store.begin_on(&CardNamed::Id(card(1))).await, "begin_on");
    let by_number = sure(store.begin_on(&numbered("main", 1)).await, "begin_on");

    let second = [linked_to(card(1), 2, Target::Address("b".to_owned()))];
    let third = written(&store, None, &[card(1)], &second).await;
    kept_policy(&store, &policy(&["main"])).await;
    let mut reads = Vec::new();
    for (unit, whole) in [by_id, by_number] {
        let (_, last) = sure(store.policy(unit).await, "policy");
        reads.push((whole, last.map(|last| last.number.get().get())));
    }
    let (_, after) = sure(store.begin_on(&CardNamed::Id(card(1))).await, "begin_on");
    let mut none = Vec::new();
    for named in [
        CardNamed::Id(card(2)),
        numbered("main", 2),
        numbered("other", 1),
        numbered("none", 1),
    ] {
        none.push(sure(store.begin_on(&named).await, "begin_on").1);
    }

    let whole = before.map(|read| WithLines {
        read,
        lines: lines.clone(),
    });
    assert!(whole.is_some(), "no card");
    assert_eq!(reads, [(whole.clone(), Some(1)), (whole, Some(1))]);
    lines.extend(third);
    assert_eq!(after.map(|whole| whole.lines), Some(lines));
    assert_eq!(none, [None, None, None, None]);
}

/// The cards that hold a link to an address are found, each once and in the order of their ids: a link counts from the unit that adds it until the unit that removes it.
///
/// Scenario: a policy keeps the board `main`, and the cards 1, 2, 3 and 4 are created on it. In one unit, the card 2 is linked to the address `a` first, so that the link of the card of the greater id is kept before the others, and then the card 1 to `a` twice, under two links, and to `b`; in another, the card 3 is linked to `a`, and the card 4 to the card 1, by its id. Then the card 3's link is removed. The cards linked to `a`, to `b`, to the text of the card 1's id, and to `c` are found.
///
/// Expected behavior:
/// - `a` finds the cards 1 and 2, the card 1 once, and the card 1 first, though its links were kept after the card 2's;
/// - `b` finds the card 1;
/// - the card 1's id is no address, so the link of the card 4 to that card is not found by it;
/// - `c`, which no link names, finds none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_cards_that_hold_a_link_to_an_address_are_found_each_once<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2), card(3), card(4)];
    let made: Vec<Line> = cards
        .iter()
        .zip(1..)
        .map(|(each, number)| created(*each, &main, number))
        .collect();
    written(&store, Some(&main), &cards, &made).await;
    let first = [
        linked_to(card(2), 1, Target::Address("a".to_owned())),
        linked_to(card(1), 2, Target::Address("a".to_owned())),
        linked_to(card(1), 3, Target::Address("a".to_owned())),
        linked_to(card(1), 4, Target::Address("b".to_owned())),
    ];
    written(&store, None, &[card(1), card(2)], &first).await;
    let second = [
        linked_to(card(3), 5, Target::Address("a".to_owned())),
        linked_to(card(4), 6, Target::Card(card(1))),
    ];
    written(&store, None, &[card(3), card(4)], &second).await;
    written(&store, None, &[card(3)], &[unlinked(card(3), 5)]).await;

    let found = [
        linked(&store, "a").await,
        linked(&store, "b").await,
        linked(&store, &card(1).to_string()).await,
        linked(&store, "c").await,
    ];

    assert_eq!(
        found,
        [
            vec![card(1), card(2)],
            vec![card(1)],
            Vec::new(),
            Vec::new()
        ]
    );
}

/// A replay compares each card's links, as its lines fold them, with what the store keeps of them, and finds a card whose kept link was moved off its lines.
///
/// Scenario: a policy keeps the board `main`, and the cards 1 and 2 are created on it. The card 1 is linked to the address `a` and to the card 2, the card 2 to `a` and to `b`, and the card 2's link to `b` is removed. Then a line links the card 1 to the address `c` under the id of its link to the card 2: the board refuses such a command (law 10), and a store keeps the line that it is given, as the fold does, by its later target. The log is replayed, and the cards linked to `c` are found; then, by hand, the locator that the store keeps of the card 2's link is moved to `elsewhere`, and the log is replayed again, and the cards linked to `a` are found.
///
/// Expected behavior:
/// - the first replay folds both cards and finds no drift, and `c` finds the card 1;
/// - the second replay finds the card 2 drifted, and the card 1 not;
/// - `a` then finds the card 1 alone: the lookup reads what the store keeps, which the replay reports and does not mend.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_replay_finds_a_link_kept_off_its_cards_lines<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2)];
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    let mut entries = written(&store, Some(&main), &cards, &made).await;
    let made_links = [
        linked_to(card(1), 1, Target::Address("a".to_owned())),
        linked_to(card(1), 2, Target::Card(card(2))),
        linked_to(card(2), 3, Target::Address("a".to_owned())),
        linked_to(card(2), 4, Target::Address("b".to_owned())),
    ];
    entries.extend(written(&store, None, &cards, &made_links).await);
    entries.extend(written(&store, None, &[card(2)], &[unlinked(card(2), 4)]).await);
    let again = [linked_to(card(1), 2, Target::Address("c".to_owned()))];
    entries.extend(written(&store, None, &[card(1)], &again).await);

    let replayed = sure(store.replay().await, "replay");
    let retargeted = linked(&store, "c").await;
    stores
        .write_by_hand(ByHand::Locator(card(2), "elsewhere".to_owned()))
        .await;
    let moved = sure(store.replay().await, "replay");
    let found = linked(&store, "a").await;

    let lines = u64::try_from(entries.len()).unwrap_or(u64::MAX);
    assert_eq!(
        replayed,
        Replay {
            cards: 2,
            newer: 0,
            lines,
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
    assert_eq!(retargeted, [card(1)]);
    assert_eq!(
        moved,
        Replay {
            cards: 2,
            newer: 0,
            lines,
            drifted: vec![card(2)],
            unread: Vec::new(),
        }
    );
    assert_eq!(found, [card(1)]);
}

/// A replay names a card whose lines hold links and whose kept links are all gone, as a program that keeps no table of links leaves it.
///
/// Scenario: a policy keeps the board `main`, and the cards 1 and 2 are created on it. The card 1 is linked to the addresses `a` and `b`, and the card 2 to `a`. The log is replayed; then, by hand, every link that the store keeps of the card 1 is dropped, the log is replayed again, and the cards linked to `a` are found.
///
/// Expected behavior:
/// - the first replay folds both cards and finds no drift;
/// - the second finds the card 1 drifted, and the card 2 not;
/// - `a` then finds the card 2 alone: the lookup reads what the store keeps, which the replay reports and does not mend.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_replay_finds_a_card_whose_kept_links_are_all_gone<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2)];
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    let mut entries = written(&store, Some(&main), &cards, &made).await;
    let linking = [
        linked_to(card(1), 1, Target::Address("a".to_owned())),
        linked_to(card(1), 2, Target::Address("b".to_owned())),
        linked_to(card(2), 3, Target::Address("a".to_owned())),
    ];
    entries.extend(written(&store, None, &cards, &linking).await);

    let replayed = sure(store.replay().await, "replay");
    stores.write_by_hand(ByHand::Unlinked(card(1))).await;
    let gone = sure(store.replay().await, "replay");
    let found = linked(&store, "a").await;

    let lines = u64::try_from(entries.len()).unwrap_or(u64::MAX);
    let replay = |drifted| Replay {
        cards: 2,
        newer: 0,
        lines,
        drifted,
        unread: Vec::new(),
    };
    assert_eq!(replayed, replay(Vec::new()));
    assert_eq!(gone, replay(vec![card(1)]));
    assert_eq!(found, [card(2)]);
}

/// An address is kept whatever its length and its characters: one that holds a null character, and one of several thousand characters that do not compress, are each found by `linked` and by no other address, and a replay finds no drift.
///
/// Scenario: a policy keeps the board `main`, and the cards 1 and 2 are created on it. In one unit, the card 1 is linked to the address `a`, a null character and `b`, and the card 2 to an address of 6,400 characters that do not compress. Each of the two addresses is looked up; then `ab`, the long address less its last character, a null character alone, and `a` and a null character, which no link names; then the log is replayed.
///
/// Expected behavior:
/// - the address that holds a null character finds the card 1, and the long one the card 2;
/// - each of the four that no link names finds none;
/// - the replay folds both cards and finds no drift.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_address_is_kept_and_found_whatever_its_length_and_its_characters<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    let main = board("main");
    kept_policy(&store, &policy(&["main"])).await;
    let cards = [card(1), card(2)];
    let made = [created(card(1), &main, 1), created(card(2), &main, 2)];
    let mut entries = written(&store, Some(&main), &cards, &made).await;
    let (nul, long) = ("a\u{0}b".to_owned(), incompressible(6400));
    let links = [
        linked_to(card(1), 1, Target::Address(nul.clone())),
        linked_to(card(2), 2, Target::Address(long.clone())),
    ];
    entries.extend(written(&store, None, &cards, &links).await);

    let found = [linked(&store, &nul).await, linked(&store, &long).await];
    let mut shorter = long.clone();
    shorter.pop();
    let mut unheld = Vec::new();
    for address in ["ab", &shorter, "\u{0}", "a\u{0}"] {
        unheld.push(linked(&store, address).await);
    }
    let replayed = sure(store.replay().await, "replay");

    assert_eq!(found, [vec![card(1)], vec![card(2)]]);
    assert_eq!(unheld, vec![Vec::<CardId>::new(); 4]);
    assert_eq!(
        replayed,
        Replay {
            cards: 2,
            newer: 0,
            lines: u64::try_from(entries.len()).unwrap_or(u64::MAX),
            drifted: Vec::new(),
            unread: Vec::new(),
        }
    );
}
