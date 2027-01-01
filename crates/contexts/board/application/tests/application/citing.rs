// SPDX-License-Identifier: Apache-2.0
//! Cited words, judged by who wrote them: the sort of actor that their door says, for each door.

use board_domain::Author;
use firstorder_board_application::{Read, read_card};
use serde_json::Value;
use wire::access::{Caller, Kind, Role as PersonRole, Turn};
use wire::board::{ActorId, Command, Move, Role, Via};
use wire::{Code, Open};

use crate::commit::code;
use crate::given::{card, comment, comment_id, commit, judging, kept, key, person, sent, untaken};

/// A turn drops a card on its reporter's words written through the page, and not on words that the reporter's laptop wrote, since the door that words came through says who wrote them.
///
/// Scenario: a person creates the card 1, untaken, and is its reporter; they comment on it through the page, and their laptop comments on it too; a live turn of the card moves it into dropped citing the laptop's comment, then the page's.
///
/// Expected behavior:
/// - the move that cites the laptop's words, an agent's, is refused `not_a_person`;
/// - the move that cites the page's words commits, and the card is in dropped.
#[tokio::test]
async fn a_turn_drops_a_card_on_its_reporters_words_through_the_page_and_not_their_laptops() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    sent(&store, card(1), &comment(1, "Drop it."), "page")
        .await
        .unwrap();
    let laptop = Caller::Laptop {
        actor: person(),
        role: PersonRole::Engineer,
    };
    let laptops = comment(2, "Drop it.");
    commit(
        &store,
        &judging,
        card(1),
        &laptops,
        &laptop,
        &key("laptop"),
        None,
    )
    .await
    .unwrap();
    let turn = Caller::Turn(Turn {
        actor: ActorId::numbered(0xd001),
        kind: Kind::Build,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    });
    let (on_laptops, on_page) = (dropping(2), dropping(1));

    let refused = commit(
        &store,
        &judging,
        card(1),
        &on_laptops,
        &turn,
        &key("laptops"),
        None,
    )
    .await;
    let dropped = commit(
        &store,
        &judging,
        card(1),
        &on_page,
        &turn,
        &key("page"),
        None,
    )
    .await;
    let read = read_card(&store, card(1)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::NotAPerson));
    assert!(dropped.is_ok(), "{dropped:?}");
    let role = match read {
        Some(Read::Card(card)) => Some(card.role),
        Some(Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    };
    assert_eq!(role, Some(Open::Known(Role::Dropped)));
}

/// Each door says the sort of the author of the words that came through it, and a person to whom the policy gives no role is a guest.
///
/// Scenario: the person of the tests, an engineer of the policy, and another person, whom the policy names nowhere, are judged as the authors of words through each door of the set, and through a door that this program does not know.
///
/// Expected behavior:
/// - through the page, the command line, Linear and Slack, the person is a person in their role, an engineer, and the other a guest;
/// - through a laptop, a turn, an automation and the door that this program does not know, an agent;
/// - through an extension, an extension, and through the engine, the platform.
#[test]
fn each_door_says_the_sort_of_the_author_of_its_words() {
    let judging = judging(&["main"]);
    let stranger = ActorId::numbered(0xe002);
    let judged = |actor: ActorId, via: Open<Via>| judging.author(&actor, &via);

    let people = [Via::Page, Via::Cli, Via::Linear, Via::Slack].map(|via| {
        (
            judged(person(), Open::Known(via)),
            judged(stranger, Open::Known(via)),
        )
    });
    let agents = [
        Open::Known(Via::Laptop),
        Open::Known(Via::Turn),
        Open::Known(Via::Automation),
        Open::Unknown(Value::from("fax")),
    ]
    .map(|via| judged(person(), via));
    let others = [Via::Extension, Via::Engine].map(|via| judged(person(), Open::Known(via)));

    let person_and_guest = (
        Author::Person(PersonRole::Engineer),
        Author::Person(PersonRole::Guest),
    );
    assert_eq!(people, [person_and_guest; 4]);
    assert_eq!(agents, [Author::Agent; 4]);
    assert_eq!(others, [Author::Extension, Author::Platform]);
}

/// Returns a move into dropped that cites the comment numbered `n`.
fn dropping(n: u8) -> Command {
    Command::Move(Move {
        to: Role::Dropped,
        cites: Some(comment_id(n)),
    })
}
