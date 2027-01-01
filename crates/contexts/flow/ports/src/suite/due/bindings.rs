// SPDX-License-Identifier: Apache-2.0
//! The clauses of the effects (acts owed outside) that a consent owes: one is kept apart from a card's, also where the two are of one id, and is found due while the forge rests, which holds a card's back.

use std::num::NonZeroU16;

use flow_domain::EffectKey;
use wire::access::ConsentId;
use wire::board::CardId;

use super::effects::{both_ways, due, locked, owed};
use crate::Effects;
use crate::suite::Stores;
use crate::suite::given::{ORGANISATION, OTHER, at, case, organisation, sure};

/// The reading of the pulls of the card numbered 1, by its key.
const READING: EffectKey = EffectKey::ReadPulls(CardId::numbered(1));

/// The binding that the consent of the card 1's id owes, by its key.
const BINDING: EffectKey = EffectKey::BindInstallation(ConsentId::numbered(1));

/// The binding that a consent owes is kept apart from the reading that a card owes, also where the two are of one id: each is owed once, is read by its own key and by its own id, and is removed alone.
///
/// Scenario: the card 1 owes the reading of its pulls, due at 1 s, and the consent of that same id owes the binding of its installation, due at 2 s. A unit that locked the consent's owes it another. Each is read both ways; the card's is then removed, and each is read both ways again.
///
/// Expected behavior:
/// - the two have ids of their own, and the consent's is known by its key, due at 2 s, with no try;
/// - the second that the consent would owe is `Misused`;
/// - each is read as it was owed, both ways; once the card's is removed, it is read neither way, and the consent's as it was.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consents_effect_is_kept_apart_from_a_cards_of_the_same_id<S: Stores>(stores: &S) {
    let ours = organisation(ORGANISATION);
    let effects = stores.effects_of(&ours);
    let cards = owed(stores, &ours, READING, at(1, 0)).await;
    let consents = owed(stores, &ours, BINDING, at(2, 0)).await;
    let unit = locked(stores, &ours, BINDING).await;
    let twice = effects.owe(unit, BINDING, at(3, 0)).await.err();
    let kept = [
        both_ways(stores, &ours, &cards).await,
        both_ways(stores, &ours, &consents).await,
    ];
    let unit = locked(stores, &ours, READING).await;
    let unit = effects.remove_effect(unit, &cards).await;
    stores.finish(sure(unit, "remove_effect")).await;
    let left = [
        both_ways(stores, &ours, &cards).await,
        both_ways(stores, &ours, &consents).await,
    ];

    assert_ne!(cards.id, consents.id);
    let as_owed = (consents.key, consents.tries, consents.due, consents.ends);
    assert_eq!(as_owed, (BINDING, 0, at(2, 0), None));
    assert_eq!(case(twice.as_ref()), Some("Misused"), "{twice:?}");
    assert_eq!(kept, [[Some(cards); 2], [Some(consents); 2]]);
    assert_eq!(left, [[None; 2], [Some(consents); 2]]);
}

/// While the forge rests, the binding that a consent owes is read as due, and its organisation as one that owes what is due, and the reading that a card owes is not; once the rest has ended, both are.
///
/// Scenario: `acme` owes the reading of its card 1, due at 1 s, and the binding of the consent 1, due at 2 s; `beta` owes a reading alone, due at 1 s. At 5 s, those of `acme` and of `beta` that are due are read, and which organisations owe what is due, while the forge rests until a microsecond later, and where its rest ends then.
///
/// Expected behavior:
/// - while it rests, `acme`'s binding alone is due, and `acme` alone owes what is due;
/// - once the rest has ended, `acme`'s reading is due and then its binding, and `beta`'s reading, and both organisations owe what is due.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_consents_effect_is_due_while_the_forge_rests<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    let reading = owed(stores, &acme, READING, at(1, 0)).await;
    let binding = owed(stores, &acme, BINDING, at(2, 0)).await;
    let others = owed(stores, &beta, READING, at(1, 0)).await;
    let ten = sure(NonZeroU16::new(10).ok_or("zero"), "a limit");

    let mut found = Vec::new();
    for rest in [at(5, 1), at(5, 0)] {
        let mut each = Vec::new();
        for id in [&acme, &beta] {
            let effects = stores.effects_of(id);
            let read = effects.due_effects(at(5, 0), Some(rest), ten).await;
            each.push(sure(read, "due_effects"));
        }
        found.push((each, due(stores, at(5, 0), Some(rest)).await));
    }

    let resting = (vec![vec![binding], vec![]], vec![acme.clone()]);
    let rested = (vec![vec![reading, binding], vec![others]], vec![acme, beta]);
    assert_eq!(found, [resting, rested]);
}
