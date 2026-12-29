// SPDX-License-Identifier: Apache-2.0
//! Who a person is to a card, as the check is told it: the card's engineer signs off and no other does, and its owner answers a trial by owning it; and an answer to an ask of a sort that the program does not know, which nobody gives.

use board_ports::Line;
use firstorder_board_application::{Engineer, Presence, Store as _};
use serde_json::json;
use wire::access::Role;
use wire::board::{Addressee, AskId, AskPut, Assign, Command, Via};
use wire::log::Event;
use wire::{Code, Open, Sample as _};

use super::{Door, answer, ask, command, on_page, reporter};
use crate::commit::code;
use crate::given::{caller, card, comment, kept, person, sent, untaken};

/// The check `signoff` is the card's engineer's to set, and no other engineer's, since it alone answers what is put to them.
///
/// Scenario: an engineer creates the card 1 and assigns it to themselves; another engineer of the policy sets the check `signoff` passed, and then the card's engineer does.
///
/// Expected behavior:
/// - the other is refused `not_permitted`;
/// - the card's engineer's commits.
#[tokio::test]
async fn the_check_signoff_is_the_cards_engineers_to_set_and_no_other_engineers() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    let other = on_page(0xe016, Role::Engineer);
    door.judging.listed.insert(*other.actor(), Role::Engineer);
    door.judging.roles.insert(*other.actor(), Role::Engineer);
    door.judging.engineers = [person(), *other.actor()]
        .map(|actor| Engineer {
            actor,
            presence: Presence::Present,
        })
        .to_vec();
    let opened = [untaken(1), Command::Assign(Assign { engineer: person() })];
    let opened = door.each(&caller(), "opened", &opened).await;
    let signoff = [command(
        "check",
        &json!({ "check": "signoff", "subject": "card", "state": "passed" }),
    )];

    let others = door.each(&other, "other", &signoff).await;
    let engineers = door.each(&caller(), "engineer", &signoff).await;
    empty.remove().await.unwrap();

    assert_eq!(opened, [None, None]);
    assert_eq!(others, [Some(Code::NotPermitted)]);
    assert_eq!(engineers, [None]);
}

/// A trial is answered by the card's owner because they own it, and not because they reported it: the check is told of each apart.
///
/// Scenario: a reporter creates the card 1, and so owns it; an engineer puts a trial to the card's reporter, who answers it; then the engineer takes the card over as its owner and puts a second trial to its reporter, who answers that one too.
///
/// Expected behavior:
/// - the first answer, by a reporter who owns the card, commits;
/// - the second, by the same reporter, who owns it no more, is refused `not_permitted`.
#[tokio::test]
async fn a_trials_answer_is_the_owners_to_give_by_owning_the_card() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let given = command("set-owner", &json!({ "owner": person() }));

    let created = door.each(&reporter(), "created", &[untaken(1)]).await;
    let first = door
        .each(&caller(), "first", &[ask(1, "trial", "reporter")])
        .await;
    let owners = door.each(&reporter(), "owner", &[answer(1)]).await;
    let second = door
        .each(&caller(), "second", &[given, ask(2, "trial", "reporter")])
        .await;
    let formers = door.each(&reporter(), "former", &[answer(2)]).await;
    empty.remove().await.unwrap();

    assert_eq!((created, first), (vec![None], vec![None]));
    assert_eq!(owners, [None]);
    assert_eq!(second, [None, None]);
    assert_eq!(formers, [Some(Code::NotPermitted)]);
}

/// An answer to an ask of a sort that this program does not know is refused as what a newer program decides, and its key keeps nothing of it.
///
/// Scenario: an engineer creates the card 1, on which a line is then written that puts to everyone an ask of the sort `rehearsal`; the engineer answers it twice under one key, and then comments on the card under that key.
///
/// Expected behavior:
/// - each answer is refused `newer_card`;
/// - the comment commits, since the key holds no receipt.
#[tokio::test]
async fn an_answer_to_an_ask_of_an_unknown_sort_is_newer_card_and_its_key_keeps_nothing() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let line = Line {
        card: Some(card(1)),
        event: Event::AskPut(AskPut {
            ask: AskId::numbered(1),
            kind: Open::Unknown(json!("rehearsal")),
            to: Open::Known(Addressee::Everyone),
            ..AskPut::samples().remove(0)
        }),
        actor: person(),
        via: Via::Page,
        policy: door.judging.policy,
        cause: None,
    };
    let unit = door.store.begin().await.unwrap();
    let (unit, _) = door.store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = door.store.now(unit).await.unwrap();
    let (unit, _) = door.store.append(unit, &[line]).await.unwrap();
    door.store.finish(unit).await.unwrap();

    let mut met = Vec::new();
    for command in [answer(1), answer(1), comment(1, "Seen.")] {
        met.push(code(
            &door
                .commits(&caller(), card(1), &command, "one-key", None)
                .await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NewerCard), Some(Code::NewerCard), None]);
}
