// SPDX-License-Identifier: Apache-2.0
//! The feed's pages over an unread line, one whose text was spoilt in the store: they go on past it, say its number, its card and its kind alone, and show no private word of its card, which does not fold.

use std::slice::from_ref;

use board_infrastructure::testing::Empty;
use board_ports::suite::{ByHand, Stores as _, created_on};
use serde_json::json;
use wire::Code;
use wire::access::Role;

use super::{BOARDS, OTHER, WRITER, listing, log, note, on_page, read, told, words};
use crate::given::{self, Granted, board, card, first_owner, kept};

/// A word that stands in the store in a spoilt line alone.
const PLANTED: &str = "swordfish";

/// Spoils the text of the line `seq` in the store, by hand: it is JSON still, and no payload of any kind here, and holds [`PLANTED`].
async fn spoilt(empty: &Empty, seq: u64) {
    let text = json!({ "text": [PLANTED] }).to_string();
    empty.write_by_hand(ByHand::Payload(seq, text)).await;
}

/// A page goes on past a line that does not read, of the whole log and of its card alone: the lines on both sides of it stand whole, and it is told by its number, its card and its kind alone, to whoever reads its board and to nobody else. No word of it is in a page, nor in the refusal of its card's view.
///
/// Scenario: the card 1 is created on `main` with three notes, and the card 2 beside it with none; the text of the second note, the log's third line, is spoilt by hand, and holds a word that stands nowhere else. An engineer of every board reads the feed whole, and of the card 1 alone, and views the card 1; a guest who is granted nothing reads the feed whole.
///
/// Expected behavior:
/// - the engineer's two pages hold the five lines, and the card's four, each whole but the third, which holds its number, its card and its kind; each ends for `closed`, after the log's last line;
/// - the guest reads no line;
/// - the view is refused `bug`, and neither that refusal nor a page holds the word.
#[tokio::test]
async fn a_page_goes_on_past_a_line_that_does_not_read() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    let main = board("main");
    let notes = ["one", "two", "three"].map(note);
    created_on(&store, &main, card(1), 1, &notes).await;
    created_on(&store, &main, card(2), 2, &[]).await;
    let mut lines = log(&store).await;
    spoilt(&empty, 3).await;
    let (granted, judging) = (Granted::default(), listing(&[WRITER]));
    let by = (&granted, &judging);
    let engineer = on_page(WRITER, Role::Engineer);
    let guest = on_page(OTHER, Role::Guest);

    let whole = read(&store, by, &engineer, None, None).await;
    let of_card = read(&store, by, &engineer, None, Some(card(1))).await;
    let guests = read(&store, by, &guest, None, None).await.unwrap();
    let view = given::viewed(&store, by, &card(1).to_string(), &engineer).await;
    empty.remove().await.unwrap();

    let answers = format!("{view:?} {whole:?} {of_card:?}");
    assert!(!answers.contains(PLANTED), "{answers}");
    let end = json!({"end": {"why": "closed", "after": 5}});
    lines[2] = json!({"item": {"seq": 3, "card": card(1), "kind": "note.added"}});
    let expected = |held: usize| Ok([&lines[..held], from_ref(&end)].concat());
    assert_eq!([&whole, &of_card], [&expected(5), &expected(4)]);
    assert_eq!(told(&guests), (vec![], "closed"));
    let refused = view.unwrap_err();
    assert_eq!(refused.code(), Code::Bug, "{refused:?}");
}

/// Where a card holds a line that does not read, the card does not fold, so nobody can say who reads its private words: a page leaves them out for every reader, whoever they are, and goes on.
///
/// Scenario: the card 1 is created on `main` with a comment for everyone, one for its reporter alone, written again, and two asks of its engineer alone, one answered and one withdrawn, and then a note; the note's text is spoilt by hand. The card 2 is created beside it with the same comments and asks, and no note. The writer of them all, listed as a reporter, and the policy's first owner, who holds every permission, each read the feed whole.
///
/// Expected behavior:
/// - each is told the six lines of the card 1 that may hold private words as the log holds them but for their payload, and not whom they are for;
/// - each is told every other line whole, the comment for everyone and those of the card 2 among them, but the spoilt one, which holds its number, its card and its kind.
#[tokio::test]
async fn private_words_are_left_out_where_the_card_does_not_fold() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    let main = board("main");
    let mut events = words();
    created_on(&store, &main, card(2), 1, &events).await;
    events.push(note("noted"));
    created_on(&store, &main, card(1), 2, &events).await;
    let mut expected = log(&store).await;
    spoilt(&empty, 17).await;
    let (granted, mut judging) = (Granted::default(), listing(&[]));
    judging.listed.extend([(WRITER, Role::Reporter)]);

    let mut pages = Vec::new();
    for (reader, role) in [(WRITER, Role::Reporter), (first_owner(), Role::Owner)] {
        let (by, caller) = ((&granted, &judging), on_page(reader, role));
        pages.push(read(&store, by, &caller, None, None).await);
    }
    empty.remove().await.unwrap();

    // The card 2's lines are 1 to 8, and the card 1's 9 to 17: its creation, its open comment, six that may be private, and the note.
    for line in &mut expected[10..16] {
        line["item"].as_object_mut().unwrap().remove("payload");
    }
    expected[16] = json!({"item": {"seq": 17, "card": card(1), "kind": "note.added"}});
    expected.push(json!({"end": {"why": "closed", "after": 17}}));
    assert_eq!(pages, [Ok(expected.clone()), Ok(expected)]);
}
