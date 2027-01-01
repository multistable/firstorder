// SPDX-License-Identifier: Apache-2.0
//! An installation (of an app) bound by a member's consent, once, to one organisation, and only by whoever may manage its installations; and whose an installation is: the organisation that its route names, found by the id that the service writes, and none where no route is kept or where that organisation was removed.

use std::collections::BTreeMap;

use access_infrastructure::testing::{DatabaseRole, Empty};
use access_infrastructure::{PostgresRoutes, PostgresStore, bound};
use access_ports::suite::{Stores, at, bound_by, consent, installed, members};
use firstorder_access_application::{
    App, Bound, ConsentOutcome, Failure, Installation, NewConsent, Place, bind_installation,
    route_of,
};
use wire::access::{ConsentId, OrganisationId, Role};
use wire::board::ActorId;

use crate::given::{actor, organisation, ours};
use crate::logged::Logged;
use crate::people::{ADMIN, ENGINEER, EVERY_BOARDS, NOBODY, people, person, took};

/// Returns the installation of the app at GitHub that GitHub numbers `number`.
fn installation(number: u64) -> Installation {
    Installation::numbered(App::GitHub, number)
}

/// Keeps the consent numbered `n` of the installation `number`, brought back to `organisation` by its member numbered `by`, and returns its id.
async fn brought(
    empty: &Empty,
    organisation: &OrganisationId,
    by: u8,
    n: u8,
    number: u64,
) -> ConsentId {
    let consent = NewConsent {
        member: actor(by),
        ..consent(n, number)
    };
    empty.consent_in(organisation, &consent, at(0, 0)).await;
    consent.id
}

/// Binds by the consent `id` in `organisation`, whose policy lists the people of `listed`, as the platform's database role, in a unit of its own, which is kept; returns what it made of the consent.
async fn binding(
    empty: &Empty,
    organisation: &OrganisationId,
    id: ConsentId,
    listed: &BTreeMap<ActorId, Role>,
) -> Bound {
    let platforms = || bound(empty.as_role(DatabaseRole::Platform), organisation);
    let store = PostgresStore::new(platforms());
    let unit = platforms().begin().await.unwrap();
    let (unit, made) = bind_installation(&store, unit, organisation, id, &installed(), listed)
        .await
        .unwrap();
    empty.finish(unit).await;
    made
}

/// A consent binds its installation once, and says who bound it and which it is, for the line that the log is owed; an installation that stands bound is owed none, and is told as the organisation's own or as bound elsewhere, and no more.
///
/// Scenario: the administrator of `test`, by a grant, brings back a consent of the installation 42, which is bound, and bound again by the same consent, and then by a second one of theirs; an owner of `beta`, by its policy's list, brings back a consent of the same installation, and then one of 43.
///
/// Expected behavior:
/// - the first is bound now, by the administrator;
/// - the next two bind nothing, since the installation is the organisation's;
/// - `beta`'s first binds nothing, since it is bound elsewhere, and its second is bound now, by its owner;
/// - 42 is `test`'s, and 43 is `beta`'s.
#[tokio::test]
async fn a_consent_binds_its_installation_once_and_says_who_and_which() {
    let empty = people().await;
    let (test, beta) = (ours(), organisation("beta"));
    members(&empty, &beta, &[actor(ENGINEER)]).await;
    let unlisted = BTreeMap::new();
    let owner = BTreeMap::from([(actor(ENGINEER), Role::Owner)]);
    let first = brought(&empty, &test, ADMIN, 1, 42).await;
    let second = brought(&empty, &test, ADMIN, 2, 42).await;
    let theirs = brought(&empty, &beta, ENGINEER, 1, 42).await;
    let another = brought(&empty, &beta, ENGINEER, 2, 43).await;

    let met = [
        binding(&empty, &test, first, &unlisted).await,
        binding(&empty, &test, first, &unlisted).await,
        binding(&empty, &test, second, &unlisted).await,
        binding(&empty, &beta, theirs, &owner).await,
        binding(&empty, &beta, another, &owner).await,
    ];
    let whose = asked(&empty, &[42, 43]).await;
    empty.remove().await.unwrap();

    let now = |member: u8, number: u64| Bound::Now {
        member: actor(member),
        installation: installation(number),
    };
    assert_eq!(
        met,
        [
            now(ADMIN, 42),
            Bound::NotNow(ConsentOutcome::Bound),
            Bound::NotNow(ConsentOutcome::Bound),
            Bound::NotNow(ConsentOutcome::Elsewhere),
            now(ENGINEER, 43),
        ]
    );
    assert_eq!(whose, [Some(test), Some(beta)]);
}

/// An installation is bound to the organisation of the store alone: another is the caller's mistake, met before the consent is asked for, whether it waits or has ended.
///
/// Scenario: the administrator of `test` brings back a consent of the installation 42, which waits, and one of 43, which is bound; each is then bound by through `test`'s store, in a unit of `test`, with `beta` named as the organisation; whose the two installations are is then asked, and the first consent is bound by as it is to be.
///
/// Expected behavior:
/// - each of the two is `Misused`, by the one sentence, which says that an installation was to be bound to another organisation;
/// - 42 is nobody's, and 43 is `test`'s;
/// - the first consent waited still: it binds 42.
#[tokio::test]
async fn a_consent_is_bound_in_its_stores_organisation_alone() {
    let empty = people().await;
    let (test, beta, unlisted) = (ours(), organisation("beta"), BTreeMap::new());
    let waits = brought(&empty, &test, ADMIN, 1, 42).await;
    let ended = brought(&empty, &test, ADMIN, 2, 43).await;
    let before = binding(&empty, &test, ended, &unlisted).await;

    let platforms = || bound(empty.as_role(DatabaseRole::Platform), &test);
    let store = PostgresStore::new(platforms());
    let mut met = Vec::new();
    for id in [waits, ended] {
        let unit = platforms().begin().await.unwrap();
        let asked = bind_installation(&store, unit, &beta, id, &installed(), &unlisted).await;
        met.push(asked.map(|(_, made)| made));
    }
    let whose = asked(&empty, &[42, 43]).await;
    let after = binding(&empty, &test, waits, &unlisted).await;
    empty.remove().await.unwrap();

    let now = |number: u64| Bound::Now {
        member: actor(ADMIN),
        installation: installation(number),
    };
    let misused = Err(Failure::Misused(
        "An installation was to be bound to another organisation than the store's: a consent binds one to the organisation that keeps it.",
    ));
    assert_eq!(met, [misused.clone(), misused]);
    assert_eq!(whose, [None, Some(test)]);
    assert_eq!([before, after], [now(43), now(42)]);
}

/// Whoever may not manage the organisation's installations binds none, whatever they could do as they brought the consent back: their right is asked in the unit that binds, and before the installation is, so that they are told nothing of it.
///
/// Scenario: the installation 45 is bound to `beta`, by its owner; each of the members of `test` who holds no grant, who maintains every board, and who administers it brings back a consent of an installation of its own, 42, 43 and 44, and the first of them one of 45 too; the administrator's grant is then revoked; each consent is bound while the log lines of access's crates are kept, and then the first once more.
///
/// Expected behavior:
/// - none is bound, each for want of the right, that of 45 too, which is never told to be another's, and the first answers the same again;
/// - each of the four writes one line, which names the member and the permission `installation.manage`, and the fifth binding, of a consent that has ended, none;
/// - 42, 43 and 44 are nobody's, and 45 is `beta`'s.
#[tokio::test]
async fn whoever_may_not_manage_installations_binds_none() {
    let empty = people().await;
    let (test, beta, unlisted) = (ours(), organisation("beta"), BTreeMap::new());
    members(&empty, &beta, &[actor(ENGINEER)]).await;
    let owner = BTreeMap::from([(actor(ENGINEER), Role::Owner)]);
    let theirs = brought(&empty, &beta, ENGINEER, 1, 45).await;
    binding(&empty, &beta, theirs, &owner).await;
    let mut consents = Vec::new();
    for (n, by, number) in [
        (1, NOBODY, 42),
        (2, EVERY_BOARDS, 43),
        (3, ADMIN, 44),
        (4, NOBODY, 45),
    ] {
        consents.push(brought(&empty, &test, by, n, number).await);
    }
    consents.push(consents[0]);
    took(&empty, &person(ADMIN), 1, &Place::Organisation)
        .await
        .unwrap();

    let logged = Logged::begin();
    let mut met = Vec::new();
    for id in consents {
        met.push(binding(&empty, &test, id, &unlisted).await);
    }
    let lines: Vec<_> = logged
        .lines()
        .iter()
        .map(|line| ["event", "actor", "permission"].map(|field| line[field].clone()))
        .collect();
    let whose = asked(&empty, &[42, 43, 44, 45]).await;
    empty.remove().await.unwrap();

    assert_eq!(met, vec![Bound::NotNow(ConsentOutcome::NoRight); 5]);
    let refused = [NOBODY, EVERY_BOARDS, ADMIN, NOBODY].map(|n| {
        let actor = actor(n).to_string();
        ["access.decision", &actor, "installation.manage"].map(serde_json::Value::from)
    });
    assert_eq!(lines, refused);
    assert_eq!(whose, [None, None, None, Some(beta)]);
}

/// Makes a database that keeps `acme` and `beta`, the installations 42 and 43 as `acme`'s, and 7 as `beta`'s, each bound by a consent of its organisation's one member, and whose store runs as the platform's database role, which binds them.
async fn kept() -> Empty {
    let empty = Empty::create_as(DatabaseRole::Platform).await.unwrap();
    for (organisation, numbers) in [
        (organisation("acme"), vec![(1, 42), (2, 43)]),
        (organisation("beta"), vec![(1, 7)]),
    ] {
        members(&empty, &organisation, &[actor(1)]).await;
        for (n, number) in numbers {
            bound_by(&empty, &organisation, n, number).await.unwrap();
        }
    }
    empty
}

/// Asks whose the installation of each of `numbers` is, as the callers' database role, on `empty`, with no organisation known.
async fn asked(empty: &Empty, numbers: &[u64]) -> Vec<Option<OrganisationId>> {
    let routes = PostgresRoutes::new(empty.as_role(DatabaseRole::Callers));
    let mut found = Vec::new();
    for &number in numbers {
        found.push(route_of(&routes, &installation(number)).await.unwrap());
    }
    found
}

/// An installation is the organisation's that its route names, found by the id that the service writes, whole; one with no route is nobody's.
///
/// Scenario: a database keeps the installations 42 and 43 as `acme`'s, and 7 as `beta`'s; it is asked whose 42, 43 and 7 are, and then whose 4 is.
///
/// Expected behavior:
/// - 42 and 43 are `acme`'s, and 7 is `beta`'s;
/// - 4 is nobody's.
#[tokio::test]
async fn an_installation_is_its_organisations_by_the_id_that_the_service_writes() {
    let empty = kept().await;

    let found = asked(&empty, &[42, 43, 7, 4]).await;
    empty.remove().await.unwrap();

    let (acme, beta) = (organisation("acme"), organisation("beta"));
    assert_eq!(found, [Some(acme.clone()), Some(acme), Some(beta), None]);
}

/// An installation of an organisation that was removed has no route, and is answered as one that was never kept, while another organisation's is found as before.
///
/// Scenario: a database keeps the installation 42 as `acme`'s, and 7 as `beta`'s; it is asked whose 42 is; `acme` is marked removed; then it is asked whose 42, 44, which nobody kept, and 7 are.
///
/// Expected behavior:
/// - 42 is `acme`'s before;
/// - after, 42 is nobody's, as 44 is, and 7 is `beta`'s.
#[tokio::test]
async fn an_installation_of_a_removed_organisation_has_no_route() {
    let empty = kept().await;

    let before = asked(&empty, &[42]).await;
    let marked = empty.mark_removed(&organisation("acme")).await.unwrap();
    let after = asked(&empty, &[42, 44, 7]).await;
    empty.remove().await.unwrap();

    assert!(marked, "`acme` was marked removed");
    assert_eq!(before, [Some(organisation("acme"))]);
    assert_eq!(after, [None, None, Some(organisation("beta"))]);
}
