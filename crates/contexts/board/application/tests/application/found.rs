// SPDX-License-Identifier: Apache-2.0
//! What the platform found of a card's pulls, acted in a unit that its caller opened: each state written as its line, on the card as the unit's last act left it, and a link that the card does not hold live as a pull refused with nothing written.

use std::str::FromStr;

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::{DatabaseRole, bound_to};
use firstorder_board_application::{Act, Card, Store, act, begin, finish, lock, replay};
use wire::Open;
use wire::board::{
    ActorId, Command, Link, LinkId, LinkKind, PlatformCommand, Role, Target, Unlink, Why,
};
use wire::flow::{PullClosed, PullMerged, PullOpened};
use wire::landing::{Commit, PullState};
use wire::log::Event;

use crate::act::{folded, misused};
use crate::given::{card, create, head, judging, kept, sent};

/// What the platform found of a card's pulls is written as one line of each state, in the order given, and the platform's move in the same unit acts on the card as those lines left it.
///
/// Scenario: a person creates the card 1, takes it, and links it to pulls 1, 2 and 3, each by a link of the kind `pull`, through the store run as the callers' database role; through the store run as the platform's, a unit locks the card, and acts what the platform found: pull 1 open, pull 2 merged and pull 3 closed; then, on the card as that act handed it back, the platform's move into working for a pull request opened; the unit finishes.
///
/// Expected behavior:
/// - the found act writes three lines, `pull.opened`, `pull.merged` and `pull.closed`, each of its link, in that order;
/// - the move writes one line, and hands back the card in working;
/// - once the unit finishes, the store reads the card that the move handed back, the log holds four lines more, and a replay finds no card that differs from the fold of its lines.
#[tokio::test]
async fn what_the_platform_found_is_written_as_found_and_folded() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    for n in 1..=3 {
        linked(&store, n, LinkKind::pull()).await;
    }
    let before = head(&store).await;
    let commit: Commit = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap();
    let pulls = [
        (link(1), PullState::Open),
        (
            link(2),
            PullState::Merged {
                commit: commit.clone(),
            },
        ),
        (link(3), PullState::Closed),
    ];
    let judging = judging(&["main"]);
    let engines = PostgresStore::new(bound_to(
        empty.as_role(DatabaseRole::Platform),
        &"test".parse().unwrap(),
    ));

    let unit = begin(&engines).await.unwrap();
    let (unit, read) = lock(&engines, unit, card(1)).await.unwrap();
    let locked = folded(read);
    let (unit, written) = act(&engines, unit, &judging, found(&locked, &pulls))
        .await
        .unwrap();
    let written = written.unwrap();
    let after_found = written.card.clone().unwrap();
    let (unit, moved) = act(
        &engines,
        unit,
        &judging,
        Act::Platform {
            card: &after_found,
            command: PlatformCommand::Move {
                to: Role::Working,
                why: Why::PullOpened,
            },
            actor: platform(),
        },
    )
    .await
    .unwrap();
    let moved = moved.unwrap();
    finish(&engines, unit).await.unwrap();
    let after = head(&store).await;
    let kept_card = folded(store.read_card(card(1)).await.unwrap());
    let replayed = replay(&store).await.unwrap();
    empty.remove().await.unwrap();

    let events: Vec<Event> = written
        .entries
        .iter()
        .map(|entry| entry.event.clone())
        .collect();
    assert_eq!(
        events,
        [
            Event::PullOpened(PullOpened { link: link(1) }),
            Event::PullMerged(PullMerged {
                link: link(2),
                commit,
            }),
            Event::PullClosed(PullClosed { link: link(3) }),
        ]
    );
    assert_eq!(moved.entries.len(), 1);
    let working = moved.card.unwrap();
    assert_eq!(working.role, Open::Known(Role::Working));
    assert_eq!(kept_card, working);
    assert_eq!(
        after.map(|seq| seq.get().get()),
        before.map(|seq| seq.get().get() + 4)
    );
    assert_eq!(replayed.drifted, Vec::new());
}

/// What the platform found of a link that the card does not hold live, or holds of another kind than `pull`, is its caller's misuse, and writes nothing, even beside a link that it does hold.
///
/// Scenario: a person creates the card 1, takes it, links it to pull 1 by a link of the kind `pull`, to pull 2 by one of the kind `related`, and to pull 3 by one of the kind `pull` that it then removes; in a unit each, what the platform found is acted: pull 2 open; pull 3 open; pull 4, which no link of the card names, open; and pull 1 open with pull 2 open.
///
/// Expected behavior:
/// - each act fails `Misused`;
/// - the log holds no line more.
#[tokio::test]
async fn what_the_platform_found_of_a_link_not_held_as_a_pull_is_misused() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    linked(&store, 1, LinkKind::pull()).await;
    linked(&store, 2, LinkKind::from_str("related").unwrap()).await;
    linked(&store, 3, LinkKind::pull()).await;
    let unlink = Command::Unlink(Unlink {
        link: link(3),
        reason: "The pull is another card's.".to_owned(),
    });
    sent(&store, card(1), &unlink, "unlink-3").await.unwrap();
    let before = head(&store).await;
    let judging = judging(&["main"]);
    let tries = [
        vec![(link(2), PullState::Open)],
        vec![(link(3), PullState::Open)],
        vec![(link(4), PullState::Open)],
        vec![(link(1), PullState::Open), (link(2), PullState::Open)],
    ];

    let mut refused = Vec::new();
    for pulls in &tries {
        let unit = begin(&store).await.unwrap();
        let (unit, read) = lock(&store, unit, card(1)).await.unwrap();
        let locked = folded(read);
        let failure = act(&store, unit, &judging, found(&locked, pulls))
            .await
            .err();
        refused.push(misused(failure.as_ref()));
    }
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(refused, [true, true, true, true]);
    assert_eq!(after, before);
}

/// Links the card 1 to pull `n` by the link numbered `n`, of `kind`.
async fn linked(store: &PostgresStore, n: u8, kind: LinkKind) {
    let command = Command::Link(Link {
        link: link(n),
        kind,
        target: Target::Address(format!("multistable/firstorder#{n}")),
    });
    sent(store, card(1), &command, &format!("link-{n}"))
        .await
        .unwrap();
}

/// The number past which the links' ids are numbered, so that a link's id never meets a card's.
const LINKS: u128 = 0xa_0000;

/// Returns the link's id numbered `n`, past [`LINKS`].
fn link(n: u8) -> LinkId {
    LinkId::numbered(LINKS + u128::from(n))
}

/// Returns the platform's actor.
fn platform() -> ActorId {
    ActorId::numbered(0xf001)
}

/// Returns what the platform found of `card`'s pulls, `pulls`.
fn found<'a>(card: &'a Card, pulls: &'a [(LinkId, PullState)]) -> Act<'a> {
    Act::Found {
        card,
        found: pulls,
        actor: platform(),
    }
}
