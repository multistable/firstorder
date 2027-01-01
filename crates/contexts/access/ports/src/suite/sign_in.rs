// SPDX-License-Identifier: Apache-2.0
//! The clauses of signing in: a member is found by the identity that they are bound to and by their address, in an organisation that stands, and in the store's own alone; what is kept of them is an invitation or a binding, the last one in place of the one before; an identity is one member's; and each is read and kept under the tokens' lock. The clause of who may have either is in a file of its own.

mod persons;

use access_domain::Email;
use access_domain::sign_in::{Binding, Identity, Invitation, Issuer, Member, Subject};
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, address_of, at, case, email, members, organisation, sure,
};
use crate::{Failure, SignIns, Store};

pub use persons::whoever_is_no_person_is_neither_invited_nor_bound;

/// Returns the identity of the subject `subject` at the suite's issuer, `https://issuer.example`. A store's own tests take it too, and those of the layers above.
#[must_use]
pub fn identity(subject: &str) -> Identity {
    known_by("https://issuer.example", subject)
}

/// Returns the identity of the subject `subject` at the issuer `issuer`.
fn known_by(issuer: &str, subject: &str) -> Identity {
    Identity {
        issuer: sure(Issuer::read(issuer), "an issuer"),
        subject: sure(Subject::read(subject), "a subject"),
    }
}

/// Returns the invitation whose code is written from 32 bytes that are each `n`, made a microsecond after 0 s, so that a store that drops what is less than a second does not read it back. A store's own tests take it too.
#[must_use]
pub fn invitation(n: u8) -> Invitation {
    Invitation::made(&[n; 32], at(0, 1)).0
}

/// Keeps `member`, a member of the organisation `id`, as invited by `invitation`, in place of whatever was kept of them, in a unit of its own, which is kept. A store's own tests take it too, and those of the layers above.
///
/// # Panics
///
/// Where the store does not keep it, as an assertion does.
pub async fn invited<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    member: ActorId,
    invitation: &Invitation,
) {
    let binding = Binding::Invited(invitation.clone());
    let refused = kept(stores, id, member, &binding).await;
    assert_eq!(refused, None, "the invitation is kept");
}

/// Keeps `member`, a member of the organisation `id`, as bound to `identity`, as [`invited`] keeps one who is invited. A store's own tests take it too, and those of the layers above.
///
/// # Panics
///
/// Where the store does not keep it, as an assertion does.
pub async fn bound<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    member: ActorId,
    identity: &Identity,
) {
    let binding = Binding::Bound(identity.clone());
    let refused = kept(stores, id, member, &binding).await;
    assert_eq!(refused, None, "the binding is kept");
}

/// Keeps `binding` as that of `member` in the organisation `id`, in a unit of its own, a second after the suite's first instant, that has locked the tokens, and which is kept; or returns why the store did not keep it.
pub(super) async fn kept<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    member: ActorId,
    binding: &Binding,
) -> Option<Failure> {
    kept_at(stores, id, 1, member, binding).await
}

/// Keeps `binding` as [`kept`] does, `seconds` after the suite's first instant.
async fn kept_at<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    seconds: i64,
    member: ActorId,
    binding: &Binding,
) -> Option<Failure> {
    let unit = locked(stores, id, seconds).await;
    match stores
        .store_of(id)
        .keep_binding(unit, member, binding)
        .await
    {
        Ok(unit) => {
            stores.finish(unit).await;
            None
        }
        Err(failure) => Some(failure),
    }
}

/// Returns a unit of the organisation `id`, `seconds` after the suite's first instant, that has locked the tokens.
async fn locked<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    seconds: i64,
) -> <S::Store as Store>::Unit {
    let unit = stores.begin_in(id.clone(), at(seconds, 0)).await;
    sure(stores.store_of(id).lock_tokens(unit).await, "lock_tokens")
}

/// Returns the member who is the actor numbered `n` in the organisation `id`, as the store reads them.
pub(super) async fn read<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    n: u8,
) -> Result<Option<Member>, Failure> {
    let unit = locked(stores, id, 1).await;
    let read = stores.store_of(id).of_member(unit, actor(n)).await;
    read.map(|(_, member)| member)
}

/// Returns the members of the organisation `id` among whom the store looks for whoever signs in by `identity`, with `address` where there is one.
pub(super) async fn found<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    identity: &Identity,
    address: Option<&Email>,
) -> Result<Vec<Member>, Failure> {
    let unit = locked(stores, id, 1).await;
    let found = stores
        .store_of(id)
        .signing_in(unit, identity, address)
        .await;
    found.map(|(_, members)| members)
}

/// Returns the member who is the actor numbered `n`, whose binding stands as `binding` says.
fn member(n: u8, binding: Binding) -> Member {
    Member {
        actor: actor(n),
        address: address_of(actor(n)),
        binding,
    }
}

/// A binding takes the place of the invitation that it was made by: the member is read as bound, and holds no invitation any more.
///
/// Scenario: Grace, a member, is invited, and read; then, in a unit a second later, so that the two have two times, she is kept as bound to an identity, and read.
///
/// Expected behavior:
/// - she is first read as invited, by the invitation as it was made, its end to the microsecond;
/// - then as bound to that identity.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_binding_takes_the_place_of_the_invitation<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;
    invited(stores, &acme, actor(1), &invitation(1)).await;

    let before = read(stores, &acme, 1).await;
    let binding = Binding::Bound(identity("grace"));
    let refused = kept_at(stores, &acme, 2, actor(1), &binding).await;
    let after = read(stores, &acme, 1).await;

    assert_eq!(before, Ok(Some(member(1, Binding::Invited(invitation(1))))));
    assert_eq!(refused, None);
    assert_eq!(
        after,
        Ok(Some(member(1, Binding::Bound(identity("grace")))))
    );
}

/// An invitation takes the place of what was kept of its member before, whose code opens nothing from then on: of an earlier invitation, and of a binding, by which they are then found no more.
///
/// Scenario: Grace, a member, is invited, and then invited again; Ada, a member, is bound to an identity, and then invited; both are read, and Ada's identity is looked for with no address.
///
/// Expected behavior:
/// - each is read as invited, by the last invitation alone;
/// - nobody is found by the identity that Ada was bound to.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_later_invitation_takes_the_place_of_the_one_before<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1), actor(2)]).await;
    invited(stores, &acme, actor(1), &invitation(1)).await;
    bound(stores, &acme, actor(2), &identity("ada")).await;

    invited(stores, &acme, actor(1), &invitation(2)).await;
    invited(stores, &acme, actor(2), &invitation(3)).await;
    let grace = read(stores, &acme, 1).await;
    let ada = read(stores, &acme, 2).await;
    let by_identity = found(stores, &acme, &identity("ada"), None).await;

    assert_eq!(grace, Ok(Some(member(1, Binding::Invited(invitation(2))))));
    assert_eq!(ada, Ok(Some(member(2, Binding::Invited(invitation(3))))));
    assert_eq!(by_identity, Ok(vec![]));
}

/// A member is found by the identity that they are bound to, whatever address is asked beside it, and by their address, whether or not they are bound or were invited; and nobody else is, nor an actor who is no member.
///
/// Scenario: Grace, Ada and Alan are members, whose actors are 1, 2 and 3: Grace is bound to the identity of the subject `grace`, Ada is invited, and Alan is neither; Barbara's actor 4 is kept, and is no member. Whoever signs in is looked for by an identity and an address: Grace's identity with none, with hers, and with Ada's; the subject `ada`, whom nobody is bound to, with Ada's, and with none; the subject `alan` with Alan's; the subject `barbara` with Barbara's; and the subject `grace` of another issuer with none. Then each of the four is read by their actor.
///
/// Expected behavior:
/// - Grace is found by her identity each time, once, and Ada beside her where hers is the address;
/// - Ada and Alan are found by their addresses alone, as invited and as uninvited;
/// - nobody is found by Barbara's address, nor by an identity that nobody is bound to, the same subject of another issuer among them;
/// - by their actors, the three are read as they were found, and Barbara is none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_member_is_found_by_their_identity_and_by_their_address<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1), actor(2), actor(3)]).await;
    bound(stores, &acme, actor(1), &identity("grace")).await;
    invited(stores, &acme, actor(2), &invitation(2)).await;
    let unit = stores.begin(at(0, 0)).await;
    let barbara = address_of(actor(4));
    let (unit, _) = sure(
        stores.store().actor(unit, &barbara, actor(4)).await,
        "actor",
    );
    stores.finish(unit).await;

    let mut met = Vec::new();
    for (whose, address) in [
        (identity("grace"), None),
        (identity("grace"), Some(1)),
        (identity("grace"), Some(2)),
        (identity("ada"), Some(2)),
        (identity("ada"), None),
        (identity("alan"), Some(3)),
        (identity("barbara"), Some(4)),
        (known_by("https://other.example", "grace"), None),
    ] {
        let address = address.map(|n| address_of(actor(n)));
        met.push(found(stores, &acme, &whose, address.as_ref()).await);
    }
    let mut by_actor = Vec::new();
    for n in 1..=4 {
        by_actor.push(read(stores, &acme, n).await);
    }

    let grace = member(1, Binding::Bound(identity("grace")));
    let ada = member(2, Binding::Invited(invitation(2)));
    let alan = member(3, Binding::Uninvited);
    assert_eq!(
        met,
        [
            vec![grace.clone()],
            vec![grace.clone()],
            vec![grace.clone(), ada.clone()],
            vec![ada.clone()],
            vec![],
            vec![alan.clone()],
            vec![],
            vec![],
        ]
        .map(Ok)
    );
    assert_eq!(by_actor, [Some(grace), Some(ada), Some(alan), None].map(Ok));
}

/// An identity is bound to one member of an organisation at most: a second binding to it is `Corrupt`, and changes nothing; and the same subject of another issuer is another identity.
///
/// Scenario: Grace and Ada are members; Grace is bound to an identity, and Ada is invited; Ada is kept as bound to Grace's identity, and read; then she is kept as bound to the same subject of another issuer, and both are read.
///
/// Expected behavior:
/// - the first of Ada's bindings is `Corrupt`, and leaves her invited;
/// - the second is kept, and Grace is bound as she was.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_identity_is_bound_to_one_member_alone<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1), actor(2)]).await;
    bound(stores, &acme, actor(1), &identity("grace")).await;
    invited(stores, &acme, actor(2), &invitation(2)).await;
    let elsewhere = known_by("https://other.example", "grace");

    let refused = kept(stores, &acme, actor(2), &Binding::Bound(identity("grace"))).await;
    let left = read(stores, &acme, 2).await;
    let other = kept(stores, &acme, actor(2), &Binding::Bound(elsewhere.clone())).await;
    let both = [read(stores, &acme, 1).await, read(stores, &acme, 2).await];

    assert_eq!(case(refused.as_ref()), Some("Corrupt"), "{refused:?}");
    assert_eq!(left, Ok(Some(member(2, Binding::Invited(invitation(2))))));
    assert_eq!(other, None);
    let grace = member(1, Binding::Bound(identity("grace")));
    let ada = member(2, Binding::Bound(elsewhere));
    assert_eq!(both, [grace, ada].map(|member| Ok(Some(member))));
}

/// The members are read, and a binding kept, only in a unit that has locked the tokens: each is misused in another, by a sentence that names the call that locks them, and changes nothing.
///
/// Scenario: Grace, a member, is invited; three units that have locked nothing look for whoever signs in by her address, read her by her actor, and keep her as bound to an identity; she is then read in a unit that has locked the tokens.
///
/// Expected behavior:
/// - each of the three is `Misused`, and its sentence names `lock_tokens`;
/// - she is invited, as before.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_binding_read_or_kept_without_the_tokens_lock_is_misused<S: Stores>(stores: &S) {
    let (acme, store) = (organisation(ORGANISATION), stores.store());
    members(stores, &acme, &[actor(1)]).await;
    invited(stores, &acme, actor(1), &invitation(1)).await;
    let (grace, address) = (identity("grace"), address_of(actor(1)));
    let begun = || stores.begin(at(1, 0));

    let looked = store
        .signing_in(begun().await, &grace, Some(&address))
        .await
        .err();
    let of_member = store.of_member(begun().await, actor(1)).await.err();
    let binding = Binding::Bound(grace);
    let kept = store
        .keep_binding(begun().await, actor(1), &binding)
        .await
        .err();
    let after = read(stores, &acme, 1).await;

    for misused in [looked, of_member, kept] {
        assert!(
            matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_tokens`")),
            "{misused:?}"
        );
    }
    assert_eq!(after, Ok(Some(member(1, Binding::Invited(invitation(1))))));
}

/// A binding of one organisation is not found under another, nor is a member: what is kept of an actor in one says nothing of the actor of the same id in another, and one identity is bound in each apart.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, the actor 2 of `acme` alone, and the actor 3 of both, by another address in each; in `acme`, the first is bound to an identity, and in `beta` invited; in `beta`, whoever signs in is looked for by that identity with no address, then by an identity that nobody is bound to with the address that the actor 3 has in `acme`, then with the one that they have in `beta`, and the first two actors are read; the actor 1 of `beta` is then kept as bound to the identity that the one of `acme` is bound to, and read in both.
///
/// Expected behavior:
/// - in `beta`, nobody is found by the identity, nor by the address of `acme`, and the actor 3 is found by that of `beta`; the actor 1 is invited, and the actor 2 is no member;
/// - the binding in `beta` is kept, and the actor 1 is then bound to that identity in each.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_binding_is_not_found_under_another_organisation<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1), actor(2), actor(3)]).await;
    members(stores, &beta, &[actor(1)]).await;
    let (theirs_in_acme, theirs_in_beta) = (address_of(actor(3)), email("alan@example.com"));
    let (store, unit) = (
        stores.store_of(&beta),
        stores.begin_in(beta.clone(), at(0, 0)).await,
    );
    let (unit, _) = sure(store.actor(unit, &theirs_in_beta, actor(3)).await, "actor");
    stores.finish(unit).await;
    stores.members_in(&beta, &[actor(3)]).await;
    bound(stores, &acme, actor(1), &identity("grace")).await;
    invited(stores, &beta, actor(1), &invitation(1)).await;

    let by_identity = found(stores, &beta, &identity("grace"), None).await;
    let mut by_address = Vec::new();
    for address in [&theirs_in_acme, &theirs_in_beta] {
        by_address.push(found(stores, &beta, &identity("alan"), Some(address)).await);
    }
    let theirs = [read(stores, &beta, 1).await, read(stores, &beta, 2).await];
    let refused = kept(stores, &beta, actor(1), &Binding::Bound(identity("grace"))).await;
    let each = [read(stores, &acme, 1).await, read(stores, &beta, 1).await];

    assert_eq!(by_identity, Ok(vec![]));
    let alan = Member {
        address: theirs_in_beta,
        ..member(3, Binding::Uninvited)
    };
    assert_eq!(by_address, [vec![], vec![alan]].map(Ok));
    let waiting = member(1, Binding::Invited(invitation(1)));
    assert_eq!(theirs, [Some(waiting), None].map(Ok));
    assert_eq!(refused, None);
    let grace = member(1, Binding::Bound(identity("grace")));
    assert_eq!(each, [Ok(Some(grace.clone())), Ok(Some(grace))]);
}

/// The members of an organisation that was removed are not found, whether they were bound or invited, by their identity, their address or their actor; and the removal of another organisation changes nothing.
///
/// Scenario: in `acme`, Grace is bound to an identity and Ada is invited; `beta` is kept, and then marked removed; whoever signs in to `acme` is looked for by Grace's identity and Ada's address, and Ada is read by her actor; then `acme` is marked removed, and the two are asked again.
///
/// Expected behavior:
/// - with `beta` removed, both are found, and Ada is read;
/// - with `acme` removed, nobody is.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_removed_organisations_members_are_not_found<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1), actor(2)]).await;
    members(stores, &beta, &[]).await;
    bound(stores, &acme, actor(1), &identity("grace")).await;
    invited(stores, &acme, actor(2), &invitation(2)).await;
    let (whose, address) = (identity("grace"), address_of(actor(2)));

    let mut met = Vec::new();
    for removed in [&beta, &acme] {
        stores.removed(removed).await;
        met.push((
            found(stores, &acme, &whose, Some(&address)).await,
            read(stores, &acme, 2).await,
        ));
    }

    let grace = member(1, Binding::Bound(whose));
    let ada = member(2, Binding::Invited(invitation(2)));
    assert_eq!(
        met,
        [
            (Ok(vec![grace, ada.clone()]), Ok(Some(ada))),
            (Ok(vec![]), Ok(None)),
        ]
    );
}

/// An invitation or a binding is a member's: one kept for an actor who is no member is `Corrupt`, and keeps nothing.
///
/// Scenario: the actor 1 is a member of `acme`, and no unit kept the actor 9; the actor 9 is kept as invited, and then as bound to an identity; then whoever signs in is looked for by that identity.
///
/// Expected behavior:
/// - each keeping is `Corrupt`;
/// - nobody is found.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_binding_of_whoever_is_no_member_is_corrupt<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;

    let mut met = Vec::new();
    for binding in [
        Binding::Invited(invitation(1)),
        Binding::Bound(identity("nobody")),
    ] {
        met.push(kept(stores, &acme, actor(9), &binding).await);
    }
    let by_identity = found(stores, &acme, &identity("nobody"), None).await;

    let cases: Vec<_> = met.iter().map(|failure| case(failure.as_ref())).collect();
    assert_eq!(cases, [Some("Corrupt"); 2], "{met:?}");
    assert_eq!(by_identity, Ok(vec![]));
}

/// What is kept of a member is replaced and never taken away: to keep them as uninvited is misused, and leaves them as they were.
///
/// Scenario: Grace, a member, is bound to an identity; a unit that has locked the tokens keeps her as uninvited; she is read.
///
/// Expected behavior:
/// - the keeping is `Misused`;
/// - she is bound, as before.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_member_kept_as_uninvited_is_misused<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;
    bound(stores, &acme, actor(1), &identity("grace")).await;

    let refused = kept(stores, &acme, actor(1), &Binding::Uninvited).await;
    let after = read(stores, &acme, 1).await;

    assert_eq!(case(refused.as_ref()), Some("Misused"), "{refused:?}");
    assert_eq!(
        after,
        Ok(Some(member(1, Binding::Bound(identity("grace")))))
    );
}

/// A unit says its one time, by which who signs in is judged, to the microsecond, and whatever it has locked.
///
/// Scenario: a unit whose time is 3 s and 5 microseconds is asked for it before it locks the tokens, and again once it has.
///
/// Expected behavior:
/// - each answer is that time.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_says_its_one_time<S: Stores>(stores: &S) {
    let store = stores.store();
    let unit = stores.begin(at(3, 5)).await;

    let (unit, before) = sure(store.now(unit).await, "now");
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let (_, after) = sure(store.now(unit).await, "now");

    assert_eq!([before, after], [at(3, 5); 2]);
}
