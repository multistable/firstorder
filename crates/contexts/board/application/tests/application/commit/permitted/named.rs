// SPDX-License-Identifier: Apache-2.0
//! Whoever a card may name as its owner or its engineer, who reads the card on a closed board.

use firstorder_board_application::{Engineer, Presence};
use serde_json::json;
use wire::Code;
use wire::access::{At, Role};
use wire::board::ActorId;

use super::hidden::untaken_on;
use super::{Door, command, guest, on_page, reporter};
use crate::commit::code;
use crate::given::{self, caller, card, first_owner, kept, person};

/// Whoever may be named a card's owner or its engineer reads the card, on a closed board too, and whoever holds nothing there is named neither.
///
/// Scenario: the policy lists an owner, an engineer whom it assigns work to and a reporter, and an admin holds the role by a grant; it closes `main`, where the engineer creates the card 1. The card is given to each of them as its owner, and to the engineer as its engineer, and each then reads it; and it is given so to a member and to a guest.
///
/// Expected behavior:
/// - each of the first four is made its owner, and the engineer its engineer, and each reads the card;
/// - the member and the guest are refused `not_an_owner` and `not_an_engineer`.
#[tokio::test]
async fn whoever_may_be_named_on_a_closed_boards_card_reads_it() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    door.judging.boards[0].open = false;
    let admin = on_page(0xe015, Role::Owner);
    door.access.give(*admin.actor(), "admin", At::Organisation);
    door.judging.roles.insert(*admin.actor(), Role::Owner);
    door.judging.engineers = vec![Engineer {
        actor: person(),
        presence: Presence::Present,
    }];
    let member = on_page(0xe018, Role::Guest);
    door.access
        .give(*member.actor(), "member", At::Organisation);
    let first = untaken_on(1, "main");
    door.commits(&caller(), card(1), &first, "first", None)
        .await
        .unwrap();
    let naming = |name: &str, field: &str, who: ActorId| command(name, &json!({ field: who }));

    let mut named = Vec::new();
    let owner = on_page(0xe000, Role::Owner);
    assert_eq!(*owner.actor(), first_owner());
    for reader in [&owner, &reporter(), &admin, &caller()] {
        let who = *reader.actor();
        let mut commands = vec![naming("set-owner", "owner", who)];
        if who == person() {
            commands.push(naming("assign", "engineer", who));
        }
        let key = format!("name-{who}");
        named.extend(door.each(&caller(), &key, &commands).await);
        let by = (&door.access, &door.judging);
        let view = given::viewed(&door.store, by, "PA-1", reader).await;
        assert_eq!(view.unwrap().owner, Some(who));
    }
    let mut refused = Vec::new();
    for nobody in [member, guest()] {
        let who = *nobody.actor();
        for sent in [
            naming("set-owner", "owner", who),
            naming("assign", "engineer", who),
        ] {
            let key = format!("no-{who}-{}", refused.len());
            let answer = door.commits(&caller(), card(1), &sent, &key, None).await;
            refused.push(code(&answer));
        }
    }
    empty.remove().await.unwrap();

    assert_eq!(named, [None; 5]);
    let neither = [Some(Code::NotAnOwner), Some(Code::NotAnEngineer)];
    assert_eq!(refused, [neither, neither].concat());
}
