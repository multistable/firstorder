// SPDX-License-Identifier: Apache-2.0
//! The check (of a permission) as a context above asks it of a command's caller: on the grants that a unit reads, each beside the one that the policy's list implies.

use std::collections::BTreeMap;

use access_infrastructure::testing::Empty;
use access_ports::Store as _;
use access_ports::suite::Stores;
use firstorder_access_application::{
    Asker, Board, Card, DefaultRole, Failure, Missing, Refused, Relation, Resource, Step, Target,
    permitted,
};
use wire::access::{Caller, Connector, GrantId, Kind, OrganisationId, Permission, Role, Turn};
use wire::board::{ActorId, CardId};

use crate::given::{actor, organisation, ours};
use crate::people::{ADMIN, ENGINEER, NOBODY, at, by_hand, line, people, person};

/// Returns the board `factory`, as the check reads it.
fn factory() -> Board {
    Board {
        id: "factory".parse().unwrap(),
        open: true,
    }
}

/// Returns `target` in the tests' organisation.
fn on(target: Target) -> Resource {
    Resource {
        organisation: ours(),
        target,
    }
}

/// Returns the card 1 on `factory`, which the person numbered `reporter` reported.
pub(crate) fn reported_by(reporter: u8) -> Resource {
    on(Target::Card(Card {
        board: factory(),
        id: CardId::numbered(1),
        relations: vec![(actor(reporter), Relation::Reporter)],
    }))
}

/// Returns `caller` of `organisation`, citing nobody, where the policy lists the people of `listed`.
pub(crate) fn asker<'a>(
    organisation: &'a OrganisationId,
    caller: &'a Caller,
    listed: &'a BTreeMap<ActorId, Role>,
) -> Asker<'a> {
    Asker {
        organisation,
        caller,
        listed,
        cites: None,
        board: None,
    }
}

/// Asks, in a unit of its own that writes nothing, whether `asker` may do every one of `permissions` on `resource`.
pub(crate) async fn judged(
    empty: &Empty,
    asker: &Asker<'_>,
    permissions: &[Permission],
    resource: &Resource,
) -> Result<Result<(), Refused>, Failure> {
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (_, answer) =
        permitted(&empty.store_of(&ours()), unit, asker, permissions, resource).await?;
    Ok(answer)
}

/// The policy's list implies a grant at the organisation, of the default role of each listed person's role there, and a guest's for whoever it does not list, whatever they are granted; and a person's own grants add to it.
///
/// Scenario: nobody holds a grant but the tests' five members, theirs. The member who holds none asks to edit, to read, to comment on and to sign off a card at `factory` that another reported, where the policy lists them as an owner, an engineer, a reporter, a guest and not at all; then `factory`'s engineer, whom the policy does not list, asks to edit it, and to create on the board `ops`, where they hold nothing.
///
/// Expected behavior:
/// - an owner may do all four, since `admin` alone holds the sign-off by a role, an engineer all but that one, and a reporter may read and comment alone;
/// - a guest, and whoever is not listed, may do none of them, since the card is hidden from them;
/// - the engineer by a grant may edit, and may create on `ops`, as a guest may.
#[tokio::test]
async fn the_policys_list_implies_a_grant_that_a_persons_own_add_to() {
    let empty = people().await;
    let (acme, nobody) = (ours(), person(NOBODY));
    let card = reported_by(ADMIN);
    let mut met = Vec::new();
    for listed in [
        Some(Role::Owner),
        Some(Role::Engineer),
        Some(Role::Reporter),
        Some(Role::Guest),
        None,
    ] {
        let listed: BTreeMap<_, _> = listed
            .map(|role| (actor(NOBODY), role))
            .into_iter()
            .collect();
        let mut may = Vec::new();
        for permission in [
            Permission::CardEdit,
            Permission::CardRead,
            Permission::CardComment,
            Permission::CardSignoff,
        ] {
            let answer = judged(
                &empty,
                &asker(&acme, &nobody, &listed),
                &[permission],
                &card,
            )
            .await;
            may.push(answer.unwrap().is_ok());
        }
        met.push(may);
    }
    let (engineer, unlisted) = (person(ENGINEER), BTreeMap::new());
    let by_grant = asker(&acme, &engineer, &unlisted);
    let ops = on(Target::Board(Board {
        id: "ops".parse().unwrap(),
        open: true,
    }));
    let edits = judged(&empty, &by_grant, &[Permission::CardEdit], &card).await;
    let creates = judged(&empty, &by_grant, &[Permission::CardCreate], &ops).await;
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            [true, true, true, true],
            [true, true, true, false],
            [false, true, true, false],
            [false, false, false, false],
            [false, false, false, false],
        ]
    );
    assert_eq!((edits, creates), (Ok(Ok(())), Ok(Ok(()))));
}

/// The grants are those that the unit reads: one given before it counts, and one revoked in it gives nothing, whoever the caller's credential says that they are; and the refusal is of the first permission that is not given, asking those who can grant it.
///
/// Scenario: `engineer` at `factory` is given to the member who holds no grant and whom the policy does not list; in one unit they ask to create a card there and to take it, which are both permitted; that grant is revoked in the unit; and they ask the same again.
///
/// Expected behavior:
/// - the first is permitted;
/// - the second is refused at the step `given` for `card.take`, for want of a grant, which a maintainer or an admin can give.
#[tokio::test]
async fn a_grant_revoked_before_the_unit_reads_it_gives_nothing() {
    let empty = people().await;
    by_hand(&empty, &[line(11, NOBODY, "engineer", at("factory"))]).await;
    // The role that the caller's credential came with is an owner's, which the check does not read.
    let caller = Caller::Laptop {
        actor: actor(NOBODY),
        role: Role::Owner,
    };
    let (acme, unlisted) = (ours(), BTreeMap::new());
    let asker = asker(&acme, &caller, &unlisted);
    let taking = [Permission::CardCreate, Permission::CardTake];
    let board = on(Target::Board(factory()));
    let store = empty.store_of(&ours());

    let unit = empty.begin_now(&ours()).await.unwrap();
    let unit = store.lock_grants(unit).await.unwrap();
    let (unit, before) = permitted(&store, unit, &asker, &taking, &board)
        .await
        .unwrap();
    let unit = store
        .revoke_grant(unit, GrantId::numbered(11), actor(ADMIN))
        .await
        .unwrap();
    let (_, after) = permitted(&store, unit, &asker, &taking, &board)
        .await
        .unwrap();
    empty.remove().await.unwrap();

    assert_eq!(before, Ok(()));
    let refused = Refused {
        step: Step::Given,
        permission: Permission::CardTake,
        missing: Missing::Grant,
        ask: vec![DefaultRole::Maintainer, DefaultRole::Admin],
    };
    assert_eq!(after, Err(refused));
}

/// A turn is judged on what its kind declares, and, for an acceptance that cites a person's words, on what that person holds; and a caller of another organisation than the store's is asked nothing about.
///
/// Scenario: a live build's turn on the card 1 asks to accept it citing nobody, citing a person whom the policy lists as a reporter, and citing one whom it lists as an engineer; and asks to edit it. Then a person of the organisation `beta` asks to read it.
///
/// Expected behavior:
/// - citing nobody, the turn is refused at the step `personal`; citing the reporter, at `given`; and citing the engineer, it is permitted;
/// - the edit is refused at the `ceiling`, since the kind declares none;
/// - the other organisation's caller fails as `Misused`.
#[tokio::test]
async fn a_turn_is_judged_on_its_kind_and_on_the_person_whom_it_cites() {
    let empty = people().await;
    let turn = Caller::Turn(Turn {
        actor: actor(9),
        kind: Kind::Build,
        card: CardId::numbered(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    });
    let listed = BTreeMap::from([
        (actor(NOBODY), Role::Reporter),
        (actor(ENGINEER), Role::Engineer),
    ]);
    let (acme, card) = (ours(), reported_by(ADMIN));
    let mut steps = Vec::new();
    for (cites, permission) in [
        (None, Permission::CardAccept),
        (Some(actor(NOBODY)), Permission::CardAccept),
        (Some(actor(ENGINEER)), Permission::CardAccept),
        (None, Permission::CardEdit),
    ] {
        let asker = Asker {
            cites,
            board: Some(factory().id),
            ..asker(&acme, &turn, &listed)
        };
        let answer = judged(&empty, &asker, &[permission], &card).await.unwrap();
        steps.push(answer.err().map(|refused| refused.step));
    }
    let (beta, reader) = (organisation("beta"), person(ADMIN));
    let elsewhere = asker(&beta, &reader, &listed);
    let misused = judged(&empty, &elsewhere, &[Permission::CardRead], &card).await;
    empty.remove().await.unwrap();

    assert_eq!(
        steps,
        [
            Some(Step::Personal),
            Some(Step::Given),
            None,
            Some(Step::Ceiling)
        ]
    );
    assert!(matches!(misused, Err(Failure::Misused(_))), "{misused:?}");
}

/// A person whose command cites another's words is judged on their own grants, whoever they cite, since a turn alone is judged as the person whom it cites.
///
/// Scenario: the policy lists one person as a reporter and another as an engineer; at the page, each asks to accept a card that they see, citing the other.
///
/// Expected behavior:
/// - the reporter who cites the engineer is refused at the step `given`;
/// - the engineer who cites the reporter is permitted.
#[tokio::test]
async fn a_person_who_cites_is_judged_on_their_own_grants() {
    let empty = people().await;
    let listed = BTreeMap::from([
        (actor(NOBODY), Role::Reporter),
        (actor(ENGINEER), Role::Engineer),
    ]);
    let (acme, card) = (ours(), reported_by(ADMIN));
    let mut steps = Vec::new();
    for (asks, cites) in [(NOBODY, ENGINEER), (ENGINEER, NOBODY)] {
        let caller = person(asks);
        let asker = Asker {
            cites: Some(actor(cites)),
            ..asker(&acme, &caller, &listed)
        };
        let answer = judged(&empty, &asker, &[Permission::CardAccept], &card).await;
        steps.push(answer.unwrap().err().map(|refused| refused.step));
    }
    empty.remove().await.unwrap();

    assert_eq!(steps, [Some(Step::Given), None]);
}

/// A person for whom a connector acts is judged on the grants that they hold.
///
/// Scenario: a connector asks to edit a card at `factory`: for `factory`'s engineer, whom the policy does not list; and for a person whom it lists as a reporter, and who holds no grant.
///
/// Expected behavior:
/// - the engineer's edit is permitted, by their grant;
/// - the reporter's is refused at the step `given`.
#[tokio::test]
async fn a_connectors_person_is_judged_on_their_own_grants() {
    let empty = people().await;
    let listed = BTreeMap::from([(actor(NOBODY), Role::Reporter)]);
    let (acme, card) = (ours(), reported_by(ADMIN));
    let mut steps = Vec::new();
    for whom in [ENGINEER, NOBODY] {
        let caller = Caller::Connector {
            connector: Connector::Slack,
            actor: actor(whom),
            role: Role::Guest,
        };
        let asker = asker(&acme, &caller, &listed);
        let answer = judged(&empty, &asker, &[Permission::CardEdit], &card).await;
        steps.push(answer.unwrap().err().map(|refused| refused.step));
    }
    empty.remove().await.unwrap();

    assert_eq!(steps, [None, Some(Step::Given)]);
}

/// A grant that a unit has revoked counts for a command that reads it before that unit ends, since no read waits for the grants' lock.
///
/// Scenario: a unit revokes the grant of `factory`'s engineer, whom the policy does not list, and is not finished; they ask, in another unit, to edit a card at `factory`; the first unit is kept; and they ask again.
///
/// Expected behavior:
/// - the first edit is permitted;
/// - the second is refused at the step `organisation`, since the card is hidden from whoever holds no more than a guest's grant.
#[tokio::test]
async fn a_grant_revoked_by_a_unit_that_has_not_ended_still_counts() {
    let empty = people().await;
    let (acme, engineer, unlisted) = (ours(), person(ENGINEER), BTreeMap::new());
    let asker = asker(&acme, &engineer, &unlisted);
    let (edit, card) = ([Permission::CardEdit], reported_by(ADMIN));
    let store = empty.store_of(&ours());

    let unit = empty.begin_now(&ours()).await.unwrap();
    let unit = store.lock_grants(unit).await.unwrap();
    let revoking = store
        .revoke_grant(unit, GrantId::numbered(3), actor(ADMIN))
        .await
        .unwrap();
    let before = judged(&empty, &asker, &edit, &card).await;
    empty.finish(revoking).await;
    let after = judged(&empty, &asker, &edit, &card).await;
    empty.remove().await.unwrap();

    assert_eq!(before, Ok(Ok(())));
    let step = after.unwrap().err().map(|refused| refused.step);
    assert_eq!(step, Some(Step::Organisation));
}

/// To ask for no permission is misused, and permits nothing, whoever asks.
///
/// Scenario: the administrator, whom every permission is given, asks for none of them on a card.
///
/// Expected behavior:
/// - the call fails as `Misused`, in the place of an answer.
#[tokio::test]
async fn to_ask_for_no_permission_is_misused() {
    let empty = people().await;
    let (acme, admin, unlisted) = (ours(), person(ADMIN), BTreeMap::new());

    let asker = asker(&acme, &admin, &unlisted);
    let answer = judged(&empty, &asker, &[], &reported_by(ADMIN)).await;
    empty.remove().await.unwrap();

    assert!(matches!(answer, Err(Failure::Misused(_))), "{answer:?}");
}
