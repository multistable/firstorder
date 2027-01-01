// SPDX-License-Identifier: Apache-2.0
//! The clauses of a browser's sign-in: it is its member's until it has gone unused for twelve hours, by the database's clock, is signed out of, or every one of its member's is ended; it is kept for a member alone, and, with every ending of a member's, under the tokens' lock; and it is found under no other organisation, and under none that was removed.

use std::collections::{BTreeMap, BTreeSet};

use access_domain::sign_in::{
    Binding, ClaimedAddress, Claims, Client, Expected, Member, Return, SignIn, SignInSecret, Use,
    admit, judge,
};
use jiff::Timestamp;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;

use crate::suite::given::{
    ORGANISATION, OTHER, actor, address_of, at, case, members, organisation, sure,
};
use crate::suite::{Stores, asking, identity};
use crate::{Failure, SignIns, Store};

/// Returns a browser's sign-in for the member who is the actor `member`, and its secret, written from 32 bytes that are each `n`: made as the domain alone makes one, of a request that its own browser returned, of what an identity token proved, and of a member who is bound to that identity.
pub(super) fn sign_in(member: ActorId, n: u8) -> (SignIn, SignInSecret) {
    let asked = asking(&organisation(ORGANISATION), 1);
    let back = Return {
        state: asked.state,
        secret: Some(asked.secret),
    };
    let returned = sure(
        asked.request.returned(Use::Unused, &back, at(1, 0)),
        "a return",
    );
    let whose = identity("grace");
    let client = sure(Client::read("program"), "a client");
    let claims = Claims {
        issuer: whose.issuer.clone(),
        subject: whose.subject.clone(),
        audiences: BTreeSet::from([client.clone()]),
        authorised_party: None,
        issued: at(1, 0),
        ends: at(2, 0),
        nonce: Some(asked.nonce),
        address: ClaimedAddress::Unsaid,
        stated: BTreeMap::new(),
    };
    let expected = Expected {
        issuer: whose.issuer.clone(),
        client,
        required: Vec::new(),
    };
    let proven = sure(judge(claims, &expected, &returned, at(1, 0)), "the claims");
    let theirs = Member {
        actor: member,
        address: address_of(member),
        binding: Binding::Bound(whose),
    };
    let admitted = sure(
        admit(&proven, &returned, &[theirs], at(1, 0)),
        "a bound member",
    );
    SignIn::made(&[n; 32], &admitted)
}

/// Returns the instant `seconds` before the database's clock, as a unit of the organisation `id` reads it.
pub(super) async fn ago<S: Stores>(stores: &S, id: &OrganisationId, seconds: i64) -> Time {
    let unit = stores.begin_by_clock(id.clone()).await;
    let (_, now) = sure(stores.store_of(id).now(unit).await, "now");
    let then = Timestamp::from(now).as_microsecond() - seconds * 1_000_000;
    sure(Timestamp::from_microsecond(then), "an instant").into()
}

/// Keeps a browser's sign-in of `member` in the organisation `id`, whose secret is written from 32 bytes that are each `n`, in a unit of its own whose time is `made`, which has locked the tokens and is kept; or returns why the store did not keep it.
pub(super) async fn kept<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    made: Time,
    member: ActorId,
    n: u8,
) -> Result<SignInSecret, Failure> {
    let store = stores.store_of(id);
    let (sign_in, secret) = sign_in(member, n);
    let unit = stores.begin_in(id.clone(), made).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let unit = store.keep_sign_in(unit, &sign_in).await?;
    stores.finish(unit).await;
    Ok(secret)
}

/// Keeps a browser's sign-in of `member` in the organisation `id`, made `seconds` before the database's clock, and never used since, whose secret is written from 32 bytes that are each `n`, and returns that secret. A store's own tests take it too.
///
/// # Panics
///
/// Where the store does not keep it, as an assertion does.
pub async fn signed_in<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    seconds: i64,
    member: ActorId,
    n: u8,
) -> SignInSecret {
    let made = ago(stores, id, seconds).await;
    sure(kept(stores, id, made, member, n).await, "keep_sign_in")
}

/// Returns whose the sign-in of `secret` is in the organisation `id`, as the store finds it. A store's own tests take it too.
///
/// # Panics
///
/// Where the store fails, as an assertion does.
pub async fn known_as<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    secret: &SignInSecret,
) -> Option<ActorId> {
    let found = stores.store_of(id).sign_in(secret.digest()).await;
    sure(found, "sign_in")
}

/// Ends the sign-in of `secret` in the organisation `id`, in a unit of its own, which is kept.
pub(super) async fn signed_out<S: Stores>(stores: &S, id: &OrganisationId, secret: &SignInSecret) {
    let unit = stores.begin_in(id.clone(), at(0, 0)).await;
    let ended = stores.store_of(id).end_sign_in(unit, secret.digest()).await;
    stores.finish(sure(ended, "end_sign_in")).await;
}

/// Ends every sign-in of `member` in the organisation `id`, in a unit of its own, which has locked the tokens and is kept.
async fn every_one_ended<S: Stores>(stores: &S, id: &OrganisationId, member: ActorId) {
    let store = stores.store_of(id);
    let unit = stores.begin_in(id.clone(), at(0, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let ended = store.end_sign_ins(unit, member).await;
    stores.finish(sure(ended, "end_sign_ins")).await;
}

/// A browser's sign-in is its member's until it has gone unused for twelve hours, by the database's clock, and nobody's from then on.
///
/// Scenario: Grace, a member, signed in from one browser twelve hours ago, from a second five minutes later, and from a third now, and none was used since; each is looked for by its secret, and so is one that was never kept.
///
/// Expected behavior:
/// - the first is found no more;
/// - the second and the third are hers;
/// - the one that was never kept is not found.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_unused_for_twelve_hours_is_not_found<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;
    let mut secrets = Vec::new();
    for (n, seconds) in [(1, 43_200), (2, 42_900), (3, 0)] {
        secrets.push(signed_in(stores, &acme, seconds, actor(1), n).await);
    }
    secrets.push(sign_in(actor(1), 4).1);

    let mut found = Vec::new();
    for secret in &secrets {
        found.push(known_as(stores, &acme, secret).await);
    }

    assert_eq!(found, [None, Some(actor(1)), Some(actor(1)), None]);
}

/// A sign-in ends when it is signed out of, at once, and no other does, its own member's among them; and to sign out of one that has ended is no failure.
///
/// Scenario: Grace signed in from two browsers, and Ada from one; the first of Grace's is signed out of, twice; the three are then looked for.
///
/// Expected behavior:
/// - the first of Grace's is found no more;
/// - her second is hers, and Ada's is Ada's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_ends_when_it_is_signed_out_of_and_no_other_does<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1), actor(2)]).await;
    let first = signed_in(stores, &acme, 0, actor(1), 1).await;
    let second = signed_in(stores, &acme, 0, actor(1), 2).await;
    let ada = signed_in(stores, &acme, 0, actor(2), 3).await;

    signed_out(stores, &acme, &first).await;
    signed_out(stores, &acme, &first).await;
    let mut found = Vec::new();
    for secret in [&first, &second, &ada] {
        found.push(known_as(stores, &acme, secret).await);
    }

    assert_eq!(found, [None, Some(actor(1)), Some(actor(2))]);
}

/// Every sign-in of a member ends at once, from whichever browser, and nobody else's does.
///
/// Scenario: Grace signed in from two browsers, and Ada from one; every one of Grace's is ended; the three are then looked for.
///
/// Expected behavior:
/// - neither of Grace's is found;
/// - Ada's is Ada's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_sign_in_of_a_member_ends_at_once<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1), actor(2)]).await;
    let first = signed_in(stores, &acme, 0, actor(1), 1).await;
    let second = signed_in(stores, &acme, 0, actor(1), 2).await;
    let ada = signed_in(stores, &acme, 0, actor(2), 3).await;

    every_one_ended(stores, &acme, actor(1)).await;
    let mut found = Vec::new();
    for secret in [&first, &second, &ada] {
        found.push(known_as(stores, &acme, secret).await);
    }

    assert_eq!(found, [None, None, Some(actor(2))]);
}

/// A sign-in of one organisation is not found under another, and nothing there ends it, though the two have a member of one id.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and signed in to `acme` from one browser; in `beta`, that sign-in is looked for, and signed out of, and every sign-in of the actor 1 is ended; it is then looked for in `acme`.
///
/// Expected behavior:
/// - in `beta`, it is not found;
/// - in `acme`, it is still the actor 1's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_is_not_found_under_another_organisation<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1)]).await;
    members(stores, &beta, &[actor(1)]).await;
    let secret = signed_in(stores, &acme, 0, actor(1), 1).await;

    let elsewhere = known_as(stores, &beta, &secret).await;
    signed_out(stores, &beta, &secret).await;
    let after_one = known_as(stores, &acme, &secret).await;
    every_one_ended(stores, &beta, actor(1)).await;
    let after_all = known_as(stores, &acme, &secret).await;

    assert_eq!(elsewhere, None);
    assert_eq!([after_one, after_all], [Some(actor(1)); 2]);
}

/// The sign-ins of an organisation that was removed are not found, as one that was never kept is not; and the removal of another organisation changes nothing.
///
/// Scenario: Grace signed in to `acme` from one browser, and `beta` stands beside it; `beta` is marked removed, and the sign-in is looked for in `acme`; then `acme` is, and it is looked for again.
///
/// Expected behavior:
/// - with `beta` removed, the sign-in is Grace's;
/// - with `acme` removed, it is not found.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_removed_organisations_sign_ins_are_not_found<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1)]).await;
    members(stores, &beta, &[]).await;
    let secret = signed_in(stores, &acme, 0, actor(1), 1).await;

    let mut found = Vec::new();
    for removed in [&beta, &acme] {
        stores.removed(removed).await;
        found.push(known_as(stores, &acme, &secret).await);
    }

    assert_eq!(found, [Some(actor(1)), None]);
}

/// A sign-in is kept, and every one of a member's ended, only in a unit that has locked the tokens, so that of a signing in and an unbinding at once the second sees what the first kept: each is misused in another, by a sentence that names the call that locks them, and changes nothing.
///
/// Scenario: Grace signed in from one browser; two units that have locked nothing keep a second sign-in of hers, and end every one of hers; the two are then looked for.
///
/// Expected behavior:
/// - each of the two calls is `Misused`, and its sentence names `lock_tokens`;
/// - the first sign-in is hers, as before, and the second is not found.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_kept_or_every_one_ended_without_the_tokens_lock_is_misused<S: Stores>(
    stores: &S,
) {
    let (acme, store) = (organisation(ORGANISATION), stores.store());
    members(stores, &acme, &[actor(1)]).await;
    let first = signed_in(stores, &acme, 0, actor(1), 1).await;
    let (another, second) = sign_in(actor(1), 2);

    let unit = stores.begin(at(0, 0)).await;
    let keeping = store.keep_sign_in(unit, &another).await.err();
    let unit = stores.begin(at(0, 0)).await;
    let ending = store.end_sign_ins(unit, actor(1)).await.err();
    let found = [
        known_as(stores, &acme, &first).await,
        known_as(stores, &acme, &second).await,
    ];

    for misused in [keeping, ending] {
        assert!(
            matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_tokens`")),
            "{misused:?}"
        );
    }
    assert_eq!(found, [Some(actor(1)), None]);
}

/// A sign-in is a member's: one kept for an actor who is no member is `Corrupt`, and keeps nothing.
///
/// Scenario: the actor 1 is a member of `acme`, and the actor 2 of `beta` alone; a sign-in is kept in `acme` for the actor 2, and looked for in both.
///
/// Expected behavior:
/// - the keeping is `Corrupt`;
/// - it is not found in either.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_of_whoever_is_no_member_is_corrupt<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1)]).await;
    members(stores, &beta, &[actor(2)]).await;

    let now = ago(stores, &acme, 0).await;
    let refused = kept(stores, &acme, now, actor(2), 1).await.err();
    let secret = sign_in(actor(2), 1).1;
    let found = [
        known_as(stores, &acme, &secret).await,
        known_as(stores, &beta, &secret).await,
    ];

    assert_eq!(case(refused.as_ref()), Some("Corrupt"), "{refused:?}");
    assert_eq!(found, [None, None]);
}
