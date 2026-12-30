// SPDX-License-Identifier: Apache-2.0
//! Creates beside a card that holds an unread line: one that has nothing to read of that card is committed, and one that grows out of it is refused.

use board_ports::suite::{ByHand, Stores as _};
use wire::Code;
use wire::board::{Command, Create};

use super::apart::{CAPPED, capped};
use super::code;
use crate::given::{asked, caller, card, commit, head, judging, kept, key, sent, untaken};

/// An unread line of one card stops no create of another, one with a capped tag among them, whose count passes over it; but a create out of that card, whose reporter it would take, is refused.
///
/// Scenario: under a policy that lets the tag `import` bring one card a day, the card 1 is created with no tag, and the text of its creation is spoilt by hand. Then the card 2 is created with `import`, and the card 3 out of the card 1.
///
/// Expected behavior:
/// - the card 2 is created;
/// - the card 3 is refused `bug`, and the log's head does not move.
#[tokio::test]
async fn an_unread_line_stops_no_create_but_one_out_of_its_card() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let spoilt = ByHand::Payload(1, "swordfish".to_owned());
    empty.write_by_hand(spoilt).await;
    let mut judging = judging(&["main"]);
    judging.tags.insert(CAPPED.parse().unwrap(), capped());
    let with_tag = Command::Create(Create {
        tags: vec![CAPPED.parse().unwrap()],
        ..asked(2)
    });
    let out_of_it = Command::Create(Create {
        from: Some(card(1)),
        ..asked(3)
    });

    let mut met = Vec::new();
    for (id, command, text) in [(2, with_tag, "create-2"), (3, out_of_it, "create-3")] {
        let (caller, key) = (caller(), key(text));
        let answer = commit(&store, &judging, card(id), &command, &caller, &key, None).await;
        met.push((code(&answer), head(&store).await));
    }
    empty.remove().await.unwrap();

    let [with_tag, out_of_it] = met.try_into().unwrap();
    assert_eq!(with_tag.0, None);
    assert_eq!(out_of_it, (Some(Code::Bug), with_tag.1));
}
