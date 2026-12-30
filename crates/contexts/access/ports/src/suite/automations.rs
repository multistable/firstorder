// SPDX-License-Identifier: Apache-2.0
//! The clauses of an automation's making: each kept once by its id, in its own organisation, with an actor of its own, and of its own kind, in an organisation that is there and was not removed, and only under the tokens' lock.

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, at, automation, case, far_ahead, keep_automations_token, members,
    organisation, sure, token,
};
use crate::{Automation, Automations, Failure, Store};

/// Asks the store of the organisation `of` to keep the automation `id` as the actor numbered `n`, in a unit of its own that has locked the tokens, and keeps the unit; returns what the store says that it kept.
async fn asked<S: Stores>(stores: &S, of: &str, id: &str, n: u8) -> Automation {
    let store = stores.store_of(&organisation(of));
    let unit = stores.begin_in(organisation(of), at(0, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let kept = store.automation(unit, &automation(id), actor(n)).await;
    let (unit, kept) = sure(kept, "automation");
    stores.finish(unit).await;
    kept
}

/// An organisation keeps one automation of an id, whose actor is an automation's; a second of the id writes nothing, and another organisation keeps one of its own.
///
/// Scenario: `acme` and `beta` are kept; `acme`'s store is asked for `deploys` as the actor 1, for `deploys` again as the actor 2, and for `checks` as the actor 3, and `beta`'s for `deploys` as the actor 1, each in a unit of its own that is kept; then a token is kept in `acme` for each of the actors 1, 2 and 3, as an automation's.
///
/// Expected behavior:
/// - `deploys` and `checks` are new in `acme`, and `deploys` is new in `beta`;
/// - the second `deploys` of `acme` finds the first kept;
/// - a token is kept for the actors 1 and 3, and that for the actor 2, whom no unit kept, is `Corrupt`.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_automation_is_kept_once_by_its_id_in_each_organisation<S: Stores>(stores: &S) {
    for id in [ORGANISATION, OTHER] {
        stores.members_in(&organisation(id), &[]).await;
    }

    let first = asked(stores, ORGANISATION, "deploys", 1).await;
    let again = asked(stores, ORGANISATION, "deploys", 2).await;
    let beside = asked(stores, ORGANISATION, "checks", 3).await;
    let elsewhere = asked(stores, OTHER, "deploys", 1).await;
    let store = stores.store();
    let mut refused = Vec::new();
    for n in [1, 2, 3] {
        let unit = stores.begin(far_ahead()).await;
        let kept = keep_automations_token(&store, unit, actor(n), &token(n)).await;
        refused.push(case(kept.err().as_ref()));
    }

    assert_eq!([first, beside, elsewhere], [Automation::New; 3]);
    assert_eq!(again, Automation::Kept);
    assert_eq!(refused, [None, Some("Corrupt"), None]);
}

/// No automation is kept in an organisation that is not there, or that was removed, even one of an id that is taken there.
///
/// Scenario: `acme`'s store is asked for `deploys` before `acme` is kept, and once it is; `acme` is then marked removed, and its store is asked for `deploys` again, and for `checks`.
///
/// Expected behavior:
/// - the second is new;
/// - each of the others finds no organisation, the third among them, whose id is taken.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn no_automation_is_kept_in_an_organisation_that_is_not_there<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);

    let mut met = vec![asked(stores, ORGANISATION, "deploys", 1).await];
    stores.members_in(&acme, &[]).await;
    met.push(asked(stores, ORGANISATION, "deploys", 1).await);
    stores.removed(&acme).await;
    met.push(asked(stores, ORGANISATION, "deploys", 2).await);
    met.push(asked(stores, ORGANISATION, "checks", 3).await);

    let none = Automation::NoOrganisation;
    assert_eq!(met, [none, Automation::New, none, none]);
}

/// An automation asked for as an actor that the store keeps already, a person's or another automation's, is corrupt, and is not kept, so that an actor is one automation.
///
/// Scenario: `acme` is kept, with a person, the actor 1, as its member, and `deploys` as the actor 2; `checks` is asked for as the actor 1, and as the actor 2, each in a unit of its own that has locked the tokens; and then as the actor 3.
///
/// Expected behavior:
/// - each of the first two is `Corrupt`;
/// - the third is new.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_automation_of_an_actor_that_is_kept_already_is_corrupt<S: Stores>(stores: &S) {
    members(stores, &organisation(ORGANISATION), &[actor(1)]).await;
    let deploys = asked(stores, ORGANISATION, "deploys", 2).await;

    let store = stores.store();
    let mut refused = Vec::new();
    for n in [1, 2] {
        let unit = stores.begin(at(0, 0)).await;
        let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
        let kept = store
            .automation(unit, &automation("checks"), actor(n))
            .await;
        refused.push(case(kept.err().as_ref()));
    }
    let checks = asked(stores, ORGANISATION, "checks", 3).await;

    assert_eq!(refused, [Some("Corrupt"); 2]);
    assert_eq!([deploys, checks], [Automation::New; 2]);
}

/// An automation kept in a unit that has not locked the tokens is misused, by a sentence that names the call that locks them, and is not kept.
///
/// Scenario: `acme` is kept; a unit that locks the tokens at no time asks for `deploys`; and a later unit, which locks them, asks for it again.
///
/// Expected behavior:
/// - the first is `Misused`, and its sentence names `lock_tokens`;
/// - the second is new.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn an_automation_kept_without_the_tokens_lock_is_misused<S: Stores>(stores: &S) {
    stores.members_in(&organisation(ORGANISATION), &[]).await;

    let unit = stores.begin(at(0, 0)).await;
    let misused = stores
        .store()
        .automation(unit, &automation("deploys"), actor(1))
        .await
        .err();
    let after = asked(stores, ORGANISATION, "deploys", 1).await;

    assert!(
        matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_tokens`")),
        "{misused:?}"
    );
    assert_eq!(after, Automation::New);
}
