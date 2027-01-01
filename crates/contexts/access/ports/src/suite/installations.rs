// SPDX-License-Identifier: Apache-2.0
//! The clauses of a consent and of the installation (of an app) that it binds: a consent is kept once, for a member, waits with its code, and ends once, its code gone with its outcome; an installation is one organisation's, and whoever else asks for it is told no more than that; and both stand or fall with their unit.

use access_domain::ConsentOutcome;
use wire::Time;
use wire::access::{ConsentId, OrganisationId};

use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, OTHER, actor, at, case, members, organisation, sure};
use crate::{
    App, Consent, ConsentCode, Failure, Installation, Installations, Installed, NewConsent, Route,
    Selection, Store,
};

/// Returns the consent numbered `n`, as the member who is the actor 1 brings it back: of the installation that GitHub numbers `number`, with the code `code-<n>`. A store's own tests take it too, and those of the layers above.
#[must_use]
pub fn consent(n: u8, number: u64) -> NewConsent {
    let code = ConsentCode::read(&format!("code-{n}"));
    NewConsent {
        id: ConsentId::numbered(u128::from(n)),
        member: actor(1),
        installation: Installation::numbered(App::GitHub, number),
        code: sure(code.ok_or("the text is empty"), "a code"),
    }
}

/// Returns what GitHub says of each installation that the clauses bind: it is on the account `octo-org`, whose repositories were chosen. A store's own tests take it too, and those of the layers above.
#[must_use]
pub fn installed() -> Installed {
    Installed {
        account: "octo-org".to_owned(),
        selection: Selection::Chosen,
    }
}

/// Binds the installation that GitHub numbers `number` to the organisation `id`, of which the actor 1 is a member, by the consent numbered `n`, which it keeps, and ends by what came of it, in a unit that is kept; returns what the store answers of the route. A store's own tests take it too, and those of the layers above, which find an installation bound.
///
/// # Errors
///
/// The store's failure, where the installation was not bound.
///
/// # Panics
///
/// Where the consent is not kept, as an assertion does.
pub async fn bound_by<S: Stores>(
    stores: &S,
    id: &OrganisationId,
    n: u8,
    number: u64,
) -> Result<Route, Failure> {
    let consent = consent(n, number);
    stores.consent_in(id, &consent, at(0, 0)).await;
    let store = stores.store_of(id);
    let unit = stores.begin_in(id.clone(), at(1, 0)).await;
    let (unit, _) = store.lock_consent(unit, consent.id).await?;
    let (unit, route) = store
        .bind_installation(unit, consent.id, &installed())
        .await?;
    let outcome = match route {
        Route::New | Route::Ours => ConsentOutcome::Bound,
        Route::Anothers => ConsentOutcome::Elsewhere,
    };
    let unit = store.end_consent(unit, consent.id, outcome).await?;
    stores.finish(unit).await;
    Ok(route)
}

/// Returns what the organisation `id` keeps of the consent numbered `n`, as a unit of its own reads it, which keeps nothing.
async fn read<S: Stores>(stores: &S, id: &OrganisationId, n: u8) -> Result<Consent, Failure> {
    let unit = stores.begin_in(id.clone(), at(90, 0)).await;
    let locked = stores
        .store_of(id)
        .lock_consent(unit, ConsentId::numbered(u128::from(n)))
        .await;
    locked.map(|(_, consent)| consent)
}

/// Ends the consent `id` of the suite's organisation by `outcome`, in a unit at `at` that has locked it and is kept; returns why it did not, where it did not.
async fn ended<S: Stores>(
    stores: &S,
    id: ConsentId,
    outcome: ConsentOutcome,
    at: Time,
) -> Option<Failure> {
    let store = stores.store();
    let (unit, _) = sure(
        store.lock_consent(stores.begin(at).await, id).await,
        "lock_consent",
    );
    match store.end_consent(unit, id, outcome).await {
        Ok(unit) => {
            stores.finish(unit).await;
            None
        }
        Err(failure) => Some(failure),
    }
}

/// Returns what the store reads of `consent`, kept at `kept`, until it has an outcome.
fn waiting(consent: NewConsent, kept: Time) -> Consent {
    Consent::Waiting {
        member: consent.member,
        installation: consent.installation,
        code: consent.code,
        kept,
    }
}

/// An organisation keeps a consent of an id once, and for a member of its own alone.
///
/// Scenario: the actor 1 is a member of `acme`; the consent 1 of the installation 42 is kept for them, in a unit that is kept; the same id is then kept again, of the installation 43, and the consent 2 for the actor 2, who is no member, each in a unit of its own.
///
/// Expected behavior:
/// - the first is kept;
/// - each of the others is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consent_is_kept_once_and_for_a_member_alone<S: Stores>(stores: &S) {
    members(stores, &organisation(ORGANISATION), &[actor(1)]).await;
    let nobodys = NewConsent {
        member: actor(2),
        ..consent(2, 42)
    };

    let mut met = Vec::new();
    for consent in [consent(1, 42), consent(1, 43), nobodys] {
        let unit = stores.begin(at(0, 0)).await;
        match stores.store().keep_consent(unit, &consent).await {
            Ok(unit) => {
                stores.finish(unit).await;
                met.push(None);
            }
            Err(failure) => met.push(case(Some(&failure))),
        }
    }

    assert_eq!(met, [None, Some("Corrupt"), Some("Corrupt")]);
}

/// A consent waits with its code until it has an outcome, each of which ends it, and its code goes in the unit that keeps the outcome; and an outcome is kept once.
///
/// Scenario: for each outcome, a consent of the installation 42 is kept a microsecond after 0 s, read, ended by that outcome a microsecond after 60 s, and read again; each is then ended once more, as lost, at 70 s, and read a last time.
///
/// Expected behavior:
/// - each waits at first, with its member, its installation, its code and when it was kept;
/// - each is ended, and is read then as its outcome and when, with no code;
/// - none is ended again: that is `Corrupt`, and each reads as it did.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_code_goes_with_the_outcome<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;

    let (mut met, mut expected) = (Vec::new(), Vec::new());
    for (n, outcome) in (1..).zip(ConsentOutcome::ALL) {
        let consent = consent(n, 42);
        let id = consent.id;
        stores.consent_in(&acme, &consent, at(0, 1)).await;
        let before = read(stores, &acme, n).await;
        let first = ended(stores, id, outcome, at(60, 1)).await;
        let after = read(stores, &acme, n).await;
        let second = ended(stores, id, ConsentOutcome::Lost, at(70, 0)).await;
        let last = read(stores, &acme, n).await;
        met.push((before, case(first.as_ref()), after));
        met.push((last, case(second.as_ref()), read(stores, &acme, n).await));
        let then = Ok(Consent::Ended {
            outcome,
            at: at(60, 1),
        });
        expected.push((Ok(waiting(consent, at(0, 1))), None, then.clone()));
        expected.push((then.clone(), Some("Corrupt"), then));
    }

    assert_eq!(met, expected);
}

/// A consent is read, and its installation bound and its outcome kept, in its own organisation alone: an id is a consent of its own in each.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; `acme` keeps the consent 1, of the installation 42; `beta`'s store is asked for the consent 1, then keeps one of its own, of the installation 43, by which it binds; each store then reads its consent 1.
///
/// Expected behavior:
/// - at first `beta`'s store finds none: it is `Corrupt`;
/// - `beta`'s own is bound, and has ended;
/// - `acme`'s waits, with its own code.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consent_is_not_found_under_another_organisation<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
    }
    stores.consent_in(&acme, &consent(1, 42), at(0, 0)).await;

    let before = read(stores, &beta, 1).await;
    let bound = bound_by(stores, &beta, 1, 43).await;
    let theirs = read(stores, &beta, 1).await;
    let ours = read(stores, &acme, 1).await;

    assert_eq!(case(before.err().as_ref()), Some("Corrupt"));
    assert_eq!(bound, Ok(Route::New));
    let ended = Consent::Ended {
        outcome: ConsentOutcome::Bound,
        at: at(1, 0),
    };
    assert_eq!(theirs, Ok(ended));
    assert_eq!(ours, Ok(waiting(consent(1, 42), at(0, 0))));
}

/// A route that stands is an answer and no failure: the installation is the store's organisation's already, or another's, and the answer never says whose.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; `acme` binds the installation 42, and then again by a second consent; `beta` is then asked to bind it by one of its own.
///
/// Expected behavior:
/// - what `beta` is answered names `acme` nowhere;
/// - `acme`'s first binds it, its second finds it `acme`'s own, and `beta`'s finds it another's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_route_that_stands_is_ours_or_anothers_and_never_whose<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
    }

    let first = bound_by(stores, &acme, 1, 42).await;
    let again = bound_by(stores, &acme, 2, 42).await;
    let theirs = bound_by(stores, &beta, 1, 42).await;

    let told = format!("{theirs:?}");
    assert!(!told.contains(ORGANISATION), "it says whose it is: {told}");
    assert_eq!(
        [first, again, theirs],
        [Ok(Route::New), Ok(Route::Ours), Ok(Route::Anothers)]
    );
}

/// The installation of an organisation that was removed is as bound as it was, and whoever else asks for it is answered as they were while that one stood.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; `acme` binds the installation 42; `beta` is asked to bind it, `acme` is marked removed, and `beta` is asked again by another consent.
///
/// Expected behavior:
/// - each of the two finds it another's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_removed_organisations_installation_is_refused_alike<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
    }
    let bound = bound_by(stores, &acme, 1, 42).await;

    let stood = bound_by(stores, &beta, 1, 42).await;
    stores.removed(&acme).await;
    let removed = bound_by(stores, &beta, 2, 42).await;

    assert_eq!(bound, Ok(Route::New));
    assert_eq!([stood, removed], [Ok(Route::Anothers), Ok(Route::Anothers)]);
}

/// Binds by the consent `id` of the suite's organisation, and ends it, in a unit at 1 s that is then dropped; returns what the store answered of the route, or why the unit came to no end.
async fn bound_and_dropped<S: Stores>(stores: &S, id: ConsentId) -> Result<Route, Failure> {
    let store = stores.store();
    let (unit, _) = store.lock_consent(stores.begin(at(1, 0)).await, id).await?;
    let (unit, route) = store.bind_installation(unit, id, &installed()).await?;
    drop(store.end_consent(unit, id, ConsentOutcome::Bound).await?);
    Ok(route)
}

/// A binding stands or falls with its unit: one that is dropped leaves no route, no row of the installation's own, and the consent as it waited.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; a unit of `acme` locks the consent 1, binds the installation 42 by it and ends it, and is dropped; the consent is then read, and a second unit does the same by it, and is dropped too; last, `beta` binds the same installation.
///
/// Expected behavior:
/// - the first dropped unit had bound it, and the second binds it as the first did: it meets no route, and no row of the installation's own, which the store keeps once for an organisation;
/// - between the two, the consent waits still, with its code;
/// - `beta`'s binds it.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_binding_whose_unit_is_dropped_leaves_nothing<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
    }
    let consent = consent(1, 42);
    stores.consent_in(&acme, &consent, at(0, 0)).await;

    let first = bound_and_dropped(stores, consent.id).await;
    let between = read(stores, &acme, 1).await;
    let second = bound_and_dropped(stores, consent.id).await;
    let theirs = bound_by(stores, &beta, 1, 42).await;

    assert_eq!([first, second], [Ok(Route::New), Ok(Route::New)]);
    assert_eq!(between, Ok(waiting(consent, at(0, 0))));
    assert_eq!(theirs, Ok(Route::New));
}

/// A consent that has ended binds nothing: the store refuses it, whether or not its installation is bound, and keeps no route by it.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; `acme` keeps the consent 1, of the installation 42, which ends as lost, and binds the installation 43 by the consent 2; a unit of its own then locks each of the two and binds by it, and is kept where the store gives it back; last, `beta` binds 42.
///
/// Expected behavior:
/// - each of the two is `Corrupt`;
/// - `beta`'s binds 42, which no route stands for.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consent_that_has_ended_binds_nothing<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
    }
    let (lost, bound) = (consent(1, 42), consent(2, 43).id);
    stores.consent_in(&acme, &lost, at(0, 0)).await;
    let unended = ended(stores, lost.id, ConsentOutcome::Lost, at(1, 0)).await;
    let first = bound_by(stores, &acme, 2, 43).await;
    let (store, said) = (stores.store(), installed());

    let mut met = Vec::new();
    for id in [lost.id, bound] {
        let unit = stores.begin(at(2, 0)).await;
        let (unit, _) = sure(store.lock_consent(unit, id).await, "lock_consent");
        met.push(match store.bind_installation(unit, id, &said).await {
            Ok((unit, route)) => {
                stores.finish(unit).await;
                Ok(route)
            }
            Err(failure) => Err(case(Some(&failure))),
        });
    }
    let theirs = bound_by(stores, &beta, 1, 42).await;

    assert_eq!((unended, first), (None, Ok(Route::New)));
    assert_eq!(met, [Err(Some("Corrupt")), Err(Some("Corrupt"))]);
    assert_eq!(theirs, Ok(Route::New));
}

/// Of two organisations that bind one installation at once, one has it: the second waits for the first's unit, and finds it another's.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`, and each keeps a consent of the installation 42; a unit of `acme` binds it, and holds it while one of `beta` binds it too; `acme`'s is kept once the other waits.
///
/// Expected behavior:
/// - `beta`'s waits, which the store's tests see;
/// - `acme`'s bound it, and `beta`'s finds it another's.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_organisations_that_bind_one_installation_at_once_one_has_it<S: Stores>(
    stores: &S,
) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let (ours, theirs) = (stores.store(), stores.store_of(&beta));
    let consent = consent(1, 42);
    for id in [&acme, &beta] {
        members(stores, id, &[actor(1)]).await;
        stores.consent_in(id, &consent, at(0, 0)).await;
    }
    let unit = stores.begin(at(1, 0)).await;
    let (unit, _) = sure(ours.lock_consent(unit, consent.id).await, "lock_consent");
    let said = installed();
    let first = ours.bind_installation(unit, consent.id, &said);
    let (holding, first) = sure(first.await, "bind_installation");
    let unit = stores.begin_in(beta, at(2, 0)).await;
    let (unit, _) = sure(theirs.lock_consent(unit, consent.id).await, "lock_consent");

    let (second, ()) = stores
        .both(theirs.bind_installation(unit, consent.id, &said), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;

    assert_eq!(first, Route::New);
    assert_eq!(second.map(|(_, route)| route), Ok(Route::Anothers));
}

/// Of two units that lock one consent at once, the second waits until the first ends, and finds the outcome that the first kept.
///
/// Scenario: the actor 1 is a member of `acme`, which keeps the consent 1; a first unit at 1 s locks it, and ends it as lost; a second locks it meanwhile, and the first is kept once the second waits.
///
/// Expected behavior:
/// - the second's lock waits, which the store's tests see;
/// - it finds the consent lost, at 1 s.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn of_two_units_that_lock_one_consent_at_once_the_second_finds_its_outcome<S: Stores>(
    stores: &S,
) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;
    let consent = consent(1, 42);
    stores.consent_in(&acme, &consent, at(0, 0)).await;
    let (store, other) = (stores.store(), stores.store());
    let unit = stores.begin(at(1, 0)).await;
    let (unit, _) = sure(store.lock_consent(unit, consent.id).await, "lock_consent");
    let end = store.end_consent(unit, consent.id, ConsentOutcome::Lost);
    let holding = sure(end.await, "end_consent");
    let waiting = stores.begin(at(2, 0)).await;

    let (second, ()) = stores
        .both(other.lock_consent(waiting, consent.id), async {
            stores.waiting().await;
            stores.finish(holding).await;
        })
        .await;

    let lost = Consent::Ended {
        outcome: ConsentOutcome::Lost,
        at: at(1, 0),
    };
    assert_eq!(second.map(|(_, found)| found), Ok(lost));
}

/// A consent is locked before the tokens, and read again by the unit that locked it, whatever it has locked since; an installation is bound, and an outcome kept, only under the lock of their own consent.
///
/// Scenario: the actor 1 is a member of `acme`, which keeps the consents 1 and 2; a unit locks the consent 1, then the tokens, and then asks for the consent 1 again; another locks the tokens first, and then the consent 1; two more lock the consent 2 alone, and one binds by the consent 1, and the other ends it.
///
/// Expected behavior:
/// - the first reads the consent again, as it waits;
/// - each of the other three is `Misused`, by a sentence that names `lock_consent`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consent_is_bound_or_ended_under_its_own_lock_alone<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    members(stores, &acme, &[actor(1)]).await;
    let (id, beside) = (consent(1, 42).id, consent(2, 43).id);
    for consent in [consent(1, 42), consent(2, 43)] {
        stores.consent_in(&acme, &consent, at(0, 0)).await;
    }
    let store = stores.store();
    let locking = async |id| {
        let unit = stores.begin(at(1, 0)).await;
        sure(store.lock_consent(unit, id).await, "lock_consent").0
    };

    let unit = sure(store.lock_tokens(locking(id).await).await, "lock_tokens");
    let again = store.lock_consent(unit, id).await.map(|(_, found)| found);
    let unit = stores.begin(at(1, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let late = store.lock_consent(unit, id).await.err();
    let said = installed();
    let bound = store.bind_installation(locking(beside).await, id, &said);
    let bound = bound.await.err();
    let ended = store.end_consent(locking(beside).await, id, ConsentOutcome::Lost);
    let ended = ended.await.err();

    assert_eq!(again, Ok(waiting(consent(1, 42), at(0, 0))));
    for misused in [late, bound, ended] {
        assert!(
            matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_consent`")),
            "{misused:?}"
        );
    }
}
