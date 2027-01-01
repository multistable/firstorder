// SPDX-License-Identifier: Apache-2.0
//! A member invited by whoever runs the program, whom nobody of the organisation asked to: what it keeps and answers, and whom it does not invite.

use access_domain::sign_in::{Binding, Invitation};
use access_infrastructure::testing::Empty;
use access_ports::suite::{Stores, address_of, at, bound, identity};
use firstorder_access_application::{Failure, Invited, Uninvitable, invite_unjudged};
use wire::access::OrganisationId;

use crate::given::{actor, ours};
use crate::people::{ADMIN, NOBODY, people};
use crate::sign_in::standing;

/// Invites the actor numbered `n`, or nobody where there is none, in the organisation `id`, `seconds` after the suite's first instant, by a code written from 32 bytes that are each `random`, in a unit of its own, which is kept where they are invited; and returns what is told of it.
async fn invites_in(
    empty: &Empty,
    id: &OrganisationId,
    n: Option<u8>,
    random: u8,
    seconds: i64,
) -> Result<Result<Invited, Uninvitable>, Failure> {
    let store = empty.store_of(id);
    let unit = empty.begin_in(id.clone(), at(seconds, 0)).await;
    match invite_unjudged(&store, unit, n.map(actor), &[random; 32]).await? {
        Ok((unit, invited)) => {
            empty.finish(unit).await;
            Ok(Ok(invited))
        }
        Err(not) => Ok(Err(not)),
    }
}

/// Invites the actor numbered `n` in the tests' organisation, as [`invites_in`] does.
async fn invites(
    empty: &Empty,
    n: u8,
    random: u8,
    seconds: i64,
) -> Result<Result<Invited, Uninvitable>, Failure> {
    invites_in(empty, &ours(), Some(n), random, seconds).await
}

/// A member is invited with no caller to judge, and invited again: the answer has who they are, the new code, their address and when it ends, 7 days after its unit, and the last invitation alone is kept, so that the code before it opens nothing.
///
/// Scenario: the administrator, who was not invited, is invited at 0 s and again at 60 s, each time by 32 bytes of its own; and where their binding stands is read.
///
/// Expected behavior:
/// - each time the code is the one that those bytes write, with the administrator and their address, and an end 604,800 s after the unit's time;
/// - they are invited by the second invitation.
#[tokio::test]
async fn a_member_is_invited_with_no_caller_in_place_of_their_last_invitation() {
    let empty = people().await;

    let mut met = Vec::new();
    for (random, seconds) in [(1, 0), (2, 60)] {
        met.push(invites(&empty, ADMIN, random, seconds).await.unwrap());
    }
    let stands = standing(&empty, ADMIN).await;
    empty.remove().await.unwrap();

    let (_, first) = Invitation::made(&[1; 32], at(0, 0));
    let (kept, second) = Invitation::made(&[2; 32], at(60, 0));
    let member = actor(ADMIN);
    let address = address_of(member);
    assert_eq!(
        met,
        [
            Ok(Invited {
                member,
                code: first,
                address: address.clone(),
                ends: at(604_800, 0),
            }),
            Ok(Invited {
                member,
                code: second,
                address,
                ends: at(604_860, 0),
            }),
        ]
    );
    assert_eq!(stands, Binding::Invited(kept));
}

/// Whoever is bound, is no member or is no person is not invited, and what was kept stays as it was; and nor is anybody where nobody was found to invite.
///
/// Scenario: the member who holds no grant is bound, the actor 8 is an automation's, and nobody has the actor 9; each is invited, and then nobody is; then the automation's actor is made a member, by hand, and invited again; and where the first one's binding stands is read.
///
/// Expected behavior:
/// - the first is not invited, as `Bound`, nor either of the others, nor nobody, as `NoMember`;
/// - the automation among the members fails as `Corrupt`;
/// - the first is bound to their identity, as before.
#[tokio::test]
async fn whoever_is_bound_or_no_member_or_no_person_is_not_invited() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    empty.automation_in(&ours(), actor(8)).await;

    let mut met = Vec::new();
    for n in [Some(NOBODY), Some(8), Some(9), None] {
        met.push(invites_in(&empty, &ours(), n, 1, 0).await.unwrap());
    }
    empty.members_in(&ours(), &[actor(8)]).await;
    let failed = invites(&empty, 8, 1, 0).await.err();
    let stands = standing(&empty, NOBODY).await;
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Err(Uninvitable::Bound),
            Err(Uninvitable::NoMember),
            Err(Uninvitable::NoMember),
            Err(Uninvitable::NoMember),
        ]
    );
    assert!(matches!(failed, Some(Failure::Corrupt(_))), "{failed:?}");
    assert_eq!(stands, Binding::Bound(identity("nobody")));
}

/// Nobody is invited in an organisation that is not there, and that is said before anything of the member: whether nobody was found in it, or a member that it kept until it was removed, or who is bound.
///
/// Scenario: `beta`, which nobody made, is asked to invite the actor 1, and then nobody; the tests' organisation, in which one member is bound, is marked removed, and asked to invite its administrator, the member who is bound, and nobody.
///
/// Expected behavior:
/// - each is not invited, as `NoOrganisation`.
#[tokio::test]
async fn an_organisation_that_is_not_there_is_judged_before_its_member() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let beta: OrganisationId = "beta".parse().unwrap();

    let mut met = Vec::new();
    for n in [Some(1), None] {
        met.push(invites_in(&empty, &beta, n, 1, 0).await.unwrap());
    }
    empty.removed(&ours()).await;
    for n in [Some(ADMIN), Some(NOBODY), None] {
        met.push(invites_in(&empty, &ours(), n, 1, 0).await.unwrap());
    }
    empty.remove().await.unwrap();

    assert_eq!(met, vec![Err(Uninvitable::NoOrganisation); 5]);
}
