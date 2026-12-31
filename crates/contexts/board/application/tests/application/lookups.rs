// SPDX-License-Identifier: Apache-2.0
//! What a door or a context above finds outside any unit: a card by its key, the cards linked to an address, the organisations whose logs moved, and in `chain` the first line where a log's chain is broken.

mod chain;

use board_ports::suite::Stores;
use firstorder_board_application::{Read, card, heads, linked};
use wire::Code;
use wire::access::OrganisationId;
use wire::board::{CardId, CardKey, Command, Link, LinkId, LinkKind, Seq, Target, Unlink};

use crate::commit::code;
use crate::given::{self, create, judging, kept, sent};

/// A card is found by its key: its board by the key's prefix under the policy, then the board's card of the key's number; none where either is missing.
///
/// Scenario: on a store whose policy states the boards `main`, of the prefix `PA`, and `side`, of `PB`, the cards 1 and 2 are created on `main` and the card 3 on `side`; then the keys `PA-1`, `PA-2`, `PB-1`, `PA-3` and `PC-1` are looked up.
///
/// Expected behavior:
/// - `PA-1`, `PA-2` and `PB-1` find the cards 1, 2 and 3;
/// - `PA-3`, a number that `main` gave no card, and `PC-1`, a prefix of no board, find none.
#[tokio::test]
async fn a_card_is_found_by_its_key() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let both = judging(&["main", "side"]);
    for (n, board) in [(1, "main"), (2, "main"), (3, "side")] {
        let made = create(n, Some(board));
        given::commit(
            &store,
            &both,
            given::card(n),
            &made,
            &given::caller(),
            &given::key(&format!("create-{n}")),
            None,
        )
        .await
        .unwrap();
    }

    let mut found = Vec::new();
    for text in ["PA-1", "PA-2", "PB-1", "PA-3", "PC-1"] {
        let key: CardKey = text.parse().unwrap();
        found.push(id(card(&store, &both, &key).await.unwrap()));
    }
    empty.remove().await.unwrap();

    let ids = [1, 2, 3].map(|n| Some(given::card(n)));
    assert_eq!(found, [ids[0], ids[1], ids[2], None, None]);
}

/// Returns the id of the card that `read` folded, none where it is no card.
fn id(read: Option<Read>) -> Option<CardId> {
    match read {
        Some(Read::Card(card)) => Some(card.id),
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    }
}

/// The cards linked to an address are found, each once: a card may link one address under two links, and no link is made twice under one id.
///
/// Scenario: on a store whose policy states the board `main`, the cards 1, 2 and 3 are created. The card 2 is linked to the address `a`; the card 1 is linked to `a` twice, under two links, and then given the first of those links' ids again, to `b`; the card 3 is linked to `a`, and that link is removed. The cards linked to `a` and to `b` are found.
///
/// Expected behavior:
/// - the card 1's second link to `a` is committed, and its link of an id that it holds already is refused `duplicate`;
/// - `a` finds the cards 1 and 2, the card 1 once, and the card 1 first;
/// - `b` finds none, since the refused link was kept nowhere.
#[tokio::test]
async fn the_cards_linked_to_an_address_are_found_each_once() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    for n in 1..=3 {
        sent(
            &store,
            given::card(n),
            &create(n, Some("main")),
            &format!("create-{n}"),
        )
        .await
        .unwrap();
    }

    let mut answers = Vec::new();
    for (n, link, address) in [
        (2, 1, "a"),
        (1, 2, "a"),
        (1, 3, "a"),
        (1, 2, "b"),
        (3, 4, "a"),
    ] {
        let command = link_to(link, address);
        let text = format!("link-{n}-{link}-{address}");
        answers.push(sent(&store, given::card(n), &command, &text).await);
    }
    let removed = sent(&store, given::card(3), &unlink(4), "unlink-3-4").await;
    let found = (linked(&store, "a").await, linked(&store, "b").await);
    empty.remove().await.unwrap();

    let codes: Vec<_> = answers.iter().map(code).collect();
    assert_eq!(codes, [None, None, None, Some(Code::Duplicate), None]);
    assert_eq!(code(&removed), None);
    assert_eq!(
        found,
        (Ok(vec![given::card(1), given::card(2)]), Ok(Vec::new()))
    );
}

/// The head of an organisation's log is answered with no organisation named, so that a context above finds the logs that moved in one read of them all.
///
/// Scenario: on a store whose policy states the board `main`, the heads are read; then the card 1 is created, and they are read again.
///
/// Expected behavior:
/// - before the card, the store's organisation, `test`, is not among them;
/// - after it, `test`'s head is the card's first line, 1.
#[tokio::test]
async fn the_head_of_an_organisations_log_is_answered_with_none_named() {
    let empty = kept(&["main"]).await;
    let cell = empty.cell();
    let before = heads(&cell).await.unwrap();
    sent(
        &empty.store(),
        given::card(1),
        &create(1, Some("main")),
        "create-1",
    )
    .await
    .unwrap();
    let after = heads(&cell).await.unwrap();
    empty.remove().await.unwrap();

    let test: OrganisationId = "test".parse().unwrap();
    assert!(before.iter().all(|(id, _)| *id != test), "{before:?}");
    assert!(after.contains(&(test, Seq::new(1))), "{after:?}");
}

/// Returns the command that links a card to `address`, by the link numbered `n`, of the kind `related`.
fn link_to(n: u8, address: &str) -> Command {
    Command::Link(Link {
        link: link_id(n),
        kind: LinkKind::try_from("related".to_owned()).unwrap(),
        target: Target::Address(address.to_owned()),
    })
}

/// Returns the command that removes the link numbered `n` from a card.
fn unlink(n: u8) -> Command {
    Command::Unlink(Unlink {
        link: link_id(n),
        reason: "It points elsewhere now.".to_owned(),
    })
}

/// Returns the link's id numbered `n`.
fn link_id(n: u8) -> LinkId {
    LinkId::numbered(n.into())
}
