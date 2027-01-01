// SPDX-License-Identifier: Apache-2.0
//! The clauses of who may be invited and bound: a member, and a person, so that neither an automation nor the platform is, even where the members hold its actor.

use access_domain::sign_in::Binding;

use crate::Store;
use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, actor, at, case, members, organisation, sure};
use crate::suite::sign_in::{found, identity, invitation, kept, read};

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

/// Whoever is no person is neither invited nor bound: an invitation or a binding kept for an automation, or for the platform, is `Corrupt`, and keeps nothing, whether or not the members hold its actor.
///
/// Scenario: in `acme`, the actor 1 is an automation's and the actor 2 is the platform's, and neither is a member; each is read by its actor, and kept as invited, and then as bound to an identity; then both are made members, by hand, and each is read and kept so again; last, whoever signs in is looked for by that identity.
///
/// Expected behavior:
/// - each is read as no member, and is `Corrupt` once the members hold it;
/// - each of the eight keepings is `Corrupt`;
/// - nobody is found by the identity.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn whoever_is_no_person_is_neither_invited_nor_bound<S: Stores>(stores: &S) {
    let acme = organisation(ORGANISATION);
    stores.automation_in(&acme, actor(1)).await;
    let unit = stores.begin(at(0, 0)).await;
    let (unit, _) = sure(stores.store().platform(unit, actor(2)).await, "platform");
    stores.finish(unit).await;

    let (mut reads, mut keepings) = (Vec::new(), Vec::new());
    for made_members in [&[][..], &[actor(1), actor(2)]] {
        stores.members_in(&acme, made_members).await;
        for n in [1, 2] {
            let met = read(stores, &acme, n).await;
            reads.push(met.map_err(|failure| case(Some(&failure))));
            for binding in [
                Binding::Invited(invitation(n)),
                Binding::Bound(identity("nobody")),
            ] {
                let refused = kept(stores, &acme, actor(n), &binding).await;
                keepings.push(case(refused.as_ref()));
            }
        }
    }
    let by_identity = found(stores, &acme, &identity("nobody"), None).await;

    let corrupt = Some("Corrupt");
    assert_eq!(reads, [Ok(None), Ok(None), Err(corrupt), Err(corrupt)]);
    assert_eq!(keepings, [corrupt; 8]);
    assert_eq!(by_identity, Ok(vec![]));
}
