// SPDX-License-Identifier: Apache-2.0
//! The clauses of a list of cards: which cards a reader is listed, by what of each board they read and by each filter, in which order and in which pages, and the count of each role beside them.

use std::num::NonZeroU16;

use board_domain::Listed;
use wire::board::{
    ActorId, CardClosed, CardCreated, CardFilter, CardId, CardMoved, CardType, Closing, Grounds,
    Holder, Role, Seq,
};
use wire::log::Event;
use wire::{Open, Time};

use crate::suite::Stores;
use crate::suite::given::{
    board, card, created, instant, kept_policy, line, policy, sure, tag, tagged, written,
};
use crate::{Counted, KeptCard, Line, ListReader, ListedCards, Store};

/// The reader of the clauses, who reported some of the cards and owns others.
pub(super) const READER: ActorId = ActorId::numbered(0xe1);

/// Somebody else.
pub(super) const ANOTHER: ActorId = ActorId::numbered(0xe2);

/// Returns the line that creates the card `n` on `on`, numbered as its id, in intake, held by the program, of no type and with no engineer, reported by `reporter` and owned by `owner`, with what `more` changes of it.
pub(super) fn made(
    n: u8,
    on: &str,
    (reporter, owner): (ActorId, ActorId),
    more: impl FnOnce(&mut CardCreated),
) -> Line {
    let mut line = created(card(n), &board(on), n.into());
    if let Event::CardCreated(creation) = &mut line.event {
        creation.r#type = None;
        creation.engineer = None;
        creation.reporter = reporter;
        creation.owner = Some(owner);
        more(creation);
    }
    line
}

/// Returns the line that moves the card `n` into the role `to`.
fn moved(n: u8, to: Role) -> Line {
    line(
        card(n),
        Event::CardMoved(CardMoved {
            from: Role::Intake.into(),
            to: to.into(),
            grounds: Grounds::Own,
        }),
    )
}

/// Returns the line that closes the card `n`.
pub(super) fn closed(n: u8) -> Line {
    line(
        card(n),
        Event::CardClosed(CardClosed {
            how: Closing::Answer.into(),
            words: None,
        }),
    )
}

/// Writes `lines` in one unit of `stores`, at the second `at`, which locks the board `on` and each card that they name.
pub(super) async fn at<S: Stores>(stores: &S, second: i64, on: &str, lines: &[Line]) {
    let mut cards: Vec<CardId> = lines.iter().filter_map(|line| line.card).collect();
    cards.sort_unstable();
    cards.dedup();
    let store = stores.fixed(instant(second, 0));
    written(&store, Some(&board(on)), &cards, lines).await;
}

/// Returns the reader of the clauses, who reads every card of the boards `whole`, those that they reported on `reported` and those that they own on `owned`.
pub(super) fn reader([whole, reported, owned]: [&[&str]; 3]) -> ListReader {
    let boards = |names: &[&str]| names.iter().map(|name| board(name)).collect();
    ListReader {
        actor: READER,
        whole: boards(whole),
        reported: boards(reported),
        owned: boards(owned),
    }
}

/// Returns what `store` lists for `reader`, narrowed by `filter`, at most `limit` cards after `after`.
async fn listed<S: Store>(
    store: &S,
    reader: &ListReader,
    filter: &CardFilter,
    after: Option<Seq>,
    limit: u16,
) -> ListedCards {
    let limit = sure(NonZeroU16::new(limit).ok_or("zero"), "a page's limit");
    sure(store.listed(reader, filter, after, limit).await, "listed")
}

/// Returns the ids of the cards of `page`, in its order.
fn ids(page: &ListedCards) -> Vec<CardId> {
    page.cards.iter().map(|card| card.id).collect()
}

/// Returns the count of `cards` cards of the role `role`, whose oldest stands there since the second `second`.
fn count(role: Role, cards: u64, second: i64) -> Counted {
    Counted {
        role: role.into(),
        cards,
        oldest: instant(second, 0),
    }
}

/// A reader is listed each open card of the boards that they read whole, those that they reported and those that they own on the boards that say so, and no other card, the newest first; and each role is counted over those cards alone, with the time since when its oldest stands there, on every page alike.
///
/// Scenario: a policy keeps the boards `main`, `side` and `shut`. At the second 100 the reader reports the card 1 on `main`, somebody else's own, somebody else the card 2, the reader's own, and somebody else the card 3, their own; at 200, on `side`, the card 4 is the reader's in both and the card 5 somebody else's in both; at 300, on `main`, the card 6 is the reader's in both, and is closed; at 400 the card 7, on `shut`, is the reader's in both; and at 500 the card 3 moves into the column that needs a person. The list is read whole by five readers: of `main` and `side` whole; of `side` whole and of what they reported on `main`; of what they reported and of what they own on `main`; of what they own on `shut`; and of nothing. The first of them reads it again in pages of two, each after the last card of the page before.
///
/// Expected behavior:
/// - the first is listed the cards 5, 4, 3, 2 and 1, and counted four in intake since 100 and one that needs a person since 500;
/// - the second the cards 5, 4 and 1, three in intake since 100; the third the cards 2 and 1, two in intake; the fourth the card 7, one in intake since 400; and the last nothing, and no count;
/// - the first's pages are of the cards 5 and 4, 3 and 2, and 1, each beside the counts of the whole list.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_reader_is_listed_and_counted_the_open_cards_that_they_read_and_no_other<
    S: Stores,
>(
    stores: &S,
) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main", "side", "shut"])).await;
    let (theirs, others) = ((READER, READER), (ANOTHER, ANOTHER));
    let first = [
        made(1, "main", (READER, ANOTHER), |_| {}),
        made(2, "main", (ANOTHER, READER), |_| {}),
        made(3, "main", others, |_| {}),
    ];
    at(stores, 100, "main", &first).await;
    let second = [
        made(4, "side", theirs, |_| {}),
        made(5, "side", others, |_| {}),
    ];
    at(stores, 200, "side", &second).await;
    let third = [made(6, "main", theirs, |_| {}), closed(6)];
    at(stores, 300, "main", &third).await;
    at(stores, 400, "shut", &[made(7, "shut", theirs, |_| {})]).await;
    at(stores, 500, "main", &[moved(3, Role::NeedsPerson)]).await;

    let every = CardFilter::default();
    let both = reader([&["main", "side"], &[], &[]]);
    let mut whole = Vec::new();
    for reads in [
        both.clone(),
        reader([&["side"], &["main"], &[]]),
        reader([&[], &["main"], &["main"]]),
        reader([&[], &[], &["shut"]]),
        reader([&[], &[], &[]]),
    ] {
        let page = listed(&store, &reads, &every, None, 100).await;
        whole.push((ids(&page), page.counts));
    }
    let mut pages = Vec::new();
    let mut after = None;
    for _ in 0..3 {
        let page = listed(&store, &both, &every, after, 2).await;
        after = page.cards.last().map(|card| card.listed.created);
        pages.push((ids(&page), page.counts));
    }

    let counts = vec![
        count(Role::Intake, 4, 100),
        count(Role::NeedsPerson, 1, 500),
    ];
    assert_eq!(
        whole,
        [
            ([5, 4, 3, 2, 1].map(card).to_vec(), counts.clone()),
            (
                [5, 4, 1].map(card).to_vec(),
                vec![count(Role::Intake, 3, 100)]
            ),
            ([2, 1].map(card).to_vec(), vec![count(Role::Intake, 2, 100)]),
            (vec![card(7)], vec![count(Role::Intake, 1, 400)]),
            (Vec::new(), Vec::new()),
        ]
    );
    assert_eq!(
        pages,
        [
            ([5, 4].map(card).to_vec(), counts.clone()),
            ([3, 2].map(card).to_vec(), counts.clone()),
            (vec![card(1)], counts),
        ]
    );
}

/// A card held by the reader.
const MINE: Holder = Holder::Person { actor: READER };

/// Returns the card's type `name`.
fn of_type(name: &str) -> CardType {
    sure(name.parse(), "a card's type")
}

/// Writes the four cards that the clause of the filters narrows, as its scenario says.
async fn keep_narrowed<S: Stores>(stores: &S) {
    let first = [
        made(1, "main", (ANOTHER, READER), |made| {
            made.r#type = Some(of_type("bug"));
        }),
        made(2, "main", (ANOTHER, ANOTHER), |made| {
            made.holder = MINE.into();
        }),
        tagged(card(2), "ui"),
        made(3, "main", (ANOTHER, ANOTHER), |made| {
            made.r#type = Some(of_type("bug"));
            made.holder = Holder::NoOne.into();
            made.role = Role::Working.into();
        }),
        tagged(card(3), "ui"),
        tagged(card(3), "flaky"),
    ];
    at(stores, 100, "main", &first).await;
    let second = [made(4, "side", (ANOTHER, READER), |_| {})];
    at(stores, 200, "side", &second).await;
}

/// Returns each filter that the clause of the filters lists its cards by, in the order of its scenario.
fn filters() -> [CardFilter; 11] {
    let every = CardFilter::default;
    let on_main = Some(board("main"));
    [
        CardFilter {
            board: on_main.clone(),
            ..every()
        },
        CardFilter {
            role: Some(Role::Working),
            ..every()
        },
        CardFilter {
            owner: Some(READER),
            ..every()
        },
        CardFilter {
            holder: Some(Holder::Program),
            ..every()
        },
        CardFilter {
            holder: Some(MINE),
            ..every()
        },
        CardFilter {
            holder: Some(Holder::NoOne),
            ..every()
        },
        CardFilter {
            tag: Some(tag("ui")),
            ..every()
        },
        CardFilter {
            r#type: Some(of_type("bug")),
            ..every()
        },
        CardFilter {
            r#type: Some(of_type("feature")),
            ..every()
        },
        CardFilter {
            board: on_main,
            owner: Some(READER),
            ..every()
        },
        CardFilter {
            tag: Some(tag("ui")),
            role: Some(Role::Working),
            ..every()
        },
    ]
}

/// Each filter narrows a list to the cards that it names, two at once to those that both do, and the counts with it, but for the role, which narrows the page alone.
///
/// Scenario: a policy keeps the boards `main` and `side`. The card 1 is a bug on `main`, the reader's own; the card 2, on `main` too, is tagged `ui` and held by the reader; the card 3, on `main`, is a bug held by no one, in the column where work is done, and tagged `ui` and `flaky`; and the card 4, on `side`, is the reader's own and has no type. A reader of both boards is listed the cards by each filter alone: the board, the role, the owner, each of the three holders, the tag and the type, and a type that no card has; then by the board and the owner, and by the tag and the role.
///
/// Expected behavior:
/// - each filter alone lists the cards that it names: `main`, 3, 2 and 1; working, 3; the reader's own, 4 and 1; held by the program, 4 and 1, by the reader, 2, and by no one, 3; tagged `ui`, 3 and 2; bugs, 3 and 1; and of the type that no card has, none;
/// - the two pairs list the card 1, and the card 3;
/// - the counts beside each are those of the cards that it lists, but beside the role alone, those of all four, and beside the tag and the role, those of the two that carry the tag.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_filter_narrows_a_list_and_its_counts_but_the_role_its_page_alone<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main", "side"])).await;
    keep_narrowed(stores).await;

    let filters = filters();
    let both = reader([&["main", "side"], &[], &[]]);
    let mut met = Vec::new();
    for filter in &filters {
        let page = listed(&store, &both, filter, None, 100).await;
        met.push((ids(&page), page.counts));
    }

    let working = count(Role::Working, 1, 100);
    let intake = |cards, second| count(Role::Intake, cards, second);
    let expected: [(&[u8], Vec<Counted>); 11] = [
        (&[3, 2, 1], vec![intake(2, 100), working.clone()]),
        (&[3], vec![intake(3, 100), working.clone()]),
        (&[4, 1], vec![intake(2, 100)]),
        (&[4, 1], vec![intake(2, 100)]),
        (&[2], vec![intake(1, 100)]),
        (&[3], vec![working.clone()]),
        (&[3, 2], vec![intake(1, 100), working.clone()]),
        (&[3, 1], vec![intake(1, 100), working.clone()]),
        (&[], Vec::new()),
        (&[1], vec![intake(1, 100)]),
        (&[3], vec![intake(1, 100), working]),
    ];
    for ((filter, met), (cards, counts)) in filters.iter().zip(met).zip(expected) {
        let cards: Vec<CardId> = cards.iter().map(|n| card(*n)).collect();
        assert_eq!(met, (cards, counts), "{filter:?}");
    }
}

/// A list that is read a page at a time while cards are written tells each card once at the most, and each that stood in it from the first page to the last once: the cards that one unit created, which share its time, and one that moves between two pages, among them.
///
/// Scenario: a policy keeps the board `main`, and one unit creates the cards 1 to 5 on it, at the second 100. Its reader reads the list in pages of two. After the first page, at 200, the card 6 is created, the card 1 moves into the column where work is done, and the card 2, which no page told yet, is closed.
///
/// Expected behavior:
/// - the pages are of the cards 5 and 4, 3 and 1, and of none;
/// - the card 1 is told in the column that it moved to;
/// - the counts are, beside the first page, of the five cards in intake since 100, and beside the others, of the four there, the card 6 among them, and of the one that moved, since 200.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_list_read_while_cards_are_written_tells_none_twice<S: Stores>(stores: &S) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main"])).await;
    let others = (ANOTHER, ANOTHER);
    let five: Vec<Line> = (1..=5).map(|n| made(n, "main", others, |_| {})).collect();
    at(stores, 100, "main", &five).await;
    let (reads, every) = (reader([&["main"], &[], &[]]), CardFilter::default());

    let first = listed(&store, &reads, &every, None, 2).await;
    let between = [
        made(6, "main", others, |_| {}),
        moved(1, Role::Working),
        closed(2),
    ];
    at(stores, 200, "main", &between).await;
    let after = |page: &ListedCards| page.cards.last().map(|card| card.listed.created);
    let second = listed(&store, &reads, &every, after(&first), 2).await;
    let third = listed(&store, &reads, &every, after(&second), 2).await;

    let pages = [&first, &second, &third].map(ids);
    assert_eq!(
        pages,
        [
            [5, 4].map(card).to_vec(),
            [3, 1].map(card).to_vec(),
            Vec::new()
        ]
    );
    let role = second.cards.last().map(|card| card.listed.role.clone());
    assert_eq!(role, Some(Role::Working.into()));
    let later = vec![count(Role::Intake, 4, 100), count(Role::Working, 1, 200)];
    assert_eq!(first.counts, [count(Role::Intake, 5, 100)]);
    assert_eq!((second.counts, third.counts), (later.clone(), later));
}

/// A list tells of a card what its lines fold into, whatever text they hold: a title and a type that hold a null character, a role and a holder that only a newer program knows, and its tags in the order of their ids.
///
/// Scenario: a policy keeps the board `main`. The card 1 is created on it at the second 100 and a microsecond, with a title of `a`, a null character and `b`, a type of a null character and `x`, a role and a holder that this program does not know, and an engineer, and is tagged `ui` and `flaky`. It is listed, and then listed by its type.
///
/// Expected behavior:
/// - each list holds the card, at its revision 3, with each of these whole, created by the log's first line, in its column since the second 100 and a microsecond;
/// - its count is of the role that this program does not know.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_list_tells_what_a_cards_lines_fold_into_whatever_text_they_hold<S: Stores>(
    stores: &S,
) {
    let store = stores.store();
    kept_policy(&store, &policy(&["main"])).await;
    let written_at: Time = instant(100, 1);
    let odd = sure("\u{0}x".parse(), "a card's type");
    let newer = |value: serde_json::Value| value;
    let role = Open::Unknown(newer("reviewing".into()));
    let holder = Open::Unknown(newer(
        [("who", "robot"), ("name", "\u{0}")].into_iter().collect(),
    ));
    let expected = Listed {
        created: sure(Seq::new(1).ok_or("zero"), "a line's number"),
        title: "a\u{0}b".to_owned(),
        card_type: Some(odd),
        role,
        since: written_at,
        holder,
        owner: READER,
        reporter: ANOTHER,
        engineer: Some(READER),
        tags: vec![tag("flaky"), tag("ui")],
    };
    let lines = [
        made(1, "main", (ANOTHER, READER), |made| {
            made.title.clone_from(&expected.title);
            made.r#type.clone_from(&expected.card_type);
            made.role = expected.role.clone();
            made.holder = expected.holder.clone();
            made.engineer = expected.engineer;
        }),
        tagged(card(1), "ui"),
        tagged(card(1), "flaky"),
    ];
    written(
        &stores.fixed(written_at),
        Some(&board("main")),
        &[card(1)],
        &lines,
    )
    .await;

    let reads = reader([&["main"], &[], &[]]);
    let by_type = CardFilter {
        r#type: expected.card_type.clone(),
        ..CardFilter::default()
    };
    let mut pages = Vec::new();
    for filter in [CardFilter::default(), by_type] {
        pages.push(listed(&store, &reads, &filter, None, 100).await);
    }

    let [number, revision] = [1, 3].map(std::num::NonZeroU32::new);
    let page = ListedCards {
        counts: vec![Counted {
            role: expected.role.clone(),
            cards: 1,
            oldest: written_at,
        }],
        cards: vec![KeptCard {
            id: card(1),
            board: board("main"),
            number: sure(number.ok_or("zero"), "a card's number"),
            revision: sure(revision.ok_or("zero"), "a card's revision"),
            listed: expected,
        }],
    };
    assert_eq!(pages, [page.clone(), page]);
}
