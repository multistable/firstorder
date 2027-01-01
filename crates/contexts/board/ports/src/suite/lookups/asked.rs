// SPDX-License-Identifier: Apache-2.0
//! The clauses of a list of asks: which ones a reader is listed, their own on every card that they read or every one of a card that they name, in which order and in which pages, and what is so of the whole list beside each page.

use std::collections::BTreeSet;
use std::num::{NonZeroU16, NonZeroU32};

use wire::board::{
    Addressee, AskAnswered, AskId, AskKind, AskPut, AskWithdrawn, BoardId, CardId, Need, Seq,
};
use wire::log::Event;

use super::listed::{ANOTHER, READER, at, closed, made, reader};
use crate::suite::Stores;
use crate::suite::given::{board, card, followed, kept_policy, line, policy, sure};
use crate::{Fed, KeptAsk, Line, ListReader, ListedAsks, Store};

/// Returns the line that puts the ask `ask`, a plain question for `to`, on the card `n`.
fn put(n: u8, ask: u128, to: Addressee) -> Line {
    line(
        card(n),
        Event::AskPut(AskPut {
            ask: AskId::numbered(ask),
            kind: AskKind::Question.into(),
            to: to.into(),
            private: false,
            held_for: None,
            question: "Does the export keep the header?".to_owned(),
            options: Vec::new(),
            recommend: None,
            default: None,
            reversible: true,
            blocking: false,
            need: Need::ProductDecision.into(),
        }),
    )
}

/// Returns the line that answers the ask `ask` of the card `n`.
fn answered(n: u8, ask: u128) -> Line {
    line(
        card(n),
        Event::AskAnswered(AskAnswered {
            ask: AskId::numbered(ask),
            option: None,
            words: Some("It does.".to_owned()),
        }),
    )
}

/// Returns the line that withdraws the ask `ask` of the card `n`.
fn withdrawn(n: u8, ask: u128) -> Line {
    line(
        card(n),
        Event::AskWithdrawn(AskWithdrawn {
            ask: AskId::numbered(ask),
            reason: "The schema answers it.".to_owned(),
        }),
    )
}

/// Returns what `store` lists for `reader`, of `card` where it is given, at most `limit` asks after the line `after`.
async fn listed<S: Store>(
    store: &S,
    reader: &ListReader,
    card: Option<CardId>,
    (after, limit): (Option<Seq>, u16),
) -> ListedAsks {
    let limit = sure(NonZeroU16::new(limit).ok_or("zero"), "a page's limit");
    sure(store.asks(reader, card, after, limit).await, "asks")
}

/// Returns the line numbered `number`.
fn seq(number: u64) -> Seq {
    sure(Seq::new(number).ok_or("zero"), "a line's number")
}

/// What a page of a list says, but for what each ask says: the number of each ask's line, in its order, or none where this program does not read it; how many the list holds; the boards that hold them; and the log's head.
type Said = (Vec<Option<u64>>, u64, BTreeSet<BoardId>, Option<Seq>);

/// Returns what `page` says.
fn said(page: ListedAsks) -> Said {
    let line = |ask: &KeptAsk| match &ask.line {
        Fed::Line(entry) => Some(u64::from(entry.seq.get())),
        Fed::Newer {
            seq: _,
            card: _,
            kind: _,
            v: _,
        }
        | Fed::Unread {
            seq: _,
            card: _,
            kind: _,
        } => None,
    };
    let lines = page.asks.iter().map(line).collect();
    (lines, page.total, page.boards, page.head)
}

/// Returns what a page says that lists the asks of `lines`, all but the list's others, where the list holds `total`, on `boards`, as the log's head was `head`.
fn saying(lines: &[u64], total: u64, boards: &[&str], head: u64) -> Said {
    (
        lines.iter().copied().map(Some).collect(),
        total,
        boards.iter().map(|name| board(name)).collect(),
        Some(seq(head)),
    )
}

/// Keeps the five cards of the clause of a person's asks, with their asks, as its scenario says.
async fn keep_asked<S: Stores>(stores: &S) {
    let (theirs, others) = ((READER, READER), (ANOTHER, ANOTHER));
    let first = [
        made(1, "main", (READER, ANOTHER), |made| {
            "Cut a release".clone_into(&mut made.title);
            made.engineer = Some(ANOTHER);
        }),
        put(1, 1, Addressee::Reporter),
        put(1, 2, Addressee::Engineer),
        put(1, 3, Addressee::Everyone),
    ];
    at(stores, 100, "main", &first).await;
    let second = [
        made(2, "side", others, |_| {}),
        put(2, 4, Addressee::Everyone),
        put(2, 5, Addressee::Engineer),
    ];
    at(stores, 200, "side", &second).await;
    let third = [
        made(3, "main", (ANOTHER, READER), |made| {
            made.engineer = Some(READER);
        }),
        put(3, 6, Addressee::Engineer),
        put(3, 7, Addressee::Engineer),
        put(3, 8, Addressee::Everyone),
        answered(3, 7),
        withdrawn(3, 8),
    ];
    at(stores, 300, "main", &third).await;
    let fourth = [
        made(4, "main", theirs, |_| {}),
        put(4, 9, Addressee::Reporter),
        closed(4),
    ];
    at(stores, 400, "main", &fourth).await;
    let fifth = [
        made(5, "shut", theirs, |_| {}),
        put(5, 10, Addressee::Reporter),
    ];
    at(stores, 500, "shut", &fifth).await;
}

/// A person is listed each ask that waits for them on an open card that they read, and no other: none for somebody else, though they read its card, none for everyone on a card in which they have no part, none that is settled, none of a closed card and none of a card that they do not read. How many there are, and the boards that hold them, are told of those alone.
///
/// Scenario: a policy keeps the boards `main`, `side` and `shut`. The lines 1 to 4, on `main`, create the card 1, which the reader reported and somebody else owns and engineers, and put on it an ask for its reporter, one for its engineer and one for everyone. The lines 5 to 7, on `side`, create the card 2, somebody else's in both and with no engineer, and put one for everyone and one for its engineer. The lines 8 to 13, on `main`, create the card 3, of which the reader is the owner and the engineer, and put two for its engineer and one for everyone, of which the second is answered and the third withdrawn. The lines 14 to 16, on `main`, create the card 4, the reader's in both, put one for its reporter, and close the card. The lines 17 and 18, on `shut`, create the card 5, the reader's in both, and put one for its reporter. The asks are listed for the reader, who reads `main` and `side` whole; `side` whole and what they reported on `main`; `side` whole and what they own on `main`; what they own on `shut`; and nothing; and for somebody else, who reads `main` and `side` whole.
///
/// Expected behavior:
/// - the first is listed the lines 2, 4 and 9, three in all, on `main`; the second the lines 2 and 4; the third the line 9; the fourth the line 18, on `shut`; and the fifth none, of none, on no board;
/// - somebody else is listed the lines 3, 4 and 6, three in all, on `main` and `side`;
/// - each says that the log's last line is the line 18;
/// - the first ask is told with its card's id, board, number, revision and title, with no type, and with its line as a follower of the log reads it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_person_is_listed_the_asks_that_wait_for_them_and_no_other<S: Stores>(stores: &S) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main", "side", "shut"])).await;
    keep_asked(stores).await;

    let whole = reader([&["main", "side"], &[], &[]]);
    let somebody = ListReader {
        actor: ANOTHER,
        ..whole.clone()
    };
    let mut met = Vec::new();
    for reads in [
        whole.clone(),
        reader([&["side"], &["main"], &[]]),
        reader([&["side"], &[], &["main"]]),
        reader([&[], &[], &["shut"]]),
        reader([&[], &[], &[]]),
        somebody,
    ] {
        met.push(said(listed(&store, &reads, None, (None, 100)).await));
    }
    let first = listed(&store, &whole, None, (None, 1)).await.asks;

    assert_eq!(
        met,
        [
            saying(&[2, 4, 9], 3, &["main"], 18),
            saying(&[2, 4], 2, &["main"], 18),
            saying(&[9], 1, &["main"], 18),
            saying(&[18], 1, &["shut"], 18),
            saying(&[], 0, &[], 18),
            saying(&[3, 4, 6], 3, &["main", "side"], 18),
        ]
    );
    let [number, revision] =
        [1, 4].map(|n| sure(NonZeroU32::new(n).ok_or("zero"), "a card's number"));
    let line = followed(&store).await.into_iter().nth(1);
    assert_eq!(
        first,
        [KeptAsk {
            card: card(1),
            board: board("main"),
            number,
            revision,
            title: "Cut a release".to_owned(),
            card_type: None,
            line: sure(line.ok_or("none"), "the log's second line"),
        }]
    );
}

/// A card's own list holds every ask of it that is not settled, whomever it waits for, where its reader reads the card and it is open; and a card that they do not read, one that is closed and one that is not there answer alike.
///
/// Scenario: a policy keeps the boards `main` and `shut`. The lines 1 to 5, on `main`, create the card 1, somebody else's and with no engineer, put on it an ask for its engineer, one for everyone and one for its reporter, and answer the last. The lines 6 to 8, on `main`, create the card 2, put an ask for its reporter, and close it. The lines 9 and 10, on `shut`, create the card 3 and put one for its reporter. A reader of `main`, who has no part in any of them, lists the asks of each of the cards 1 to 4, of which the store holds no fourth, and then those that wait for them.
///
/// Expected behavior:
/// - of the card 1 they are listed the lines 2 and 3, two in all, on `main`;
/// - of each other card, and for themselves, none, of none, on no board.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_cards_asks_are_listed_whomever_they_wait_for<S: Stores>(stores: &S) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main", "shut"])).await;
    let others = (ANOTHER, ANOTHER);
    let first = [
        made(1, "main", others, |_| {}),
        put(1, 1, Addressee::Engineer),
        put(1, 2, Addressee::Everyone),
        put(1, 3, Addressee::Reporter),
        answered(1, 3),
    ];
    at(stores, 100, "main", &first).await;
    let second = [
        made(2, "main", others, |_| {}),
        put(2, 4, Addressee::Reporter),
        closed(2),
    ];
    at(stores, 200, "main", &second).await;
    let third = [
        made(3, "shut", others, |_| {}),
        put(3, 5, Addressee::Reporter),
    ];
    at(stores, 300, "shut", &third).await;

    let reads = reader([&["main"], &[], &[]]);
    let mut met = Vec::new();
    for asked in [Some(1), Some(2), Some(3), Some(4), None] {
        let page = listed(&store, &reads, asked.map(card), (None, 100)).await;
        met.push(said(page));
    }

    let none = || saying(&[], 0, &[], 10);
    assert_eq!(
        met,
        [
            saying(&[2, 3], 2, &["main"], 10),
            none(),
            none(),
            none(),
            none(),
        ]
    );
}

/// A list of asks is read a page at a time, the one put first first, by the time of its line and, of two of one time, by the line's number; and what is so of the whole list stands beside each page, as it was read.
///
/// Scenario: a policy keeps the boards `main` and `side`. At the second 300 the lines 1 to 3 create the card 1 on `main`, the reader's, and put two asks for its reporter; at 200, by a clock that was set back, the line 4 puts a third; and at 400 the lines 5 and 6 create the card 2 on `side`, the reader's too, and put one. The list is read in pages of two. After the first page, at 500, the line 7 withdraws the ask that ended it, and the line 8 puts another on the card 1. It is then read on from the last ask of each page, until a page holds none; and once from the line 99, which the log does not hold.
///
/// Expected behavior:
/// - the pages are of the lines 4 and 2, 3 and 6, 8, and none, though the ask of the line 2 was withdrawn before the second was read;
/// - each says four in all, on `main` and `side`, the first with the line 6 as the log's last, and the others with the line 8;
/// - the page after the line that the log does not hold lists none, and says the same of the list.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn asks_are_listed_by_when_each_was_put_a_page_at_a_time<S: Stores>(stores: &S) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main", "side"])).await;
    let mine = (READER, ANOTHER);
    let first = [
        made(1, "main", mine, |_| {}),
        put(1, 1, Addressee::Reporter),
        put(1, 2, Addressee::Reporter),
    ];
    at(stores, 300, "main", &first).await;
    at(stores, 200, "main", &[put(1, 3, Addressee::Reporter)]).await;
    let third = [
        made(2, "side", mine, |_| {}),
        put(2, 4, Addressee::Reporter),
    ];
    at(stores, 400, "side", &third).await;
    let reads = reader([&["main", "side"], &[], &[]]);

    let mut met = vec![said(listed(&store, &reads, None, (None, 2)).await)];
    let between = [withdrawn(1, 1), put(1, 5, Addressee::Reporter)];
    at(stores, 500, "main", &between).await;
    for after in [2, 6, 8, 99] {
        let page = listed(&store, &reads, None, (Some(seq(after)), 2)).await;
        met.push(said(page));
    }

    let both = &["main", "side"];
    assert_eq!(
        met,
        [
            saying(&[4, 2], 4, both, 6),
            saying(&[3, 6], 4, both, 8),
            saying(&[8], 4, both, 8),
            saying(&[], 4, both, 8),
            saying(&[], 4, both, 8),
        ]
    );
}
