// SPDX-License-Identifier: Apache-2.0
//! A card's pulls read in one asking, what each link's pull owes the card's log, and an asking that the forge failed, over a stand-in forge.

use firstorder_landing_application::testing::{Scripted, found, pull};
use firstorder_landing_application::{Failed, Landing};
use landing_domain::{OnPull, Said};
use landing_ports::{Forge, Unreadable};
use wire::Open;
use wire::board::{CardId, LinkAdded, LinkId, LinkKind, Target};
use wire::landing::{
    BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, PullState, RepositoryName,
};

/// Returns landing over the stand-in scripted with `answers`, and the stand-in, which keeps its askings.
fn over(answers: Vec<(PullRef, Result<PullFound, ForgeFailure>)>) -> (Landing, Scripted) {
    let forge = Scripted::new(answers);
    (Landing::new(forge.clone()), forge)
}

/// A forge that breaks its port on purpose: it answers each pull as scripted, as the stand-in does, and answers on after its own failure, where the port says that each later pull is answered as the failed one was. Only it can show that reading an asking stops at the forge's first failure of its own, whatever the forge answers after it.
struct PastItsFailure(Scripted);

impl Forge for PastItsFailure {
    async fn read(&self, pulls: &[PullRef]) -> Vec<Result<PullFound, ForgeFailure>> {
        let mut answers = Vec::new();
        for pull in pulls {
            answers.extend(self.0.read(std::slice::from_ref(pull)).await);
        }
        answers
    }

    async fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, ForgeFailure> {
        self.0.of_branch(repository, branch).await
    }

    async fn on(&self, pull: &PullRef) -> Result<OnPull, ForgeFailure> {
        self.0.on(pull).await
    }

    async fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> Result<bool, ForgeFailure> {
        self.0.may_write(repository, person).await
    }

    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.0.told(event, body)
    }
}

/// Returns the link numbered `n`'s id.
fn id(n: u32) -> LinkId {
    LinkId::numbered(n.into())
}

/// Returns the link numbered `n`, of the kind `pull`, to the thing outside the board at `address`.
fn link(n: u32, address: &str) -> LinkAdded {
    LinkAdded {
        link: id(n),
        kind: LinkKind::pull(),
        target: Open::Known(Target::Address(address.to_owned())),
    }
}

/// A card's pulls are read in one asking, each pull once, in the order first named, and each link owes the state of the pull that it names.
///
/// Scenario: a card's links, each of the kind `pull`, in this order: to pull 2; to another card; to an address that is no pull; to pull 1; again to pull 2; and to a target of a form that this program does not know, whose locator is written as pull 3. The stand-in holds pull 1 open, pull 2 merged and pull 3 open.
///
/// Expected behavior:
/// - the forge was asked once, for pull 2 and then pull 1;
/// - the two links to pull 2 each owe its merge; the link to pull 1 owes it open;
/// - the links that name no pull owe nothing.
#[tokio::test]
async fn a_cards_pulls_are_asked_once_in_one_asking() {
    let merged = PullState::Merged {
        commit: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap(),
    };
    let (landing, forge) = over(vec![
        (pull(1), Ok(found(1, PullState::Open))),
        (pull(2), Ok(found(2, merged.clone()))),
        (pull(3), Ok(found(3, PullState::Open))),
    ]);
    let to_a_card = LinkAdded {
        link: id(2),
        kind: LinkKind::pull(),
        target: Open::Known(Target::Card(CardId::numbered(9))),
    };
    let unknown = LinkAdded {
        link: id(6),
        kind: LinkKind::pull(),
        target: Open::Unknown(
            serde_json::json!({"form": "later", "locator": "multistable/firstorder#3"}),
        ),
    };
    let links = [
        link(1, "multistable/firstorder#2"),
        to_a_card,
        link(3, "https://example.com/notes"),
        link(4, "multistable/firstorder#1"),
        link(5, "multistable/firstorder#2"),
        unknown,
    ];

    let read = landing.read(&links).await;

    assert_eq!(forge.asked(), [vec![pull(2), pull(1)]]);
    let owed: Vec<Option<PullState>> = (1..=6).map(|n| read.owed(&id(n), None)).collect();
    assert_eq!(
        owed,
        [
            Some(merged.clone()),
            None,
            None,
            Some(PullState::Open),
            Some(merged),
            None,
        ]
    );
}

/// A link of any kind but `pull` names no pull of the card, whatever its address.
///
/// Scenario: a card's links: to pull 1, of the kind `pull`; to pull 1 again, and to pull 2, each of the kind `related`. The stand-in holds both pulls open.
///
/// Expected behavior:
/// - the forge was asked once, for pull 1 alone;
/// - the link of the kind `pull` owes pull 1 open; the two links of the kind `related` owe nothing.
#[tokio::test]
async fn a_link_of_another_kind_names_no_pull_of_the_card() {
    let (landing, forge) = over(vec![
        (pull(1), Ok(found(1, PullState::Open))),
        (pull(2), Ok(found(2, PullState::Open))),
    ]);
    let cited = |n: u32, address: &str| LinkAdded {
        kind: "related".parse().unwrap(),
        ..link(n, address)
    };
    let links = [
        link(1, "multistable/firstorder#1"),
        cited(2, "multistable/firstorder#1"),
        cited(3, "multistable/firstorder#2"),
    ];

    let read = landing.read(&links).await;

    assert_eq!(forge.asked(), [vec![pull(1)]]);
    let owed: Vec<Option<PullState>> = (1..=3).map(|n| read.owed(&id(n), None)).collect();
    assert_eq!(owed, [Some(PullState::Open), None, None]);
}

/// A pull not found owes nothing, and leaves the others found.
///
/// Scenario: a card's links to pulls 1, 2 and 3; the stand-in holds no pull 1 and no pull 2, which are missing, and holds pull 3 closed, so that the pull found comes after the two not found.
///
/// Expected behavior:
/// - the forge was asked once, for the three;
/// - the links to pulls 1 and 2 owe nothing, whatever the last line holds;
/// - the link to pull 3 owes it closed, with no line of it and after one that holds it open, and nothing after one that holds it closed;
/// - the asking reached each link, and no failure (of the forge) ended it.
#[tokio::test]
async fn a_pull_not_found_leaves_the_others_found() {
    let (landing, forge) = over(vec![(pull(3), Ok(found(3, PullState::Closed)))]);
    let links = (1..=3)
        .map(|n| link(n, &pull(n).to_string()))
        .collect::<Vec<_>>();

    let read = landing.read(&links).await;

    assert_eq!(forge.asked(), [vec![pull(1), pull(2), pull(3)]]);
    for n in [1, 2] {
        assert_eq!(read.owed(&id(n), None), None);
        assert_eq!(read.owed(&id(n), Some(&PullState::Open)), None);
    }
    assert_eq!(read.owed(&id(3), None), Some(PullState::Closed));
    assert_eq!(
        read.owed(&id(3), Some(&PullState::Open)),
        Some(PullState::Closed)
    );
    assert_eq!(read.owed(&id(3), Some(&PullState::Closed)), None);
    assert!((1..=3).all(|n| read.reached(&id(n))));
    assert_eq!(read.failed(), None);
}

/// The first answer that the forge itself failed ends the asking: the pulls answered before it owe what they owe, and those after it, found or not, are not reached.
///
/// Scenario: a card's links to pulls 1, 2, 3 and 4, and the link 5, of the kind `related`, which names no pull; a forge that answers on past its own failure holds pull 1 open, no pull 2, which is missing, answers pull 3 limited until 19 December 2026, 08:00 UTC, and answers pull 4 merged after it. The link 6 is not among those read.
///
/// Expected behavior:
/// - the asking answers that it ended limited until that time;
/// - the link to pull 1 owes it open; the links to pulls 2, 3 and 4 owe nothing;
/// - the asking reached the links 1, 2 and 5, and not 3, 4 or 6.
#[tokio::test]
async fn a_failure_of_the_forge_ends_the_asking() {
    let until = serde_json::from_value(serde_json::json!("2026-12-19T08:00:00Z")).unwrap();
    let merged = PullState::Merged {
        commit: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap(),
    };
    let landing = Landing::new(PastItsFailure(Scripted::new(vec![
        (pull(1), Ok(found(1, PullState::Open))),
        (pull(3), Err(ForgeFailure::Limited { until })),
        (pull(4), Ok(found(4, merged))),
    ])));
    let mut links = (1..=4)
        .map(|n| link(n, &pull(n).to_string()))
        .collect::<Vec<_>>();
    links.push(LinkAdded {
        kind: "related".parse().unwrap(),
        ..link(5, "multistable/firstorder#5")
    });

    let read = landing.read(&links).await;

    assert_eq!(read.failed(), Some(Failed::Limited { until }));
    let owed: Vec<Option<PullState>> = (1..=4).map(|n| read.owed(&id(n), None)).collect();
    assert_eq!(owed, [Some(PullState::Open), None, None, None]);
    let reached: Vec<bool> = (1..=6).map(|n| read.reached(&id(n))).collect();
    assert_eq!(reached, [true, true, false, false, true, false]);
}

/// Each failure (of the forge) but a missing pull ends the asking, which answers the failure of the same name.
///
/// Scenario: for each failure of the forge, a card's link to pull 1, which the stand-in answers with it.
///
/// Expected behavior:
/// - missing ends nothing; refused, limited until a time, unreachable and unreadable each end the asking, which answers the same, limited until the same time.
#[tokio::test]
async fn each_failure_of_the_forge_but_a_missing_pull_ends_the_asking() {
    let until = serde_json::from_value(serde_json::json!("2026-12-19T08:00:00Z")).unwrap();
    let table = [
        (ForgeFailure::Missing, None),
        (ForgeFailure::Refused, Some(Failed::Refused)),
        (
            ForgeFailure::Limited { until },
            Some(Failed::Limited { until }),
        ),
        (ForgeFailure::Unreachable, Some(Failed::Unreachable)),
        (ForgeFailure::Unreadable, Some(Failed::Unreadable)),
    ];

    for (failure, failed) in table {
        let (landing, _) = over(vec![(pull(1), Err(failure.clone()))]);
        let read = landing.read(&[link(1, "multistable/firstorder#1")]).await;

        assert_eq!(read.failed(), failed, "{failure:?}");
    }
}

/// Pulls that a caller names itself, and not by links, are asked as named, in one asking, and each is answered as the forge answered it.
///
/// Scenario: pulls 2, 3 and 1 are asked of landing, in that order; the stand-in holds pull 1 open and pull 2 merged, and no pull 3.
///
/// Expected behavior:
/// - the forge was asked once, for pulls 2, 3 and 1;
/// - the answers are pull 2 merged, pull 3 missing and pull 1 open, in that order.
#[tokio::test]
async fn pulls_that_a_caller_names_are_asked_as_named_in_one_asking() {
    let merged = PullState::Merged {
        commit: "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap(),
    };
    let (landing, forge) = over(vec![
        (pull(1), Ok(found(1, PullState::Open))),
        (pull(2), Ok(found(2, merged.clone()))),
    ]);

    let answers = landing.ask(&[pull(2), pull(3), pull(1)]).await;

    assert_eq!(forge.asked(), [vec![pull(2), pull(3), pull(1)]]);
    assert_eq!(
        answers,
        [
            Ok(found(2, merged)),
            Err(ForgeFailure::Missing),
            Ok(found(1, PullState::Open)),
        ]
    );
}
