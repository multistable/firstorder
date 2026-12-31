// SPDX-License-Identifier: Apache-2.0
//! The list of the asks that wait, over lines that this program does not read: the page that would hold such an ask is refused, any other is answered and counts it, and nobody is told of such a line on a card that is hidden from them.

use std::num::NonZeroU16;

use board_ports::suite::{ByHand, Stores as _};
use firstorder_board_application::AsksAsked;
use serde_json::{Value, json};
use wire::Code;
use wire::access::At;
use wire::board::{Addressee, AskPut, Seq};

use super::super::listed::{Boards, READER, made, reader, standing, written};
use super::{THEIRS, ask, by_lines, listed, on, put};
use crate::commit::code;
use crate::given::{Granted, board, card, judging, kept};

/// An ask that waits for the caller and whose line this program does not read is not passed over in silence: the page that would hold it is refused, as a read of its card is; and a page that would not is answered, and counts it.
///
/// Scenario: the caller reported the card 1 on `main`, with an ask for its reporter, and the card 2, on which a line written by hand stands for an ask of another shape, that a newer program put for its reporter too, as the card's row says. They list what waits for them, what comes after that line, and what waits on the card 1. Then the payload of the card 1's ask is spoilt by hand, and they list what waits on it again.
///
/// Expected behavior:
/// - what waits for them is refused `newer_card`, naming the card 2 by its key;
/// - what comes after that line is answered: none, of two;
/// - what waits on the card 1 is answered, its one ask, and once that is spoilt it is refused `bug`.
#[tokio::test]
async fn an_ask_that_this_program_does_not_read_refuses_the_page_that_would_hold_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", ask(1, Addressee::Reporter)),
        made(2, "main", |made| made.reporter = READER),
    ];
    written(&store, "main", &lines).await;
    let newer = ByHand::Line {
        card: Some(card(2)),
        kind: "ask.put".to_owned(),
        v: NonZeroU16::new(2).unwrap(),
    };
    empty.write_by_hand(newer).await;
    let waits = "UPDATE cards SET asks = '[{\"line\":4,\"for\":[\"00000000-0000-0000-0000-00000000e021\"]}]' WHERE number = 2";
    empty.kept(waits).await.unwrap();

    let by = (&Granted::default(), &judging(&["main"]));
    let past = AsksAsked {
        after: Seq::new(4),
        ..THEIRS
    };
    let both = listed(&store, by, &reader(), &THEIRS).await;
    let mut answered = Vec::new();
    for asked in [past, on(card(1))] {
        let page = by_lines(&listed(&store, by, &reader(), &asked).await.unwrap());
        answered.push((page["items"].clone(), page["total"].clone()));
    }
    empty
        .write_by_hand(ByHand::Payload(2, "{}".to_owned()))
        .await;
    let spoilt = listed(&store, by, &reader(), &on(card(1))).await;
    empty.remove().await.unwrap();

    let both = both.unwrap_err();
    assert_eq!(both.code(), Code::NewerCard, "{both}");
    assert!(both.to_string().contains("`PA-2`"), "{both}");
    assert_eq!(answered, [(json!([]), json!(2)), (json!([2]), json!(1))]);
    assert_eq!(code(&spoilt), Some(Code::Bug));
}

/// A card that is hidden from the caller is answered as one that is not there, whatever its lines hold: that a line of it does not read is said to nobody who may not read the card.
///
/// Scenario: the caller, who is given a role on `side` alone, reported the cards 1 and 2 on `main`, each with an ask for its reporter, the card 2's private. By hand the ask of the card 1 is spoilt, and so is the line that created the card 2. While `main` is closed, and then while it is open, they list what waits for them, what waits on each card, and what waits on a card that is not there.
///
/// Expected behavior:
/// - while it is closed, each of the four is the same page: none, of none, on no board, as the log stood at its line 4;
/// - while it is open, what waits for them and what waits on the card 1 are refused `bug`;
/// - and the card 2's ask is listed without its question, since nobody can say who reads the private words of a card that does not fold.
#[tokio::test]
async fn a_hidden_card_whose_line_does_not_read_is_answered_as_one_that_is_not_there() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let private = AskPut {
        private: true,
        ..ask(2, Addressee::Reporter)
    };
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", ask(1, Addressee::Reporter)),
        made(2, "main", |made| made.reporter = READER),
        put(2, "main", private),
    ];
    written(&store, "main", &lines).await;
    for spoilt in [2, 3] {
        let spoilt = ByHand::Payload(spoilt, "{}".to_owned());
        empty.write_by_hand(spoilt).await;
    }

    let access = Granted::default();
    access.give(READER, "viewer", At::Board(board("side")));
    let mut met = Vec::new();
    for boards in [Boards::Closed, Boards::Open] {
        let judging = standing(boards);
        for asked in [THEIRS, on(card(1)), on(card(2)), on(card(9))] {
            met.push(listed(&store, (&access, &judging), &reader(), &asked).await);
        }
    }
    empty.remove().await.unwrap();

    let none = json!({
        "items": [],
        "count": 0,
        "total": 0,
        "truncated": false,
        "guidance": "No ask that the caller may see waits among those that were asked for.",
        "boards": [],
        "place": 4,
    });
    let open = met.split_off(4);
    let closed: Vec<Value> = met.iter().map(|page| json!(page.as_ref().ok())).collect();
    assert_eq!(closed, vec![none.clone(); 4]);
    assert_eq!([code(&open[0]), code(&open[1])], [Some(Code::Bug); 2]);
    let second = json!(open[2].as_ref().ok());
    let told = &second["items"][0]["ask"];
    assert_eq!(
        (&told["line"], told.get("question")),
        (&json!(4), None),
        "{second}"
    );
    assert_eq!(json!(open[3].as_ref().ok()), none);
}
