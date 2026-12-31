// SPDX-License-Identifier: Apache-2.0
//! A member invited, signed in and unbound: by whom, what each is refused for, and that of two who first sign in at once one binding is kept. Each person signs in here by the claims of an identity token that are judged for a request of their own, so that no test makes an answer that the judgements did not give.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU8, Ordering};

use access_domain::sign_in::{
    Binding, ClaimedAddress, Claims, Client, Draws, Expected, Invitation, Issuer, Nonce, Return,
    Subject, Use, ask,
};
use access_infrastructure::testing::Empty;
use access_ports::suite::{Stores, address_of, at, bound, identity, invited};
use firstorder_access_application::{
    Failure, InvitationCode, NotAdmitted, NotInvited, NotSignedIn, NotUnbound, SignIns as _, Step,
    Store as _, UnkeptSignIn, admitted, invite, unbind,
};
use wire::Time;
use wire::access::{Caller, IdentityLinked, IdentityUnlinked, OrganisationId, Role};
use wire::board::ActorId;

use crate::given::{actor, organisation, ours};
use crate::people::{ADMIN, ENGINEER, EVERY_BOARDS, MAINTAINER, NOBODY, people, person};
use crate::permitted::asker;

/// A unit of the store.
pub(crate) type Unit = <<Empty as Stores>::Store as access_ports::Store>::Unit;

/// Who is signed in, and, where it is for the first time, the line that was owed.
type SignedIn = (ActorId, Option<IdentityLinked>);

/// What a member who signs in brings: the subject by which the suite's issuer knows them, the member whose address it verified, by their number, and the code that they showed as they asked, where they showed one.
#[derive(Clone, Copy)]
struct Brings<'a> {
    /// The subject.
    subject: &'a str,
    /// The number of the member whose address it is.
    address: u8,
    /// The code.
    shown: Option<&'a InvitationCode>,
}

/// Returns the suite's issuer, whose subjects [`identity`] names.
fn issuer() -> Issuer {
    identity("any").issuer
}

/// Returns what an identity token of the suite's issuer claims at `now`, in answer to the request whose nonce is `nonce`, of its subject `subject`, whose verified address is that of the member numbered `address`.
pub(crate) fn claims(nonce: &Nonce, subject: &str, address: u8, now: Time) -> Claims {
    let expected = expected();
    Claims {
        issuer: expected.issuer,
        subject: Subject::read(subject).unwrap(),
        audiences: BTreeSet::from([expected.client]),
        authorised_party: None,
        issued: now,
        ends: now.plus_seconds(300),
        nonce: Some(nonce.clone()),
        address: ClaimedAddress::Verified(address_of(actor(address))),
        stated: BTreeMap::new(),
    }
}

/// Returns what the tests expect of a token: that it is of the suite's issuer, for the client `program`.
pub(crate) fn expected() -> Expected {
    Expected {
        issuer: issuer(),
        client: Client::read("program").unwrap(),
        required: Vec::new(),
    }
}

/// Returns 32 bytes that no other call here returns, from which a sign-in's secret is written: an organisation keeps each once.
fn drawn() -> [u8; 32] {
    static DRAWN: AtomicU8 = AtomicU8::new(0);
    [DRAWN.fetch_add(1, Ordering::Relaxed); 32]
}

/// Asks who signs in to `organisation`, in `unit`, by what `brings` says, all of it `seconds` after the suite's first instant.
async fn admitted_to(
    empty: &Empty,
    organisation: &OrganisationId,
    unit: Unit,
    brings: Brings<'_>,
    seconds: i64,
) -> Result<Result<(Unit, UnkeptSignIn), NotSignedIn>, Failure> {
    let draws = Draws {
        state: [1; 32],
        secret: [2; 32],
        nonce: [3; 32],
        verifier: [4; 32],
    };
    let now = at(seconds, 0);
    let asked = ask(organisation, brings.shown, &draws, now);
    let back = Return {
        state: asked.state,
        secret: Some(asked.secret),
    };
    let returned = asked.request.returned(Use::Unused, &back, now).unwrap();
    let claims = claims(&asked.nonce, brings.subject, brings.address, now);
    let store = empty.store_of(&ours());
    admitted(&store, unit, claims, &expected(), &returned, &drawn()).await
}

/// Signs in whoever brings `brings`, `seconds` after the suite's first instant, in a unit of its own, which is kept where they are signed in.
async fn signs_in(
    empty: &Empty,
    brings: Brings<'_>,
    seconds: i64,
) -> Result<SignedIn, NotSignedIn> {
    let unit = empty.begin_in(ours(), at(seconds, 0)).await;
    let judged = admitted_to(empty, &ours(), unit, brings, seconds).await;
    let (unit, unkept) = judged.unwrap()?;
    Ok(kept(empty, unit, unkept).await)
}

/// Keeps `unkept`, which is written in `unit`, and returns who is signed in by it.
async fn kept(empty: &Empty, unit: Unit, unkept: UnkeptSignIn) -> SignedIn {
    let owed = unkept.owed().cloned();
    let kept = unkept.keep(&empty.store_of(&ours()), unit).await.unwrap();
    (kept.member(), owed)
}

/// Returns what is answered to whoever is signed in as no member, for `why`.
fn refused(why: NotAdmitted) -> Result<SignedIn, NotSignedIn> {
    Err(why.into())
}

/// Returns what signs in the member numbered `n` for the first time.
fn first_time(n: u8) -> SignedIn {
    let owed = IdentityLinked {
        member: actor(n),
        issuer: issuer().as_str().to_owned(),
    };
    (actor(n), Some(owed))
}

/// Invites the member numbered `n` by `caller`, whom the policy does not list, at the suite's first instant, by a code written from 32 bytes that are each `random`, in a unit of its own, which is kept where they are invited; and returns the code.
async fn invites(
    empty: &Empty,
    caller: &Caller,
    n: u8,
    random: u8,
) -> Result<InvitationCode, NotInvited> {
    let (organisation, listed) = (ours(), BTreeMap::new());
    let asker = asker(&organisation, caller, &listed);
    let unit = empty.begin_in(ours(), at(0, 0)).await;
    let store = empty.store_of(&ours());
    let answer = invite(&store, unit, &asker, actor(n), &[random; 32]).await;
    let (unit, code) = answer.unwrap()?;
    empty.finish(unit).await;
    Ok(code)
}

/// Unbinds the member numbered `n` by `caller`, as [`invites`] invites one; and returns the code of their invitation, and the line that is owed.
pub(crate) async fn unbinds(
    empty: &Empty,
    caller: &Caller,
    n: u8,
    random: u8,
) -> Result<(InvitationCode, IdentityUnlinked), NotUnbound> {
    let (organisation, listed) = (ours(), BTreeMap::new());
    let asker = asker(&organisation, caller, &listed);
    let unit = empty.begin_in(ours(), at(0, 0)).await;
    let store = empty.store_of(&ours());
    let answer = unbind(&store, unit, &asker, actor(n), &[random; 32]).await;
    let (unit, code, owed) = answer.unwrap()?;
    empty.finish(unit).await;
    Ok((code, owed))
}

/// Returns where the binding of the member numbered `n` stands.
pub(crate) async fn standing(empty: &Empty, n: u8) -> Binding {
    let store = empty.store_of(&ours());
    let unit = empty.begin_in(ours(), at(0, 0)).await;
    let unit = store.lock_tokens(unit).await.unwrap();
    let (_, member) = store.of_member(unit, actor(n)).await.unwrap();
    member.unwrap().binding
}

/// A member who is invited is bound as they first sign in, by their address and the code of their last invitation together, before it ends; and is known by their identity from then on.
///
/// Scenario: the administrator invites the member who holds no grant, then invites them again, and invites the engineer, at 0 s; whoever has the first one's address signs in at 60 s with no code, then with the engineer's, then with that of their first invitation, then with that of their second; they sign in again at 120 s, with no code and the administrator's address; and the engineer signs in with their own code 604,800 s after the invitation, 7 days.
///
/// Expected behavior:
/// - with no code, with another's and with that of the first, they are refused as `Code`, and stay invited;
/// - with that of the second, they are signed in for the first time, with the line that is owed;
/// - from then on they are signed in as the same member, and no line is owed;
/// - the engineer is refused as `CodeEnded`.
#[tokio::test]
async fn an_invited_member_is_bound_by_their_address_and_their_code() {
    let empty = people().await;
    let admin = person(ADMIN);
    let earlier = invites(&empty, &admin, NOBODY, 1).await.unwrap();
    let code = invites(&empty, &admin, NOBODY, 2).await.unwrap();
    let another = invites(&empty, &admin, ENGINEER, 3).await.unwrap();
    let brings = |shown| Brings {
        subject: "nobody",
        address: NOBODY,
        shown,
    };

    let mut met = Vec::new();
    for shown in [None, Some(&another), Some(&earlier), Some(&code)] {
        met.push(signs_in(&empty, brings(shown), 60).await);
    }
    let elsewhere = Brings {
        address: ADMIN,
        ..brings(None)
    };
    met.push(signs_in(&empty, elsewhere, 120).await);
    let late = Brings {
        subject: "engineer",
        address: ENGINEER,
        shown: Some(&another),
    };
    met.push(signs_in(&empty, late, 604_800).await);
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            refused(NotAdmitted::Code),
            refused(NotAdmitted::Code),
            refused(NotAdmitted::Code),
            Ok(first_time(NOBODY)),
            Ok((actor(NOBODY), None)),
            refused(NotAdmitted::CodeEnded),
        ]
    );
}

/// An address that was given to someone else opens nothing: once its member is bound, whoever has it under another subject is refused, whatever code they show.
///
/// Scenario: the member who holds no grant is invited, and signs in; then whoever has their address signs in under another subject, with the same code; and the member signs in again.
///
/// Expected behavior:
/// - the other is refused as `BoundToAnother`;
/// - the member is bound to their own identity, and signed in by it.
#[tokio::test]
async fn an_address_under_another_subject_is_refused() {
    let empty = people().await;
    let code = invites(&empty, &person(ADMIN), NOBODY, 1).await.unwrap();
    let brings = |subject| Brings {
        subject,
        address: NOBODY,
        shown: Some(&code),
    };

    let mut met = Vec::new();
    for subject in ["nobody", "another", "nobody"] {
        met.push(signs_in(&empty, brings(subject), 60).await);
    }
    let stands = standing(&empty, NOBODY).await;
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Ok(first_time(NOBODY)),
            refused(NotAdmitted::BoundToAnother),
            Ok((actor(NOBODY), None)),
        ]
    );
    assert_eq!(stands, Binding::Bound(identity("nobody")));
}

/// A member who is unbound is invited again: the identity that they were bound to signs them in no more, nor does the code that first bound them, and by the new code they are bound to whichever identity brings it.
///
/// Scenario: the member who holds no grant is invited, and signs in; the administrator unbinds them; they sign in with no code, with the first code, and then, under another subject, with the new one; and last under the first subject, with the new code.
///
/// Expected behavior:
/// - the unbinding answers a new code, and the line that is owed, which names the member and the issuer;
/// - with no code and with the first, they are refused as `Code`;
/// - with the new one, they are signed in for the first time, under the other subject;
/// - the first subject is refused as `BoundToAnother`.
#[tokio::test]
async fn an_unbound_member_signs_in_only_by_the_new_code() {
    let empty = people().await;
    let admin = person(ADMIN);
    let first = invites(&empty, &admin, NOBODY, 1).await.unwrap();
    let brings = |subject, shown| Brings {
        subject,
        address: NOBODY,
        shown,
    };
    let signed_in = signs_in(&empty, brings("nobody", Some(&first)), 60).await;

    let (new, owed) = unbinds(&empty, &admin, NOBODY, 2).await.unwrap();
    let mut met = Vec::new();
    for (subject, shown) in [
        ("nobody", None),
        ("nobody", Some(&first)),
        ("another", Some(&new)),
        ("nobody", Some(&new)),
    ] {
        met.push(signs_in(&empty, brings(subject, shown), 60).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(signed_in, Ok(first_time(NOBODY)));
    assert_eq!(new, Invitation::made(&[2; 32], at(0, 0)).1);
    let unlinked = IdentityUnlinked {
        member: actor(NOBODY),
        issuer: issuer().as_str().to_owned(),
    };
    assert_eq!(owed, unlinked);
    assert_eq!(
        met,
        [
            refused(NotAdmitted::Code),
            refused(NotAdmitted::Code),
            Ok(first_time(NOBODY)),
            refused(NotAdmitted::BoundToAnother),
        ]
    );
}

/// Whoever is not permitted `member.manage` at the organisation neither invites a member nor unbinds one, a laptop's token among them, whoever holds it; and is refused before the store is asked for the member, so that they do not learn who is one.
///
/// Scenario: the member who holds no grant is bound; the maintainer of a board, the engineer of a board, the maintainer of every board, the member who holds no grant, and the administrator by their laptop each invite the engineer, who was not invited, and the actor 9, who is no member, and unbind the bound member and the actor 9.
///
/// Expected behavior:
/// - each is refused by the check, for the actor who is no member as for the member: a person at the step `given`, and the laptop at the `ceiling`;
/// - the engineer is not invited, and the bound member is bound, as before.
#[tokio::test]
async fn whoever_may_not_manage_members_neither_invites_nor_unbinds() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let laptop = Caller::Laptop {
        actor: actor(ADMIN),
        role: Role::Owner,
    };

    let mut met = Vec::new();
    for caller in [
        person(MAINTAINER),
        person(ENGINEER),
        person(EVERY_BOARDS),
        person(NOBODY),
        laptop,
    ] {
        let mut steps = Vec::new();
        for n in [ENGINEER, 9] {
            steps.push(match invites(&empty, &caller, n, 1).await {
                Err(NotInvited::Refused(refused)) => Some(refused.step),
                Ok(_) | Err(NotInvited::NoMember | NotInvited::Bound) => None,
            });
        }
        for n in [NOBODY, 9] {
            steps.push(match unbinds(&empty, &caller, n, 1).await {
                Err(NotUnbound::Refused(refused)) => Some(refused.step),
                Ok(_) | Err(NotUnbound::NoMember | NotUnbound::NotBound) => None,
            });
        }
        met.push(steps);
    }
    let after = [
        standing(&empty, ENGINEER).await,
        standing(&empty, NOBODY).await,
    ];
    empty.remove().await.unwrap();

    let given = [Some(Step::Given); 4];
    let ceiling = [Some(Step::Ceiling); 4];
    assert_eq!(met, [given, given, given, given, ceiling]);
    let nobody = Binding::Bound(identity("nobody"));
    assert_eq!(after, [Binding::Uninvited, nobody]);
}

/// A member who is bound is not invited, one who is not bound is not unbound, and whoever is no member is neither; and each leaves what was kept as it was.
///
/// Scenario: the member who holds no grant is bound, and the engineer is invited; the administrator invites the bound member and the actor 9, who is no member, and unbinds the engineer, the maintainer, who was not invited, and the actor 9; and the first two are read.
///
/// Expected behavior:
/// - the bound member is not invited, as `Bound`, nor the actor 9, as `NoMember`;
/// - neither the engineer nor the maintainer is unbound, as `NotBound`, nor the actor 9, as `NoMember`;
/// - the first is bound and the engineer invited, by the invitation that was made, as before.
#[tokio::test]
async fn a_bound_member_and_whoever_is_no_member_are_not_invited() {
    let empty = people().await;
    let admin = person(ADMIN);
    let made = Invitation::made(&[1; 32], at(0, 0)).0;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    invited(&empty, &ours(), actor(ENGINEER), &made).await;

    let mut not_invited = Vec::new();
    for n in [NOBODY, 9] {
        not_invited.push(invites(&empty, &admin, n, 2).await);
    }
    let mut not_unbound = Vec::new();
    for n in [ENGINEER, MAINTAINER, 9] {
        not_unbound.push(unbinds(&empty, &admin, n, 2).await);
    }
    let after = [
        standing(&empty, NOBODY).await,
        standing(&empty, ENGINEER).await,
    ];
    empty.remove().await.unwrap();

    assert_eq!(
        not_invited,
        [Err(NotInvited::Bound), Err(NotInvited::NoMember)]
    );
    assert_eq!(
        not_unbound,
        [
            Err(NotUnbound::NotBound),
            Err(NotUnbound::NotBound),
            Err(NotUnbound::NoMember),
        ]
    );
    let nobody = Binding::Bound(identity("nobody"));
    assert_eq!(after, [nobody, Binding::Invited(made)]);
}

/// Signs the member who holds no grant in for the first time, invited and with their address and code, under the subject `first`, in a unit that is kept only once another, under the subject `second`, waits for it; and returns what each is answered, and where the binding stands after both.
async fn at_once(first: &str, second: &str) -> ([Result<SignedIn, NotSignedIn>; 2], Binding) {
    let empty = people().await;
    let code = invites(&empty, &person(ADMIN), NOBODY, 1).await.unwrap();
    let brings = |subject| Brings {
        subject,
        address: NOBODY,
        shown: Some(&code),
    };
    let unit = empty.begin_in(ours(), at(60, 0)).await;
    let judged = admitted_to(&empty, &ours(), unit, brings(first), 60).await;
    let (holding, unkept) = judged.unwrap().unwrap();

    let (waited, held) = empty
        .both(signs_in(&empty, brings(second), 60), async {
            empty.waiting().await;
            kept(&empty, holding, unkept).await
        })
        .await;
    let stands = standing(&empty, NOBODY).await;
    empty.remove().await.unwrap();
    ([Ok(held), waited], stands)
}

/// Of two who first sign in as one member at once, under two identities, one is bound and the other refused: the second waits for the first, and is judged on what it kept.
///
/// Scenario: a member is invited; whoever has their address and their code signs in under one subject, in a unit that is not finished; another who has both signs in under another subject, and waits; the first unit is kept.
///
/// Expected behavior:
/// - the first is signed in, and bound;
/// - the second is refused as `BoundToAnother`;
/// - the member is bound to the first's identity.
#[tokio::test]
async fn of_two_identities_that_first_sign_in_at_once_one_is_bound_and_the_other_refused() {
    let (met, stands) = at_once("first", "second").await;

    assert_eq!(
        met,
        [Ok(first_time(NOBODY)), refused(NotAdmitted::BoundToAnother)]
    );
    assert_eq!(stands, Binding::Bound(identity("first")));
}

/// An identity that first signs in twice at once, as where a person pressed twice, is bound once: the second waits for the first, and is signed in as the member who is bound to it.
///
/// Scenario: a member is invited, and signs in with their address and their code in a unit that is not finished; the same person signs in again, and waits; the first unit is kept.
///
/// Expected behavior:
/// - both are signed in as the member, and a line is owed for the first alone;
/// - the member is bound to the identity.
#[tokio::test]
async fn an_identity_that_first_signs_in_twice_at_once_is_bound_once() {
    let (met, stands) = at_once("nobody", "nobody").await;

    assert_eq!(met, [Ok(first_time(NOBODY)), Ok((actor(NOBODY), None))]);
    assert_eq!(stands, Binding::Bound(identity("nobody")));
}

/// Whoever asked to sign in to another organisation than the store's is misused, and is signed in to neither: a request is judged in the organisation that it names alone.
///
/// Scenario: the member who holds no grant is bound to an identity; a request that names `beta`, whose claims prove that identity, is judged on the store of `test`, in a unit of it.
///
/// Expected behavior:
/// - the call fails as `Misused`, in the place of an answer.
#[tokio::test]
async fn a_request_that_names_another_organisation_is_misused() {
    let empty = people().await;
    bound(&empty, &ours(), actor(NOBODY), &identity("nobody")).await;
    let brings = Brings {
        subject: "nobody",
        address: NOBODY,
        shown: None,
    };

    let unit = empty.begin_in(ours(), at(60, 0)).await;
    let judged = admitted_to(&empty, &organisation("beta"), unit, brings, 60).await;
    let failed = judged.err();
    empty.remove().await.unwrap();

    assert!(matches!(failed, Some(Failure::Misused(_))), "{failed:?}");
}
