// SPDX-License-Identifier: Apache-2.0
//! The list of the asks that wait, over lines that this program does not read: such an ask is an item of the page as any other, told by its card and by why it does not read, wherever it stands, and none of the others is held up by it; and nobody is told of such a line on a card that is hidden from them.

use std::num::NonZeroU16;

use board_ports::suite::{ByHand, Stores as _};
use firstorder_board_application::AsksAsked;
use serde_json::{Value, json};
use wire::access::At;
use wire::board::{Addressee, AskPut, Seq};

use super::super::listed::{Boards, READER, made, reader, standing, written};
use super::{THEIRS, ask, by_lines, listed, on, put};
use crate::given::{Granted, board, card, judging, kept};

/// A word that stands in the store in a spoilt line alone.
const PLANTED: &str = "swordfish";

/// Returns what is written by hand to spoil the text of the line `seq`: it is JSON still, and no ask, and holds [`PLANTED`].
fn spoilt(seq: u64) -> ByHand {
    ByHand::Payload(seq, json!({ "text": [PLANTED] }).to_string())
}

/// An ask whose line is spoilt stands in its own place in the page, the first, the middle or the last, and is counted; and every other ask of the page is told as if it read.
///
/// Scenario: the caller reported the card 1 on `main`, with three asks for its reporter, by the lines 2, 3 and 4. The text of each line in turn is spoilt by hand, with a word that stands nowhere else, and they list what waits for them; then that line is written back as it was.
///
/// Expected behavior:
/// - each page holds the three lines in their order, of three in all, on `main`, as one where each reads does;
/// - in the place of the spoilt one stands what is unreadable: its line, that it is spoilt, and the card as the other two tell it, and nothing else; the word is nowhere in the page;
/// - the other two are as they are where each reads.
#[tokio::test]
async fn an_ask_whose_line_is_spoilt_stands_in_its_own_place_in_the_page() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let asks = [1, 2, 3].map(|n| ask(n, Addressee::Reporter));
    let mut lines = vec![made(1, "main", |made| made.reporter = READER)];
    lines.extend(asks.iter().map(|ask| put(1, "main", ask.clone())));
    written(&store, "main", &lines).await;

    let by = (&Granted::default(), &judging(&["main"]));
    let whole = listed(&store, by, &reader(), &THEIRS).await.unwrap();
    let mut met = Vec::new();
    for (line, ask) in (2..).zip(&asks) {
        empty.write_by_hand(spoilt(line)).await;
        met.push(listed(&store, by, &reader(), &THEIRS).await.unwrap());
        let sound = serde_json::to_string(ask).unwrap();
        empty.write_by_hand(ByHand::Payload(line, sound)).await;
    }
    empty.remove().await.unwrap();

    assert_eq!(by_lines(&whole)["items"], json!([2, 3, 4]));
    let whole = json!(whole);
    let (first, card) = (&whole["items"][0], &whole["items"][0]["ask"]["card"]);
    assert_eq!(first["ask"]["ask"], json!(asks[0].ask));
    for (at, page) in met.iter().enumerate() {
        let mut expected = whole.clone();
        expected["items"][at] =
            json!({"unreadable": {"line": at + 2, "why": "spoilt", "card": card}});
        assert_eq!(json!(page), expected, "the line {}", at + 2);
    }
}

/// A page that ends before an ask whose line is spoilt is answered, and the next begins with it and goes on past it.
///
/// Scenario: the caller reported the card 1 on `main`, with three asks for its reporter, by the lines 2, 3 and 4, and the text of the line 3 is spoilt by hand. They list what waits for them one at a time, each page after the line that the one before it gave.
///
/// Expected behavior:
/// - the three pages hold the line 2, the line 3, which is unreadable, and the line 4, each of three in all;
/// - the first says that the next begins after the line 2, the second after the line 3, and the last says none.
#[tokio::test]
async fn a_page_that_ends_before_an_ask_whose_line_is_spoilt_is_answered_and_so_is_the_next() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut lines = vec![made(1, "main", |made| made.reporter = READER)];
    lines.extend((1..=3).map(|n| put(1, "main", ask(n, Addressee::Reporter))));
    written(&store, "main", &lines).await;
    empty.write_by_hand(spoilt(3)).await;

    let by = (&Granted::default(), &judging(&["main"]));
    let mut after = None;
    let mut met = Vec::new();
    for _ in 0..3 {
        let asked = AsksAsked {
            after,
            limit: Some(1),
            ..THEIRS
        };
        let page = listed(&store, by, &reader(), &asked).await.unwrap();
        let next = page.page.after().map(|after| after.parse().unwrap());
        after = next.and_then(Seq::new);
        let unreadable = json!(page)["items"][0].get("unreadable").is_some();
        let said = by_lines(&page);
        met.push((
            said["items"].clone(),
            unreadable,
            said["total"].clone(),
            next,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            (json!([2]), false, json!(3), Some(2)),
            (json!([3]), true, json!(3), Some(3)),
            (json!([4]), false, json!(3), None),
        ]
    );
}

/// An ask that a newer program put, in a shape that this one does not know, is told by its card and as a newer program's, beside the asks that this one reads.
///
/// Scenario: the caller reported the card 1 on `main`, with an ask for its reporter, and the card 2 on `side`, on which a line written by hand stands for an ask of another shape, that a newer program put for its reporter too, as the card's row says. They list what waits for them, and what waits on the card 2.
///
/// Expected behavior:
/// - what waits for them is the card 1's ask, and then what is unreadable: the line 4, that it is a newer program's, and the card 2 by its id, its key, its title, its board, its type and its revision; two in all, on `main` and `side`;
/// - what waits on the card 2 is that alone, one in all, on `side`.
#[tokio::test]
async fn an_ask_that_a_newer_program_put_is_told_by_its_card() {
    let boards = ["main", "side"];
    let empty = kept(&boards).await;
    let store = empty.store();
    let first = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", ask(1, Addressee::Reporter)),
    ];
    written(&store, "main", &first).await;
    let second = made(2, "side", |made| {
        made.reporter = READER;
        "Export\u{202e}".clone_into(&mut made.title);
    });
    written(&store, "side", &[second]).await;
    let newer = ByHand::Line {
        card: Some(card(2)),
        kind: "ask.put".to_owned(),
        v: NonZeroU16::new(2).unwrap(),
    };
    empty.write_by_hand(newer).await;
    let waits = "UPDATE cards SET asks = '[{\"line\":4,\"for\":[\"00000000-0000-0000-0000-00000000e021\"]}]' WHERE number = 2";
    empty.kept(waits).await.unwrap();

    let by = (&Granted::default(), &judging(&boards));
    let mut met = Vec::new();
    for asked in [THEIRS, on(card(2))] {
        let page = listed(&store, by, &reader(), &asked).await.unwrap();
        let said = by_lines(&page);
        let beside = [&said["items"], &said["total"], &said["boards"]].map(Clone::clone);
        let last = json!(page)["items"].as_array().unwrap().last().cloned();
        met.push((beside, last.unwrap()));
    }
    empty.remove().await.unwrap();

    let unreadable = json!({"unreadable": {
        "line": 4,
        "why": "newer",
        "card": {
            "id": "00000000-0000-0000-0000-000000000002",
            "key": "PB-2",
            "title": "Export\u{202e}",
            "title_hides": true,
            "board": "side",
            "type": "feature",
            "revision": 2,
        },
    }});
    assert_eq!(
        met,
        [
            (
                [json!([2, 4]), json!(2), json!(["main", "side"])],
                unreadable.clone()
            ),
            ([json!([4]), json!(1), json!(["side"])], unreadable),
        ]
    );
}

/// A card that is hidden from the caller is answered as one that is not there, whatever its lines hold: that a line of it does not read is said to nobody who may not read the card.
///
/// Scenario: the caller, who is given a role on `side` alone, reported the cards 1 and 2 on `main`, each with an ask for its reporter, the card 2's private. By hand the ask of the card 1 is spoilt, and so is the line that created the card 2. While `main` is closed, and then while it is open, they list what waits for them, what waits on each card, and what waits on a card that is not there.
///
/// Expected behavior:
/// - while it is closed, each of the four is the same page: none, of none, on no board, as the log stood at its line 4;
/// - while it is open, the card 1's ask is told as spoilt, among what waits for them and alone;
/// - and the card 2's is listed, there and alone, with whom it is for, and without its question and its kind, to its addressee too, since nobody can say who reads the private words of a card that does not fold.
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
    for line in [2, 3] {
        empty.write_by_hand(spoilt(line)).await;
    }

    let access = Granted::default();
    access.give(READER, "viewer", At::Board(board("side")));
    let mut met = Vec::new();
    for boards in [Boards::Closed, Boards::Open] {
        let judging = standing(boards);
        for asked in [THEIRS, on(card(1)), on(card(2)), on(card(9))] {
            let page = listed(&store, (&access, &judging), &reader(), &asked).await;
            met.push(json!(page.unwrap()));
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
    assert_eq!(met, vec![none.clone(); 4]);
    let theirs: &Vec<Value> = open[0]["items"].as_array().unwrap();
    let [first, second] = theirs.as_slice() else {
        panic!("two asks wait for them: {theirs:?}");
    };
    assert_eq!(first["unreadable"]["why"], "spoilt");
    let told = &second["ask"];
    assert_eq!(
        (&told["line"], &told["to"], &told["private"]),
        (&json!(4), &json!("reporter"), &json!(true))
    );
    assert_eq!((told.get("question"), told.get("kind")), (None, None));
    let alone = [&open[1], &open[2]].map(|page| &page["items"]);
    assert_eq!(alone, [&json!([first]), &json!([second])]);
    assert_eq!(open[3], none);
}
