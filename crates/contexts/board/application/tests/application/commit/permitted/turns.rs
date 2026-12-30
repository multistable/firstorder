// SPDX-License-Identifier: Apache-2.0
//! What a turn is told: that another card is not its own, then that its attempt has ended, and only then what the check says of it, or of the person whose words it cites.

use std::num::NonZeroU32;

use board_ports::suite::Stores as _;
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Turn};

use super::hidden::newer_line;
use super::{Door, command, reporter, turn, written};
use crate::commit::code;
use crate::given::{caller, card, comment, comment_id, kept, sent, untaken};

/// A turn that cites a person's words for an acceptance is judged on what that person holds, and not on what its kind does: an engineer's words accept the card, a reporter's do not, and one that cites nobody is told that the act is a person's own.
///
/// Scenario: an engineer creates the card 1, in intake; the engineer and a reporter each comment on it; a live build's turn on the card accepts it citing nobody, citing the reporter's comment, and citing the engineer's.
///
/// Expected behavior:
/// - the first is refused `person_only`, and the second `not_permitted`, for want of a grant or a relation of the person cited;
/// - the third commits.
#[tokio::test]
async fn a_turn_that_cites_is_judged_on_what_the_person_holds() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let opened = door
        .each(&caller(), "opened", &[untaken(1), comment(1, "Go ahead.")])
        .await;
    let said = door
        .each(&reporter(), "said", &[comment(2, "Go ahead.")])
        .await;
    let accepting = |cites: Option<u8>| {
        let cites = cites.map(comment_id);
        command("accept", &json!({ "brief_revision": 1, "cites": cites }))
    };

    let build = Caller::Turn(turn(Kind::Build, 1));
    let met = door
        .each(
            &build,
            "turn",
            &[accepting(None), accepting(Some(2)), accepting(Some(1))],
        )
        .await;
    let second = door
        .commits(&build, card(1), &accepting(Some(2)), "turn-1", None)
        .await;
    empty.remove().await.unwrap();

    assert_eq!((opened, said), (vec![None, None], vec![None]));
    assert_eq!(
        written(second)["message"],
        "This caller may not do this: no grant or relation of the person whose words they cite gives `card.accept` here."
    );
    assert_eq!(
        met,
        [Some(Code::PersonOnly), Some(Code::NotPermitted), None]
    );
}

/// A turn whose attempt has ended is told of another card that it is not its own, before that the attempt has ended, and of its own card that it has ended.
///
/// Scenario: an engineer creates the cards 1 and 2; a turn on the card 2, whose attempt has ended, comments on each.
///
/// Expected behavior:
/// - on the card 1 it is refused `not_yours`, and on the card 2 `not_live`.
#[tokio::test]
async fn an_ended_turn_is_told_that_another_card_is_not_its_own_before_that_it_has_ended() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    for n in [1, 2] {
        sent(&door.store, card(n), &untaken(n), &format!("create-{n}"))
            .await
            .unwrap();
    }
    let ended = Caller::Turn(Turn {
        live: false,
        ..turn(Kind::Build, 2)
    });

    let mut met = Vec::new();
    for n in [1, 2] {
        let words = comment(n, "Done.");
        let key = format!("ended-{n}");
        met.push(code(
            &door.commits(&ended, card(n), &words, &key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NotYours), Some(Code::NotLive)]);
}

/// A turn whose kind creates no card is told so before that its attempt has ended, and one whose kind creates them that it has ended.
///
/// Scenario: an engineer creates the card 1; three turns on it each create the card 2: a build's whose attempt has ended, an investigation's whose attempt has ended, and a live build's.
///
/// Expected behavior:
/// - they are refused, in turn, `not_yours`, `not_live` and `not_permitted`.
#[tokio::test]
async fn an_ended_turns_create_is_refused_by_its_kind_before_that_it_has_ended() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let on_first = |kind, live| {
        Caller::Turn(Turn {
            live,
            ..turn(kind, 1)
        })
    };

    let mut met = Vec::new();
    for (key, caller) in [
        ("ended-build", on_first(Kind::Build, false)),
        ("ended-investigation", on_first(Kind::Investigate, false)),
        ("live-build", on_first(Kind::Build, true)),
    ] {
        met.push(code(
            &door.commits(&caller, card(2), &untaken(2), key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Some(Code::NotYours),
            Some(Code::NotLive),
            Some(Code::NotPermitted),
        ]
    );
}

/// A live turn is told that another card is not its own before that the card is at another revision than it expects.
///
/// Scenario: an engineer creates the cards 1 and 2; a live turn on the card 2 comments on each, expecting the revision 9, which neither is at.
///
/// Expected behavior:
/// - on the card 1 it is refused `not_yours`, and on the card 2 `stale`.
#[tokio::test]
async fn a_turn_is_told_that_another_card_is_not_its_own_before_its_revision() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    for n in [1, 2] {
        sent(&door.store, card(n), &untaken(n), &format!("create-{n}"))
            .await
            .unwrap();
    }
    let on_second = Caller::Turn(turn(Kind::Build, 2));

    let mut met = Vec::new();
    for n in [1, 2] {
        let words = comment(n, "Done.");
        let (key, ninth) = (format!("ninth-{n}"), NonZeroU32::new(9));
        met.push(code(
            &door.commits(&on_second, card(n), &words, &key, ninth).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NotYours), Some(Code::Stale)]);
}

/// A turn whose own card holds a line that a newer program wrote creates no card, and is told so before what its kind may do, since this program decides nothing on such a card.
///
/// Scenario: an engineer creates the card 1, on which a newer program then writes a line; an investigation's turn on it, whose kind creates cards, and a build's, whose kind creates none, each create the card 2, both live.
///
/// Expected behavior:
/// - each is refused `newer_card`.
#[tokio::test]
async fn a_turn_whose_own_card_holds_a_newer_programs_line_creates_no_card() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    empty.write_by_hand(newer_line(1)).await;

    let mut met = Vec::new();
    for (key, kind) in [("investigation", Kind::Investigate), ("build", Kind::Build)] {
        let caller = Caller::Turn(turn(kind, 1));
        met.push(code(
            &door.commits(&caller, card(2), &untaken(2), key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NewerCard), Some(Code::NewerCard)]);
}

/// A turn that cites a comment which was withdrawn is refused as the board refuses the citation, and not as an agent who does a person's act.
///
/// Scenario: an engineer creates the card 1, in intake, comments on it and withdraws the comment; a live build's turn on the card accepts it citing that comment.
///
/// Expected behavior:
/// - it is refused `not_on_card`.
#[tokio::test]
async fn a_turn_that_cites_a_withdrawn_comment_is_told_that_it_is_not_on_the_card() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let withdrawn = command("withdraw-comment", &json!({ "comment": comment_id(1) }));
    let opened = door
        .each(
            &caller(),
            "opened",
            &[untaken(1), comment(1, "Go ahead."), withdrawn],
        )
        .await;
    let citing = json!({ "brief_revision": 1, "cites": comment_id(1) });

    let met = door
        .each(
            &Caller::Turn(turn(Kind::Build, 1)),
            "turn",
            &[command("accept", &citing)],
        )
        .await;
    empty.remove().await.unwrap();

    assert_eq!(opened, [None, None, None]);
    assert_eq!(met, [Some(Code::NotOnCard)]);
}
