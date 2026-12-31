// SPDX-License-Identifier: Apache-2.0
//! The feed's pages over an unread line, one whose text was spoilt in the store: they go on past it, say its number, its card and its kind alone, to whoever reads its board or to the administrators, and show no private word of its card, which does not fold. A card that the database failed to read is no such card, and fails the page.

use std::num::NonZeroU16;
use std::slice::from_ref;

use board_infrastructure::testing::Empty;
use board_ports::suite::{ByHand, Stores as _, created_on};
use serde_json::json;
use wire::Code;
use wire::access::{At, Role};

use super::closed::MEMBER;
use super::{BOARDS, OTHER, WRITER, listing, log, note, on_page, read, told, words};
use crate::given::{self, Granted, board, card, first_owner, kept};

/// A word that stands in the store in a spoilt line alone.
const PLANTED: &str = "swordfish";

/// Has the server cancel each read of a card's row by the store, as it cancels a statement that someone ends by hand: the store then reads no card, and reads the log as before.
const CANCEL: &str = "CREATE FUNCTION cancelled() RETURNS boolean LANGUAGE plpgsql AS $$ BEGIN
        RAISE query_canceled;
    END $$;
    CREATE POLICY cancelled ON cards AS RESTRICTIVE FOR SELECT USING (cancelled())";

/// Has the server cancel no read from now on.
const GO_ON: &str = "DROP POLICY cancelled ON cards";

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

/// Who is told of an unread line is who reads its card's board, as the check judges it where the policy closes it, or the administrators where the line is on no card, and no member beside them.
///
/// Scenario: the policy closes `main`. The card 1 is created there with a note, whose text is spoilt by hand; and the line of a note on no card is written by hand, with no text of its kind. A member who holds nothing on `main`, an engineer whom the policy lists, and the policy's first owner each read the feed whole, and of the card 1, and of the card 9, which there is none of.
///
/// Expected behavior:
/// - the member's three pages are alike in every word: an end, after the log's third line;
/// - the engineer is told the card's two lines, the note's by its number, its card and its kind, in the whole log and of the card, and not the line on no card;
/// - the first owner is told those two and, in the whole log, the line on no card, by its number and its kind;
/// - each is answered of the card 9 as the member is.
#[tokio::test]
async fn an_unread_line_is_told_to_whoever_reads_its_board_or_to_the_administrators() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &[note("noted")]).await;
    let mut lines = log(&store).await;
    spoilt(&empty, 2).await;
    let row = ByHand::Line {
        card: None,
        kind: "note.added".to_owned(),
        v: NonZeroU16::MIN,
    };
    empty.write_by_hand(row).await;
    let granted = Granted::default();
    granted.give(MEMBER, "member", At::Organisation);
    let mut judging = listing(&[WRITER]);
    judging.boards[0].open = false;

    let mut pages = Vec::new();
    for (reader, role) in [
        (MEMBER, Role::Reporter),
        (WRITER, Role::Engineer),
        (first_owner(), Role::Owner),
    ] {
        let (by, caller) = ((&granted, &judging), on_page(reader, role));
        for of in [None, Some(card(1)), Some(card(9))] {
            pages.push(read(&store, by, &caller, None, of).await);
        }
    }
    empty.remove().await.unwrap();

    lines[1] = json!({"item": {"seq": 2, "card": card(1), "kind": "note.added"}});
    lines.push(json!({"item": {"seq": 3, "kind": "note.added"}}));
    let end = json!({"end": {"why": "closed", "after": 3}});
    let expected = |held: usize| Ok([&lines[..held], from_ref(&end)].concat());
    assert_eq!(pages, [0, 0, 0, 2, 2, 0, 3, 2, 0].map(expected));
}

/// A page whose read of a card fails in the database, as by a statement that was cancelled, is refused, and gives no line without its words: whoever reads the feed goes on from a page's end, and would not read them again.
///
/// Scenario: the card 1 is created on `main` with comments and asks, some of them private. Their writer, listed as an engineer, reads the feed while the server cancels each read of a card's row, and again once it cancels none.
///
/// Expected behavior:
/// - the first page is refused `bug`, for a store that is corrupt, with nothing of what the database said;
/// - the second holds every line whole.
#[tokio::test]
async fn a_page_whose_read_of_a_card_is_cancelled_is_refused() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &words()).await;
    let mut lines = log(&store).await;
    let (granted, judging) = (Granted::default(), listing(&[WRITER]));
    let by = (&granted, &judging);
    let writer = on_page(WRITER, Role::Engineer);

    empty.kept(CANCEL).await.unwrap();
    let cancelled = read(&store, by, &writer, None, None).await;
    empty.kept(GO_ON).await.unwrap();
    let again = read(&store, by, &writer, None, None).await;
    empty.remove().await.unwrap();

    let refused = cancelled.unwrap_err();
    assert_eq!(refused.code(), Code::Bug, "{refused:?}");
    assert_eq!(refused.reason(), Some("board_corrupt"));
    assert!(!format!("{refused:?}").contains("57014"), "{refused:?}");
    lines.push(json!({"end": {"why": "closed", "after": 8}}));
    assert_eq!(again, Ok(lines));
}
