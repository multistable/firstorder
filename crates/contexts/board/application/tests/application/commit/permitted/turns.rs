// SPDX-License-Identifier: Apache-2.0
//! What a turn is told: that another card is not its own, then that its attempt has ended, and only then what the check says of it, or of the person whose words it cites.

use serde_json::json;
use wire::Code;
use wire::access::{Caller, Kind, Turn};

use super::{Door, command, reporter, turn};
use crate::commit::code;
use crate::given::{caller, card, comment, comment_id, kept, sent, untaken};

/// A turn that cites a person's words for an acceptance is judged on what that person holds, and not on what its kind does: an engineer's words accept the card, a reporter's do not, and one that cites nobody is told that the act is a person's own.
///
/// Scenario: an engineer creates the card 1, in intake; the engineer and a reporter each comment on it; a live build's turn on the card accepts it citing nobody, citing the reporter's comment, and citing the engineer's.
///
/// Expected behavior:
/// - the first is refused `person_only`, and the second `not_permitted`;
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

    let met = door
        .each(
            &Caller::Turn(turn(Kind::Build, 1)),
            "turn",
            &[accepting(None), accepting(Some(2)), accepting(Some(1))],
        )
        .await;
    empty.remove().await.unwrap();

    assert_eq!((opened, said), (vec![None, None], vec![None]));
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
