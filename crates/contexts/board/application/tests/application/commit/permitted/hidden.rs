// SPDX-License-Identifier: Apache-2.0
//! A card and a board that are hidden from whoever sends a command are answered as ones that are not there, whatever they hold; and whom an ask is put to answers it all the same.

use std::num::NonZeroU32;

use firstorder_board_application::{Sender, card_addressed};
use serde_json::json;
use wire::Code;
use wire::access::{Caller, Connector, Kind, Role};
use wire::board::{AskId, Command, Create};

use super::{Door, answer, ask, command, edit, guest, reporter, turn, written};
use crate::commit::code;
use crate::given::{
    ORGANISATION, asked, board, caller, card, comment, create, kept, person, sent, untaken,
};
use crate::twisted::{Twist, Twisted};

/// Returns a create of the card numbered `n` on the board `on`, which its creator does not take.
fn untaken_on(n: u8, on: &str) -> Command {
    Command::Create(Create {
        board: Some(board(on)),
        ..asked(n)
    })
}

/// A card that is hidden from its caller is answered in every word as one that is not there, whatever is sent to it, and whatever revision of it is expected.
///
/// Scenario: an engineer creates the card 1; a guest, who did not report it, comments on it, edits it, says that an ask of it reached them, and comments on it expecting the revision 9, which it is not at; and sends the same four to the card 2, which nobody created.
///
/// Expected behavior:
/// - each is refused `no_card`, and what is said of the card 1 is what is said of the card 2.
#[tokio::test]
async fn a_hidden_card_is_answered_as_one_that_is_not_there() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let shown = command(
        "confirm-shown",
        &json!({ "ask": AskId::numbered(1), "where": "slack" }),
    );
    let ninth = NonZeroU32::new(9);
    let mut met = Vec::new();
    for (at, (command, expect)) in [
        (comment(1, "Me too."), None),
        (edit(), None),
        (shown, None),
        (comment(2, "Me too."), ninth),
    ]
    .into_iter()
    .enumerate()
    {
        let mut said = Vec::new();
        for n in [1, 2] {
            let key = format!("{n}-{at}");
            let answer = door
                .commits(&guest(), card(n), &command, &key, expect)
                .await;
            said.push(written(answer));
        }
        met.push(said);
    }
    empty.remove().await.unwrap();

    for said in met {
        assert_eq!(said[0]["code"], "no_card", "{said:?}");
        assert_eq!(said[0], said[1]);
    }
}

/// A turn's create on a board that its own card is not on is answered in the words of a board that the policy does not state, and one on its card's board commits.
///
/// Scenario: the policy states the boards `main` and `side`; an engineer creates the card 1 on `main`; an investigation's turn on it creates the card 2 on `side`, the card 3 on `none`, which the policy does not state, and the card 4 on `main`.
///
/// Expected behavior:
/// - the first two are refused `bad_ref`, by one sentence but for the board's id;
/// - the third commits.
#[tokio::test]
async fn a_board_that_is_hidden_is_answered_as_one_that_the_policy_does_not_state() {
    let empty = kept(&["main", "side"]).await;
    let door = Door::on(empty.store(), &["main", "side"]);
    door.commits(&caller(), card(1), &untaken_on(1, "main"), "create-1", None)
        .await
        .unwrap();
    let investigation = Caller::Turn(turn(Kind::Investigate, 1));

    let mut met = Vec::new();
    for (n, on) in [(2, "side"), (3, "none"), (4, "main")] {
        let (made, key) = (untaken_on(n, on), format!("on-{on}"));
        met.push(
            door.commits(&investigation, card(n), &made, &key, None)
                .await,
        );
    }
    empty.remove().await.unwrap();

    let said: Vec<_> = met
        .iter()
        .map(|answer| answer.as_ref().err().map(ToString::to_string))
        .collect();
    assert_eq!(
        said,
        [
            Some("The policy states no board `side`.".to_owned()),
            Some("The policy states no board `none`.".to_owned()),
            None,
        ]
    );
    assert_eq!(code(&met[0]), Some(Code::BadRef));
}

/// A card that holds a line that a newer program wrote is told of to whoever reads the cards of every board, and to the turn that works on it; to anyone else it is as a card that is not there, since it says neither its board nor who reported it.
///
/// Scenario: a guest creates the card 1, and so reported it; through a store whose lock of a card reads a newer program's line, the card is commented on by an engineer, a reporter, the turn on it, a turn on the card 2 and the guest; and the guest comments on the card 9, which nobody created, through the store itself.
///
/// Expected behavior:
/// - the first three are refused `newer_card`;
/// - the other turn and the guest are refused `no_card`, in the words that the guest is told of the card 9.
#[tokio::test]
async fn a_newer_programs_card_is_told_of_only_to_whoever_may_see_it() {
    let empty = kept(&["main"]).await;
    let plain = Door::on(empty.store(), &["main"]);
    plain
        .commits(&guest(), card(1), &untaken(1), "create-1", None)
        .await
        .unwrap();
    let nobodys = plain
        .commits(&guest(), card(9), &comment(1, "Seen."), "nobodys", None)
        .await;
    let newer = Door::on(Twisted::new(empty.store(), Twist::Newer), &["main"]);

    let mut told = Vec::new();
    for (key, caller) in [
        ("engineer", caller()),
        ("reporter", reporter()),
        ("its-turn", Caller::Turn(turn(Kind::Build, 1))),
        ("another-turn", Caller::Turn(turn(Kind::Build, 2))),
        ("guest", guest()),
    ] {
        let words = comment(1, "Seen.");
        told.push(written(
            newer.commits(&caller, card(1), &words, key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    let codes: Vec<_> = told.iter().map(|refusal| refusal["code"].clone()).collect();
    assert_eq!(
        codes,
        [
            "newer_card",
            "newer_card",
            "newer_card",
            "no_card",
            "no_card"
        ]
    );
    let nobodys = written(nobodys);
    assert_eq!(told[3..], [nobodys.clone(), nobodys]);
}

/// A card that holds a line that a newer program wrote, named by its key for a command, is told of to whoever reads the cards of every board, and to anyone else is a key that no card has.
///
/// Scenario: an engineer creates the card 1, whose key is `PA-1`; through a store whose read of a card by its number reads a newer program's line, `PA-1` is addressed by the engineer and by a guest.
///
/// Expected behavior:
/// - the engineer is refused `newer_card`;
/// - the guest is refused `no_card`, in the words of a key that no card has.
#[tokio::test]
async fn a_newer_programs_card_named_by_its_key_is_told_of_only_to_whoever_may_see_it() {
    let empty = kept(&["main"]).await;
    sent(&empty.store(), card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let newer = Door::on(Twisted::new(empty.store(), Twist::Newer), &["main"]);
    let organisation = ORGANISATION.parse().unwrap();

    let mut told = Vec::new();
    for caller in [caller(), guest()] {
        let sender = Sender {
            organisation: &organisation,
            caller: &caller,
        };
        let addressed =
            card_addressed(&newer.store, &newer.access, &newer.judging, &sender, "PA-1").await;
        told.push(addressed.unwrap_err());
    }
    empty.remove().await.unwrap();

    assert_eq!(told[0].code(), Code::NewerCard);
    assert_eq!(told[1].code(), Code::NoCard);
    assert_eq!(told[1].to_string(), "No card is named `PA-1`.");
}

/// Whoever an ask is put to answers it, though the card is hidden from them, and does nothing else there; and only a connector says that an ask reached its addressee.
///
/// Scenario: an engineer creates the card 1, and puts one ask to everyone on it and another to its engineer; a guest, who did not report the card, answers the second, comments, and answers the first; then the engineer says that the second reached its addressee, and a connector says it for them.
///
/// Expected behavior:
/// - the guest is refused `no_card` twice, and their answer to the first ask commits;
/// - the engineer is refused `not_yours`, and the connector's word commits.
#[tokio::test]
async fn the_door_of_what_was_shown_takes_a_connector_alone() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let opened = [
        untaken(1),
        ask(1, "question", "everyone"),
        ask(2, "question", "engineer"),
    ];
    let put = door.each(&caller(), "opened", &opened).await;
    let connector = Caller::Connector {
        connector: Connector::Slack,
        actor: person(),
        role: Role::Engineer,
    };
    let shown = [command(
        "confirm-shown",
        &json!({ "ask": AskId::numbered(2), "where": "slack" }),
    )];

    let guests = door
        .each(
            &guest(),
            "guest",
            &[answer(2), comment(1, "Me too."), answer(1)],
        )
        .await;
    let engineers = door.each(&caller(), "engineer", &shown).await;
    let connectors = door.each(&connector, "connector", &shown).await;
    empty.remove().await.unwrap();

    assert_eq!(put, [None, None, None]);
    assert_eq!(guests, [Some(Code::NoCard), Some(Code::NoCard), None]);
    assert_eq!(engineers, [Some(Code::NotYours)]);
    assert_eq!(connectors, [None]);
}
