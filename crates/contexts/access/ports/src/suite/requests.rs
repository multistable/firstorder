// SPDX-License-Identifier: Apache-2.0
//! The clauses of a request to sign in: it is kept for an organisation that stands and for no other, as it was asked, and is found under no other; its return takes it once, and of two at once the first does; a return that does not bring its secret takes nothing; and once it has ended it goes, as its organisation keeps the next.

use access_domain::sign_in::{Asked, Digest, Draws, InvitationCode, Request, Use, ask};
use wire::access::OrganisationId;

use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, OTHER, at, organisation, sure};
use crate::{Failure, SignIns};

/// Returns what asking to sign in to the organisation `id` gives, with the code of an invitation shown, a microsecond after the suite's first instant, so that a store that drops what is less than a second does not read it back. The state is written from 32 bytes that are each `n`, the secret from 32 that are each one more, the nonce from the next and the verifier from the next. A store's own tests take it too.
#[must_use]
pub fn asking(id: &OrganisationId, n: u8) -> Asked {
    let code = sure(InvitationCode::read(&"i".repeat(43)), "a code");
    let draws = Draws {
        state: [n; 32],
        secret: [n + 1; 32],
        nonce: [n + 2; 32],
        verifier: [n + 3; 32],
    };
    ask(id, Some(&code), &draws, at(0, 1))
}

/// Keeps `request` in the organisation `id`, in a unit of its own whose time is when it was asked, which is kept, and returns whether the store kept it. A store's own tests take it too.
///
/// # Panics
///
/// Where the store fails, as an assertion does.
pub async fn requested<S: Stores>(stores: &S, id: &OrganisationId, request: &Request) -> bool {
    let unit = stores.begin_in(id.clone(), request.asked).await;
    let kept = stores.store_of(id).keep_request(unit, request).await;
    let (unit, kept) = sure(kept, "keep_request");
    stores.finish(unit).await;
    kept
}

/// Takes, in the organisation `id`, the request whose state has the digest `state`, by a return that brings a secret of the digest `secret`, or none, in a unit of its own, which is kept, and returns what the store answers.
async fn taken<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    state: Digest,
    secret: Option<Digest>,
) -> Option<(Request, Use)> {
    let unit = stores.begin_in(id.clone(), at(60, 0)).await;
    let taken = stores.store_of(id).take_request(unit, state, secret).await;
    let (unit, found) = sure(taken, "take_request");
    stores.finish(unit).await;
    found
}

/// Of two returns of one request that come at once, one takes it: the second waits until the first ends, and then finds it used.
///
/// Scenario: a request is kept; a unit takes it by its state and its own secret, and is not ended; a second does the same, and, once it waits, the first is kept.
///
/// Expected behavior:
/// - the first finds the request, unused;
/// - the second waits, which the store's tests see, and finds the same request, used.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_returns_at_once_one_takes_the_request<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    stores.members_in(&acme, &[]).await;
    let request = asking(&acme, 1).request;
    let kept = requested(stores, &acme, &request).await;
    let (state, secret) = (request.state, Some(request.secret));
    let (ours, theirs) = (stores.store(), stores.store());
    let (holding, waiting) = (stores.begin(at(60, 0)).await, stores.begin(at(61, 0)).await);

    let first = ours.take_request(holding, state, secret).await;
    let (holding, first) = sure(first, "take_request");
    let (second, ()) = stores
        .both(theirs.take_request(waiting, state, secret), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;
    let (_, second) = sure(second, "take_request");

    assert!(kept, "the request is kept");
    assert_eq!(first, Some((request.clone(), Use::Unused)));
    assert_eq!(second, Some((request, Use::Used)));
}

/// A return that does not bring the request's own secret takes nothing: the request is found, and is left as unused as it was, so that whoever saw no more than its address spends nobody's request.
///
/// Scenario: a request is kept; it is taken by its state with no secret and then with another request's, three times over; then with its own secret, twice; and then the other request's state, which no request there has, is taken with that secret.
///
/// Expected behavior:
/// - each of the first six finds the request, unused, each of its values as it was kept, and when it was asked to the microsecond;
/// - its own secret finds it unused the first time, and used the second;
/// - the other state finds none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_return_without_the_browsers_secret_leaves_the_request_unused<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    stores.members_in(&acme, &[]).await;
    let request = asking(&acme, 1).request;
    let another = asking(&acme, 9).request;
    let kept = requested(stores, &acme, &request).await;

    let mut met = Vec::new();
    for secret in [None, Some(another.secret)].repeat(3) {
        met.push(taken(stores, &acme, request.state, secret).await);
    }
    let own = Some(request.secret);
    let first = taken(stores, &acme, request.state, own).await;
    let second = taken(stores, &acme, request.state, own).await;
    let unknown = taken(stores, &acme, another.state, own).await;

    assert!(kept, "the request is kept");
    let unused = Some((request.clone(), Use::Unused));
    assert_eq!(met, vec![unused.clone(); 6]);
    assert_eq!(first, unused);
    assert_eq!(second, Some((request, Use::Used)));
    assert_eq!(unknown, None);
}

/// A request is kept for an organisation that the store keeps, and for no other: of one that it never kept, and of one that was removed, it says alike that it kept no request, and finds none.
///
/// Scenario: a request to sign in to `acme` is kept before the store keeps `acme`, and looked for by its state and its own secret; then it is kept once `acme` stands; then `acme` is marked removed, and another request is kept, and looked for.
///
/// Expected behavior:
/// - the first and the last are not kept, and are not found;
/// - the one between them is kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn no_request_is_kept_for_an_organisation_that_was_removed_or_never_was<S: Stores>(
    stores: &S,
) {
    let acme = organisation(ORGANISATION);
    let (early, late) = (asking(&acme, 1).request, asking(&acme, 9).request);

    let never = requested(stores, &acme, &early).await;
    let before = taken(stores, &acme, early.state, Some(early.secret)).await;
    stores.members_in(&acme, &[]).await;
    let stands = requested(stores, &acme, &early).await;
    stores.removed(&acme).await;
    let removed = requested(stores, &acme, &late).await;
    let after = taken(stores, &acme, late.state, Some(late.secret)).await;

    assert_eq!([never, stands, removed], [false, true, false]);
    assert_eq!([before, after], [None, None]);
}

/// A request of one organisation is not found under another, and is not taken there; and one to sign in to another organisation than the store's is misused, and not kept.
///
/// Scenario: a request to sign in to `acme` is kept there; it is taken in `beta`, which stands too, by its state and its own secret, and then in `acme`; and `beta`'s store is handed a request to sign in to `acme` to keep.
///
/// Expected behavior:
/// - in `beta` none is found, and in `acme` it is then found, unused;
/// - the keeping by `beta`'s store is `Misused`, and its sentence names the call.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_request_is_not_found_under_another_organisation<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        stores.members_in(id, &[]).await;
    }
    let request = asking(&acme, 1).request;
    let kept = requested(stores, &acme, &request).await;

    let own = Some(request.secret);
    let elsewhere = taken(stores, &beta, request.state, own).await;
    let at_home = taken(stores, &acme, request.state, own).await;
    let unit = stores.begin_in(beta.clone(), at(0, 1)).await;
    let store = stores.store_of(&beta);
    let refused = store.keep_request(unit, &request).await.err();

    assert!(kept, "the request is kept");
    assert_eq!(elsewhere, None);
    assert_eq!(at_home, Some((request, Use::Unused)));
    assert!(
        matches!(&refused, Some(Failure::Misused(said)) if said.contains("`keep_request`")),
        "{refused:?}"
    );
}

/// Returns a request to sign in to the organisation `id`, asked `seconds` and `micros` after the suite's first instant, its values as [`asking`] writes them from `n`.
fn asked_at(id: &OrganisationId, n: u8, seconds: i64, micros: i64) -> Request {
    Request {
        asked: at(seconds, micros),
        ..asking(id, n).request
    }
}

/// Returns whether the store keeps each of `requests`, each looked for in its own organisation by its state alone, which uses none.
async fn stand<S: Stores>(stores: &S, requests: &[&Request]) -> Vec<bool> {
    let mut stand = Vec::new();
    for request in requests {
        let found = taken(stores, &request.organisation, request.state, None).await;
        stand.push(found.is_some());
    }
    stand
}

/// A request that has ended goes as its own organisation keeps the next, whether or not a return used it, and no other goes.
///
/// Scenario: at 0 s two requests are kept in `acme`, one of which is then returned, and one in `beta`; at 300 s one more is kept in `acme`; then one is kept in `acme` a microsecond before 600 s, and one at 600 s; and after each of the two, the first four are looked for.
///
/// Expected behavior:
/// - after the first of the two, all four are there;
/// - after the second, neither of the two that were asked in `acme` at 0 s is, and the other two are.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_ended_request_goes_as_its_organisation_keeps_the_next<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        stores.members_in(id, &[]).await;
    }
    let (unused, used) = (asked_at(&acme, 1, 0, 0), asked_at(&acme, 5, 0, 0));
    let (later, elsewhere) = (asked_at(&acme, 9, 300, 0), asked_at(&beta, 13, 0, 0));
    let four = [&unused, &used, &elsewhere, &later];
    for request in four {
        requested(stores, &request.organisation, request).await;
    }
    let returned = taken(stores, &acme, used.state, Some(used.secret)).await;

    let mut found = Vec::new();
    for next in [asked_at(&acme, 17, 600, -1), asked_at(&acme, 21, 600, 0)] {
        requested(stores, &acme, &next).await;
        found.push(stand(stores, &four).await);
    }

    assert!(returned.is_some(), "the second request is returned");
    assert_eq!(found, [[true; 4], [false, false, true, true]]);
}

/// An organisation that keeps a request takes a hundred of its ended ones away at the most, so that nobody waits for all that a crowd left, and the rest goes as it keeps the next.
///
/// Scenario: at 0 s a hundred and one requests are kept in `acme`; one more is kept at 600 s, and another at 601 s; and after each of the two, the hundred and one are looked for.
///
/// Expected behavior:
/// - after the first of the two, one is there;
/// - after the second, none is.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_hundred_ended_requests_go_at_the_most_as_the_next_is_kept<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    stores.members_in(&acme, &[]).await;
    let store = stores.store_of(&acme);
    let crowd: Vec<Request> = (1..=101).map(|n| asked_at(&acme, n, 0, 0)).collect();
    let mut unit = stores.begin_in(acme.clone(), at(0, 0)).await;
    for request in &crowd {
        let kept = store.keep_request(unit, request).await;
        (unit, _) = sure(kept, "keep_request");
    }
    stores.finish(unit).await;

    let mut left = Vec::new();
    for next in [asked_at(&acme, 201, 600, 0), asked_at(&acme, 211, 601, 0)] {
        requested(stores, &acme, &next).await;
        let mut there = 0;
        let mut unit = stores.begin_in(acme.clone(), next.asked).await;
        for request in &crowd {
            let taken = store.take_request(unit, request.state, None).await;
            let (same, found) = sure(taken, "take_request");
            unit = same;
            there += usize::from(found.is_some());
        }
        stores.finish(unit).await;
        left.push(there);
    }

    assert_eq!(left, [1, 0]);
}

/// Whoever asks to sign in waits for no return: an ended request that a return holds stays, and goes as the one after is kept.
///
/// Scenario: a request is kept at 0 s; a unit takes it by its state and its own secret, and is not ended; another is kept at 600 s beside it, and then the unit is kept; and one more is kept at 601 s.
///
/// Expected behavior:
/// - the one at 600 s is kept while the unit still holds the first, which is there after it;
/// - after the one at 601 s, the first is gone.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn whoever_asks_waits_for_no_return_of_an_ended_request<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    stores.members_in(&acme, &[]).await;
    let ended = asked_at(&acme, 1, 0, 0);
    requested(stores, &acme, &ended).await;
    let (store, holding) = (stores.store(), stores.begin(at(600, 0)).await);
    let taking = store.take_request(holding, ended.state, Some(ended.secret));
    let (holding, _) = sure(taking.await, "take_request");

    let beside = requested(stores, &acme, &asked_at(&acme, 5, 600, 0)).await;
    stores.finish(holding).await;
    let after = stand(stores, &[&ended]).await;
    requested(stores, &acme, &asked_at(&acme, 9, 601, 0)).await;
    let at_last = stand(stores, &[&ended]).await;

    assert!(beside, "a request is kept while the ended one is held");
    assert_eq!([after, at_last], [[true], [false]]);
}
