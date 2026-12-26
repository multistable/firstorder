// SPDX-License-Identifier: Apache-2.0
//! The channel and the owner that a committed create gives its card, and the owner that a card is given after it, by the policy in force: the one channel that each board has, who may own a card, and what a create meets where no one can.

use board_infrastructure::PostgresStore;
use firstorder_board_application::{Card, Judging, Store, commit};
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Command, Committed, Create, SetOwner};
use wire::{Code, Refusal};

use super::code;
use crate::act::folded;
use crate::given::{asked, caller, card, first_owner, judging, kept, key, person, untaken};

/// Returns the create of the card numbered `n` on the policy's one board, through the channel `named`.
fn through(n: u8, named: &str) -> Command {
    Command::Create(Create {
        channel: Some(named.parse().unwrap()),
        ..asked(n)
    })
}

/// Commits `create` of the card numbered `n` under the key `create-<n>`, by the person `actor` of `role` on the page, judged by `judging`.
async fn sent_by(
    store: &PostgresStore,
    judging: &Judging,
    (n, create): (u8, &Command),
    (actor, role): (ActorId, Role),
) -> Result<Committed, Box<Refusal>> {
    let caller = Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    };
    commit(
        store,
        judging,
        card(n),
        create,
        &caller,
        &key(&format!("create-{n}")),
        None,
    )
    .await
}

/// Returns the card numbered `n` as `store` keeps it.
async fn made(store: &PostgresStore, n: u8) -> Card {
    folded(store.read_card(card(n)).await.unwrap())
}

/// A commit judges who may own a card by the roles of the policy in force: a card is its asker's where they may own it, its owner is set to whoever has a role but a guest's, and to a guest it is refused, and the card keeps its owner. The domain's tests hold the rule for each role.
///
/// Scenario: the policy gives a reporter and a guest their roles. An engineer creates a card, and gives it to the reporter and then to the guest; the card is read after each of the three.
///
/// Expected behavior:
/// - the engineer owns the card once it is created;
/// - the reporter owns it once it is given to them;
/// - given to the guest, it is refused `not_an_owner`, and the reporter still owns it.
#[tokio::test]
async fn a_cards_owner_is_set_to_whoever_has_a_role_but_a_guests() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let reporter = ActorId::numbered(0xe013);
    let guest = ActorId::numbered(0xe014);
    let mut judging = judging(&["main"]);
    judging
        .roles
        .extend([(reporter, Role::Reporter), (guest, Role::Guest)]);
    let engineer = (person(), Role::Engineer);
    sent_by(&store, &judging, (1, &untaken(1)), engineer)
        .await
        .unwrap();
    let created = made(&store, 1).await.owner;

    let mut met = Vec::new();
    for owner in [reporter, guest] {
        let given = commit(
            &store,
            &judging,
            card(1),
            &Command::SetOwner(SetOwner { owner }),
            &caller(),
            &key(&format!("give-{owner}")),
            None,
        )
        .await;
        met.push((code(&given), made(&store, 1).await.owner));
    }
    empty.remove().await.unwrap();

    assert_eq!(created, person());
    assert_eq!(met, [(None, reporter), (Some(Code::NotAnOwner), reporter)]);
}

/// A board has the channel `direct` alone, since none records another yet: a create through it makes its card there, and one through another is refused, and its key keeps the refusal.
///
/// Scenario: an engineer creates the card 1 through `direct`, and the card 2 through `chat`; then sends the second again under its key.
///
/// Expected behavior:
/// - the first is committed, and its card came through `direct`;
/// - the second is refused `bad_ref`, by a sentence that names `direct` as the one channel that the board has, and refused so again.
#[tokio::test]
async fn a_board_has_the_channel_direct_alone() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    let engineer = (person(), Role::Engineer);
    let chat = through(2, "chat");

    sent_by(&store, &judging, (1, &through(1, "direct")), engineer)
        .await
        .unwrap();
    let through_direct = made(&store, 1).await;
    let refused = sent_by(&store, &judging, (2, &chat), engineer).await;
    let again = sent_by(&store, &judging, (2, &chat), engineer).await;
    empty.remove().await.unwrap();

    assert_eq!(through_direct.channel.as_str(), "direct");
    assert_eq!(code(&refused), Some(Code::BadRef));
    assert_eq!(
        refused.as_ref().unwrap_err().to_string(),
        "The board `main` has no channel `chat`: name one that it has, of `direct`, or name none, and the card comes through `direct`."
    );
    assert_eq!(again, refused);
}

/// A create whose card no one can own is a bug, which its key never keeps: once the policy has an owner with an actor, the same command under the same key is decided anew.
///
/// Scenario: no owner of the policy has an actor yet, and a guest creates the card 1; then the first owner has one, and the guest sends the create again under its key.
///
/// Expected behavior:
/// - the first is refused `bug`;
/// - the second is committed, and the first owner owns the card.
#[tokio::test]
async fn a_card_that_no_one_can_own_is_a_bug_that_its_key_never_keeps() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let guest = (ActorId::numbered(0xe014), Role::Guest);
    let ownerless = Judging {
        first_owner: None,
        ..judging(&["main"])
    };

    let refused = sent_by(&store, &ownerless, (1, &untaken(1)), guest).await;
    let again = sent_by(&store, &judging(&["main"]), (1, &untaken(1)), guest).await;
    let made = made(&store, 1).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::Bug));
    assert!(again.is_ok(), "{again:?}");
    assert_eq!(made.owner, first_owner());
}
