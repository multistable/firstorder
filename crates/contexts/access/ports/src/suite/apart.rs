// SPDX-License-Identifier: Apache-2.0
//! The clauses of organisations kept apart: a store keeps and reads the actors, the tokens and the grants of its own organisation alone, in units bound to it alone, keeps a platform's actor for each, and locks each one's tokens and grants apart.

use std::future::Future;
use std::slice;

use access_domain::sign_in::Binding;
use access_domain::{Bearer, ConsentOutcome, Email};
use wire::access::{GrantGiven, GrantId, Kind, OrganisationId, TokenId};
use wire::board::ActorId;

use crate::suite::browsers::sign_in;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, at, at_board, automation, case, email, far_ahead, given, granted,
    kept, members, organisation, sure, token,
};
use crate::suite::{Stores, asking, consent, identity, installed};
use crate::{
    Automations, Failure, Found, FoundGrant, Installations, NOT_ITS_ORGANISATIONS, SignIns, Store,
    Tokens,
};

/// A unit bound to another organisation than the store's, or to none, is misused by each call that writes or reads in a unit, and by its finishing, by the port's one sentence for it, and keeps nothing.
///
/// Scenario: `acme`'s store is handed units bound to `beta`, one for each call that [`asked_of_each`] lists, then units bound to none, one for each of the same twenty-nine; none of them has taken a lock, so that each call that comes only after one would refuse the unit for its order too, were its organisation not asked first; last, it is asked to finish a unit bound to `beta` in which `beta`'s store kept Grace's actor 2, and a unit bound to none; the actors of Grace's address are then read in `acme` and in `beta`.
///
/// Expected behavior:
/// - each of the sixty calls is `Misused` of [`NOT_ITS_ORGANISATIONS`], the whole failure compared, so that a refusal for the unit's order is no answer;
/// - no actor of Grace's address is kept in either: the unit of `beta` that `acme`'s store was asked to finish keeps nothing.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_unit_of_another_organisation_or_of_none_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let grace = email("grace@example.com");
    let beta = || stores.begin_in(organisation(OTHER), at(0, 0));

    let mut met = asked_of_each(&store, beta).await;
    met.extend(asked_of_each(&store, || stores.unbound()).await);
    let (written, _) = sure(
        stores
            .store_of(&organisation(OTHER))
            .actor(beta().await, &grace, actor(2))
            .await,
        "actor",
    );
    met.push(store.finish(written).await.err());
    met.push(store.finish(stores.unbound().await).await.err());
    let in_acme = sure(store.actors(slice::from_ref(&grace)).await, "actors");
    let in_beta = sure(
        stores
            .store_of(&organisation(OTHER))
            .actors(slice::from_ref(&grace))
            .await,
        "actors",
    );

    let refused = Some(Failure::Misused(NOT_ITS_ORGANISATIONS));
    assert_eq!(met, vec![refused; 60]);
    assert!(in_acme.is_empty(), "{in_acme:?}");
    assert!(in_beta.is_empty(), "{in_beta:?}");
}

/// Returns what each call of a unit but its finishing and an organisation's making fails with, each in a unit of its own that `begun` begins: it asks for the platform's actor, for the builds' and for Grace's, to keep the actor 1 as a member, to lock the tokens, whether Grace holds a live token, to keep the token 1 for the actor 1, to lock the grants, for the actor 1's grants and for the grant 1, to keep the grant 1 to the actor 1, and to revoke it, for the unit's time, whether the organisation is there, for whoever signs in by an identity and Grace's address, for the member who is the actor 1, to keep that one as bound to the identity, to keep a request to sign in to `acme`, to take it by its state and its own secret, to keep a browser's sign-in of the actor 1, to end it, to end every one of theirs, to keep an automation as the actor 1, to keep the consent 1, to lock it, to bind its installation, and to end it, and for the token of the id 1, and to end it.
async fn asked_of_each<S, B: Future<Output = S::Unit>>(
    store: &S,
    begun: impl Fn() -> B,
) -> Vec<Option<Failure>>
where
    S: SignIns + Automations + Installations + Tokens,
{
    let grace = email("grace@example.com");
    let hash = token(1).hash();
    let id = GrantId::numbered(1);
    let whose = identity("grace");
    let binding = Binding::Bound(whose.clone());
    let request = asking(&organisation(ORGANISATION), 1).request;
    let (browsers, _) = sign_in(actor(1), 1);
    let consent = consent(1, 42);
    let named = TokenId::numbered(1);
    vec![
        store.platform(begun().await, actor(1)).await.err(),
        store
            .agent(begun().await, Kind::Build, actor(1))
            .await
            .err(),
        store.actor(begun().await, &grace, actor(1)).await.err(),
        store.member(begun().await, actor(1)).await.err(),
        store.lock_tokens(begun().await).await.err(),
        store
            .live(begun().await, slice::from_ref(&grace))
            .await
            .err(),
        store
            .keep_token(begun().await, &hash, &Bearer::Laptop(actor(1)))
            .await
            .err(),
        store.lock_grants(begun().await).await.err(),
        store.grants(begun().await, actor(1)).await.err(),
        store.grant(begun().await, id).await.err(),
        store
            .keep_grant(begun().await, &at_board(1, actor(1), "engineer"), actor(1))
            .await
            .err(),
        store.revoke_grant(begun().await, id, actor(1)).await.err(),
        store.now(begun().await).await.err(),
        store.organisation_is_there(begun().await).await.err(),
        store
            .signing_in(begun().await, &whose, Some(&grace))
            .await
            .err(),
        store.of_member(begun().await, actor(1)).await.err(),
        store
            .keep_binding(begun().await, actor(1), &binding)
            .await
            .err(),
        store.keep_request(begun().await, &request).await.err(),
        store
            .take_request(begun().await, request.state, Some(request.secret))
            .await
            .err(),
        store.keep_sign_in(begun().await, &browsers).await.err(),
        store
            .end_sign_in(begun().await, browsers.secret())
            .await
            .err(),
        store.end_sign_ins(begun().await, actor(1)).await.err(),
        store
            .automation(begun().await, &automation("deploys"), actor(1))
            .await
            .err(),
        store.keep_consent(begun().await, &consent).await.err(),
        store.lock_consent(begun().await, consent.id).await.err(),
        store
            .bind_installation(begun().await, consent.id, &installed())
            .await
            .err(),
        store
            .end_consent(begun().await, consent.id, ConsentOutcome::Lost)
            .await
            .err(),
        store.kept_token(begun().await, named).await.err(),
        store.end_token(begun().await, named).await.err(),
    ]
}

/// An organisation's grants are not found under another's, and its revocations revoke none of another's: one grant's id, to one actor's id, is a grant of its own in each organisation.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; in `acme`, the grant 1 of `engineer` to that member is kept; `beta`'s store reads the grant 1 and the member's grants, then keeps a grant 1 of its own, of `viewer`; `acme`'s grant 1 is revoked; each store reads its grant 1 and its member's grants; and beside each of the three readings, every live grant of that store's organisation is read outside any unit.
///
/// Expected behavior:
/// - `beta` keeps no grant 1 at first, and its member has none;
/// - `acme`'s grant 1 is then revoked, and its member has none;
/// - `beta`'s is live, of `viewer`, and its member's one grant;
/// - every live grant is, each time, that member's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_grants_are_not_found_under_another<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store(), stores.store_of(&beta));
    let (id, member) = (GrantId::numbered(1), actor(1));
    members(stores, &acme, &[member]).await;
    members(stores, &beta, &[member]).await;
    let engineer = at_board(1, member, "engineer");
    let viewer = at_board(1, member, "viewer");
    given(stores, 0, slice::from_ref(&engineer), member).await;

    let before = grants_in(stores, &beta).await;
    let all_before = sure(theirs.live_grants().await, "live_grants");
    let unit = stores.begin_in(beta.clone(), at(1, 0)).await;
    let unit = sure(theirs.lock_grants(unit).await, "lock_grants");
    let unit = granted(&theirs, unit, slice::from_ref(&viewer), member).await;
    stores.finish(unit).await;
    let unit = stores.begin(at(2, 0)).await;
    let unit = sure(ours.lock_grants(unit).await, "lock_grants");
    let unit = sure(ours.revoke_grant(unit, id, member).await, "revoke_grant");
    stores.finish(unit).await;
    let in_acme = grants_in(stores, &acme).await;
    let in_beta = grants_in(stores, &beta).await;
    let all_in_acme = sure(ours.live_grants().await, "live_grants");
    let all_in_beta = sure(theirs.live_grants().await, "live_grants");

    assert_eq!([&all_before, &all_in_acme], [&before.1, &in_acme.1]);
    assert_eq!(all_in_beta, in_beta.1);
    assert_eq!(before, (FoundGrant::NotKept, vec![]));
    assert_eq!(in_acme, (FoundGrant::Revoked(engineer), vec![]));
    assert_eq!(in_beta, (FoundGrant::Live(viewer.clone()), vec![viewer]));
}

/// A grant that another organisation alone keeps is not revoked: its revocation is `Corrupt`, as that of a grant that nobody keeps is, and leaves it live.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and the grant 1 of `engineer` to that member is kept in `acme`; a unit of `beta`, whose own store has locked its grants, revokes the grant 1; each store reads the grant 1 and its member's grants.
///
/// Expected behavior:
/// - the revocation is `Corrupt`;
/// - `acme`'s grant 1 is live, and its member's one grant;
/// - `beta` keeps no grant 1, and its member has none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_grant_that_another_organisation_keeps_is_not_revoked<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let theirs = stores.store_of(&beta);
    let member = actor(1);
    members(stores, &acme, &[member]).await;
    members(stores, &beta, &[member]).await;
    let engineer = at_board(1, member, "engineer");
    given(stores, 0, slice::from_ref(&engineer), member).await;

    let unit = stores.begin_in(beta.clone(), at(1, 0)).await;
    let unit = sure(theirs.lock_grants(unit).await, "lock_grants");
    let revoked = theirs
        .revoke_grant(unit, GrantId::numbered(1), member)
        .await
        .err();
    let in_acme = grants_in(stores, &acme).await;
    let in_beta = grants_in(stores, &beta).await;

    assert_eq!(case(revoked.as_ref()), Some("Corrupt"));
    assert_eq!(
        in_acme,
        (FoundGrant::Live(engineer.clone()), vec![engineer])
    );
    assert_eq!(in_beta, (FoundGrant::NotKept, vec![]));
}

/// Returns what the organisation `id` keeps of the grant 1, and the live grants of the actor 1 there, as a unit of it reads them.
async fn grants_in<S: Stores>(stores: &S, id: &OrganisationId) -> (FoundGrant, Vec<GrantGiven>) {
    let store = stores.store_of(id);
    let unit = stores.begin_in(id.clone(), at(3, 0)).await;
    let (unit, found) = sure(store.grant(unit, GrantId::numbered(1)).await, "grant");
    let (_, live) = sure(store.grants(unit, actor(1)).await, "grants");
    (found, live)
}

/// An organisation's actors and tokens are not found under another's: its store reads its own alone, and an address is an actor of its own in each organisation.
///
/// Scenario: in `acme`, Grace's actor 1 keeps the laptop's token 1, made far ahead, so that it is live; `beta`'s store then reads the token 1, the actors of Grace's address, and whether she holds a live token, then keeps her actor with the id 2; `acme`'s store then reads the token 1 and the actors of her address.
///
/// Expected behavior:
/// - in `beta`, the token 1 is not kept, Grace has no actor and holds no live token, and her actor there is the actor 2;
/// - in `acme`, the token 1 is live, Grace's actor 1's, and her actor is the actor 1.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_organisations_actors_and_tokens_are_not_found_under_another<S: Stores>(stores: &S) {
    let grace = email("grace@example.com");
    let beta = stores.store_of(&organisation(OTHER));
    let made = kept(stores, far_ahead(), "grace@example.com", 1, 1).await;

    let found = sure(beta.token(&token(1).hash()).await, "token");
    let actors = sure(beta.actors(slice::from_ref(&grace)).await, "actors");
    let unit = stores.begin_in(organisation(OTHER), at(1, 0)).await;
    let (unit, live) = sure(beta.live(unit, slice::from_ref(&grace)).await, "live");
    let (unit, theirs) = sure(beta.actor(unit, &grace, actor(2)).await, "actor");
    stores.finish(unit).await;
    let ours = sure(stores.store().token(&token(1).hash()).await, "token");
    let in_acme = sure(
        stores.store().actors(slice::from_ref(&grace)).await,
        "actors",
    );

    assert!(made, "the token was kept in acme");
    assert_eq!(found, Found::NotKept);
    assert!(actors.is_empty(), "{actors:?}");
    assert!(!live, "no live token of Grace's in beta");
    assert_eq!(theirs, actor(2));
    assert_eq!(ours, Found::Live(Bearer::Laptop(actor(1))));
    assert_eq!(in_acme.into_values().collect::<Vec<_>>(), [actor(1)]);
}

/// Each organisation keeps a platform's actor of its own, which keeps the first id given for it there.
///
/// Scenario: `acme`'s store asks for its platform's actor with the id 1, and `beta`'s with the id 2, each in a unit bound to its organisation, which is kept; later units ask `acme`'s with the id 3, and `beta`'s with the id 4.
///
/// Expected behavior:
/// - `acme`'s platform is the actor 1 each time, and `beta`'s the actor 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisation_keeps_a_platform_of_its_own<S: Stores>(stores: &S) {
    let (acme, beta) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let in_beta = |seconds| stores.begin_in(organisation(OTHER), at(seconds, 0));

    let first = platform(stores, &acme, stores.begin(at(0, 0)).await, 1).await;
    let other = platform(stores, &beta, in_beta(0).await, 2).await;
    let again = platform(stores, &acme, stores.begin(at(1, 0)).await, 3).await;
    let other_again = platform(stores, &beta, in_beta(1).await, 4).await;

    assert_eq!([first, again], [actor(1); 2]);
    assert_eq!([other, other_again], [actor(2); 2]);
}

/// Each organisation keeps an actor of its own for the agents of one kind (of session), which keeps the first id given for it there.
///
/// Scenario: `acme`'s store asks for the builds' actor with the id 1, and `beta`'s with the id 2, each in a unit bound to its organisation, which is kept; later units ask `acme`'s with the id 3, and `beta`'s with the id 4.
///
/// Expected behavior:
/// - `acme`'s is the actor 1 each time, and `beta`'s the actor 2.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn each_organisation_keeps_agents_of_its_own<S: Stores>(stores: &S) {
    let (acme, beta) = (stores.store(), stores.store_of(&organisation(OTHER)));
    let mut met = Vec::new();
    for (seconds, ours, theirs) in [(0, 1, 2), (1, 3, 4)] {
        let unit = stores.begin(at(seconds, 0)).await;
        let (unit, first) = sure(acme.agent(unit, Kind::Build, actor(ours)).await, "agent");
        stores.finish(unit).await;
        let unit = stores.begin_in(organisation(OTHER), at(seconds, 0)).await;
        let (unit, other) = sure(beta.agent(unit, Kind::Build, actor(theirs)).await, "agent");
        stores.finish(unit).await;
        met.push((first, other));
    }

    assert_eq!(met, [(actor(1), actor(2)); 2]);
}

/// A token is refused for an organisation's platform's actor by that organisation's own actor alone: an id that names a person in another organisation does not let it through.
///
/// Scenario: in `acme`, Grace's actor 1 keeps the laptop's token 1, made far ahead, so that it is live; in `beta`, the platform's actor is kept with the same id, 1; a later unit of `beta` locks its tokens, and keeps the laptop's token 2 for the actor 1; the token 2 is then read in `beta`, and the token 1 in `acme`.
///
/// Expected behavior:
/// - the keeping in `beta` is `Corrupt`, since the actor 1 is `beta`'s platform, and the token 2 is not kept;
/// - in `acme`, the token 1 is live, Grace's actor 1's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_refused_for_the_platform_of_its_own_organisation<S: Stores>(stores: &S) {
    let beta = stores.store_of(&organisation(OTHER));
    let made = kept(stores, far_ahead(), "grace@example.com", 1, 1).await;
    let platform = platform(
        stores,
        &beta,
        stores.begin_in(organisation(OTHER), at(0, 0)).await,
        1,
    )
    .await;

    let unit = stores.begin_in(organisation(OTHER), at(1, 0)).await;
    let unit = sure(beta.lock_tokens(unit).await, "lock_tokens");
    let refused = beta
        .keep_token(unit, &token(2).hash(), &Bearer::Laptop(platform))
        .await
        .err();
    let theirs = sure(beta.token(&token(2).hash()).await, "token");
    let ours = sure(stores.store().token(&token(1).hash()).await, "token");

    assert!(made);
    assert_eq!(platform, actor(1));
    assert_eq!(case(refused.as_ref()), Some("Corrupt"));
    assert_eq!(theirs, Found::NotKept);
    assert_eq!(ours, Found::Live(Bearer::Laptop(actor(1))));
}

/// A store is the one organisation's whose store it is, and no other's.
///
/// Scenario: `acme`'s store and `beta`'s are each asked whether they are `acme`'s and whether they are `beta`'s.
///
/// Expected behavior:
/// - `acme`'s is `acme`'s and not `beta`'s, and `beta`'s is `beta`'s and not `acme`'s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub fn a_store_is_its_own_organisations_alone<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let ours = stores.store();
    let theirs = stores.store_of(&beta);

    assert_eq!(
        [ours.is_of(&acme), ours.is_of(&beta)],
        [true, false],
        "acme's store"
    );
    assert_eq!(
        [theirs.is_of(&beta), theirs.is_of(&acme)],
        [true, false],
        "beta's store"
    );
}

/// One organisation's tokens' lock keeps no unit of another waiting: each organisation's tokens are locked apart.
///
/// Scenario: a unit of `acme` locks its tokens, asking whether Grace holds a live one, and holds the lock; while it holds it, a unit of `beta` asks the same of its own tokens.
///
/// Expected behavior:
/// - the unit of `beta` answers at once that she holds none, where a wait for `acme`'s lock would end `Busy` past the lock's bound.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_organisations_tokens_lock_keeps_no_other_waiting<S: Stores>(stores: &S) {
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (holding, _) = sure(
        stores.store().live(unit, slice::from_ref(&grace)).await,
        "live",
    );

    let other = asked_in_other(stores, &grace).await;
    drop(holding);

    assert_eq!(other, Ok(false));
}

/// One organisation's grants' lock keeps no unit of another waiting: each organisation's grants are locked apart.
///
/// Scenario: a unit of `acme` locks its grants, and holds the lock; while it holds it, a unit of `beta` locks its own.
///
/// Expected behavior:
/// - the unit of `beta` takes its lock at once, where a wait for `acme`'s would end `Busy` past the lock's bound.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn one_organisations_grants_lock_keeps_no_other_waiting<S: Stores>(stores: &S) {
    let beta = organisation(OTHER);
    let unit = stores.begin(at(0, 0)).await;
    let holding = sure(stores.store().lock_grants(unit).await, "lock_grants");

    let unit = stores.begin_in(beta.clone(), at(0, 0)).await;
    let other = stores.store_of(&beta).lock_grants(unit).await.err();
    drop(holding);

    assert_eq!(other, None);
}

/// Returns whether Grace holds a live token in `beta`, as a unit of `beta` asks it, with the case of the failure where it fails.
async fn asked_in_other<S: Stores>(
    stores: &S,
    address: &Email,
) -> Result<bool, Option<&'static str>> {
    let unit = stores.begin_in(organisation(OTHER), at(0, 0)).await;
    let store = stores.store_of(&organisation(OTHER));
    match store.live(unit, slice::from_ref(address)).await {
        Ok((_, live)) => Ok(live),
        Err(failure) => Err(case(Some(&failure))),
    }
}

/// Returns the platform's actor of `store`, asked with the id `n` in `unit`, which is then kept.
async fn platform<S: Stores>(
    stores: &S,
    store: &S::Store,
    unit: <S::Store as Store>::Unit,
    n: u8,
) -> ActorId {
    let (unit, platform) = sure(store.platform(unit, actor(n)).await, "platform");
    stores.finish(unit).await;
    platform
}
