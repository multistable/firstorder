// SPDX-License-Identifier: Apache-2.0
//! The channel and the owner that a committed create gives its card, and the owner that a card is given after it, by the policy in force: the one channel that each board has, who may own a card, and what a create meets where no one can.

use board_infrastructure::PostgresStore;
use firstorder_board_application::{Card, Judging, Store, commit};
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Command, Committed, Create, SetOwner};
use wire::{Code, Refusal};

use super::code;
use crate::act::folded;
use crate::given::{caller, card, first_owner, judging, kept, key, person, untaken};

/// Returns the create of the card numbered `n` on the policy's one board, through the channel `named`.
fn through(n: u8, named: &str) -> Command {
    Command::Create(Create {
        id: card(n),
        title: format!("The card {n}"),
        body: None,
        r#type: None,
        priority: None,
        tags: Vec::new(),
        board: None,
        from: None,
        take: None,
        channel: Some(named.parse().unwrap()),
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

/// Whoever has a role but a guest's may own a card, so that each owns the card that they ask for through `direct`; a guest's card, and that of a person whom the policy does not list, is the first owner's.
///
/// Scenario: the policy gives an owner, an engineer, a reporter and a guest their roles, and its first owner is another; each of them, and a person whom it does not list, creates a card.
///
/// Expected behavior:
/// - the owner, the engineer and the reporter each own their card;
/// - the first owner owns the guest's and the unlisted person's.
#[tokio::test]
async fn whoever_has_a_role_but_a_guests_may_own_a_card() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let people = [
        (ActorId::numbered(0xe011), Role::Owner),
        (ActorId::numbered(0xe012), Role::Engineer),
        (ActorId::numbered(0xe013), Role::Reporter),
        (ActorId::numbered(0xe014), Role::Guest),
    ];
    let mut judging = judging(&["main"]);
    judging.roles.extend(people);
    let unlisted = (ActorId::numbered(0xe015), Role::Guest);

    let mut owners = Vec::new();
    for (n, asker) in (1..).zip(people.into_iter().chain([unlisted])) {
        sent_by(&store, &judging, (n, &untaken(n)), asker)
            .await
            .unwrap();
        owners.push(made(&store, n).await.owner);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        owners,
        [
            people[0].0,
            people[1].0,
            people[2].0,
            first_owner(),
            first_owner()
        ]
    );
}

/// A card's owner is set to whoever has a role but a guest's, as the policy in force gives it; to a guest, or a person whom the policy does not list, it is refused, and the card keeps its owner.
///
/// Scenario: the policy gives an owner, an engineer, a reporter and a guest their roles. An engineer creates a card and gives it to each of them in turn, and then to a person whom the policy does not list; the card is read after each.
///
/// Expected behavior:
/// - the owner, the engineer and the reporter each own the card once it is given to them;
/// - given to the guest, and to the unlisted person, it is refused `not_an_owner`, and the reporter still owns it.
#[tokio::test]
async fn a_cards_owner_is_set_to_whoever_has_a_role_but_a_guests() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let people = [
        (ActorId::numbered(0xe011), Role::Owner),
        (ActorId::numbered(0xe012), Role::Engineer),
        (ActorId::numbered(0xe013), Role::Reporter),
        (ActorId::numbered(0xe014), Role::Guest),
    ];
    let mut judging = judging(&["main"]);
    judging.roles.extend(people);
    let engineer = (person(), Role::Engineer);
    sent_by(&store, &judging, (1, &untaken(1)), engineer)
        .await
        .unwrap();

    let mut met = Vec::new();
    for owner in people
        .map(|(actor, _)| actor)
        .into_iter()
        .chain([ActorId::numbered(0xe015)])
    {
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

    let reporter = people[2].0;
    assert_eq!(
        met,
        [
            (None, people[0].0),
            (None, people[1].0),
            (None, reporter),
            (Some(Code::NotAnOwner), reporter),
            (Some(Code::NotAnOwner), reporter),
        ]
    );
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
