// SPDX-License-Identifier: Apache-2.0
//! The clauses of what a caller is told of themselves: the address that is found by a credential is its own actor's and nobody else's; the end that is found is its own; and nothing is found by a credential of another organisation, of a pool, or by one that is kept no more.

use access_domain::{Token, TokenType};
use jiff::Timestamp;
use wire::Time;
use wire::access::OrganisationId;
use wire::board::ActorId;
use wire::policy::Email;

use crate::suite::browsers::{ago, kept, signed_out};
use crate::suite::given::{
    ORGANISATION, OTHER, actor, address_of, at, keep_automations_token, keep_persons_token,
    keep_pools_token, members, organisation, sure, token,
};
use crate::suite::{Stores, signed_in};
use crate::{CallerFacts, Callers};

/// How long a browser's sign-in lasts that is never used, in seconds: 12 hours.
const UNUSED: i64 = 43_200;

/// Returns the instant `seconds` after `time`.
fn after(time: Time, seconds: i64) -> Time {
    let micros = Timestamp::from(time).as_microsecond() + seconds * 1_000_000;
    sure(Timestamp::from_microsecond(micros), "an instant").into()
}

/// Returns the address by which [`members`] keeps `actor`, in the type by which it is published.
fn told(actor: ActorId) -> Email {
    sure(address_of(actor).as_str().parse(), "an address")
}

/// Returns the token of the type `type` of the organisation `id` whose 32 bytes are each `n`.
fn of_type(r#type: TokenType, id: &OrganisationId, n: u8) -> Token {
    Token::made(r#type, id, &[n; 32])
}

/// What is found by a token is its own actor's address, where that actor is a person, and that token's end; and nothing is found by a pool's, whose bearer is no actor.
///
/// Scenario: Grace and Ada are members of `acme`, and the actor 3 is its automation; a laptop's token is kept for Grace, one for Ada a minute later, one for the automation and one for a pool; each is asked for, and so is one that was never kept.
///
/// Expected behavior:
/// - Grace's gives her address and an end 30 days after it was kept, and Ada's hers and an end a minute later;
/// - the automation's gives no address, and an end 90 days after it was kept;
/// - the pool's gives nothing, and nor does the one that was never kept.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_gives_its_own_actors_address_and_its_own_end<S: Stores>(stores: &S) {
    const DAY: i64 = 86_400;
    let (acme, store) = (organisation(ORGANISATION), stores.store());
    members(stores, &acme, &[actor(1), actor(2)]).await;
    stores.automation_in(&acme, actor(3)).await;
    let automation = of_type(TokenType::Automation, &acme, 3);
    let pool = of_type(TokenType::Pool, &acme, 4);
    for (n, seconds) in [(1, 0), (2, 60)] {
        let unit = stores.begin(at(seconds, 0)).await;
        let address = address_of(actor(n));
        let keeping = keep_persons_token(&store, unit, &address, actor(n), &token(n)).await;
        stores.finish(sure(keeping, "a person's token")).await;
    }
    let unit = stores.begin(at(0, 0)).await;
    let unit = keep_automations_token(&store, unit, actor(3), &automation).await;
    let unit = sure(unit, "an automation's token");
    let named = sure("main".parse(), "a pool's id");
    let unit = keep_pools_token(&store, unit, &named, &pool).await;
    stores.finish(sure(unit, "a pool's token")).await;

    let mut found = Vec::new();
    for asked in [&token(1), &token(2), &automation, &pool, &token(5)] {
        found.push(sure(store.of_token(&asked.hash()).await, "of_token"));
    }

    let facts = |address, ends| Some(CallerFacts { address, ends });
    assert_eq!(
        found,
        [
            facts(Some(told(actor(1))), at(30 * DAY, 0)),
            facts(Some(told(actor(2))), at(30 * DAY + 60, 0)),
            facts(None, at(90 * DAY, 0)),
            None,
            None,
        ]
    );
}

/// What is found by a browser's sign-in is its own member's address, and an end 12 hours after the last use that is kept of it; and to ask is no use of it.
///
/// Scenario: Grace signed in from a browser an hour ago, by the database's clock, and Ada half an hour ago, and neither used theirs since; each is asked for twice.
///
/// Expected behavior:
/// - Grace's gives her address, and Ada's hers;
/// - each ends 12 hours after it was made, each time.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_sign_in_gives_its_own_members_address_and_its_own_end<S: Stores>(stores: &S) {
    let (acme, store) = (organisation(ORGANISATION), stores.store());
    members(stores, &acme, &[actor(1), actor(2)]).await;

    for (n, seconds) in [(1, 3_600), (2, 1_800)] {
        let made = ago(stores, &acme, seconds).await;
        let secret = kept(stores, &acme, made, actor(n), n).await;
        let secret = sure(secret, "keep_sign_in");
        let mut found = Vec::new();
        for _ in 0..2 {
            let asked = store.of_sign_in(secret.digest()).await;
            found.push(sure(asked, "of_sign_in"));
        }

        let facts = CallerFacts {
            address: Some(told(actor(n))),
            ends: after(made, UNUSED),
        };
        assert_eq!(found, [Some(facts.clone()), Some(facts)]);
    }
}

/// Nothing is found by a credential of another organisation, though the two have a member of one id, nor by a sign-in that was signed out of.
///
/// Scenario: the actor 1 is a member of `acme` and of `beta`; in `acme` a laptop's token is kept for them, and they are signed in from a browser; each is asked for in `beta` and in `acme`, and the sign-in again in `acme` once it was signed out of.
///
/// Expected behavior:
/// - in `beta`, nothing is found by either;
/// - in `acme`, each gives their address, and the sign-in nothing once it was signed out of.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn nothing_is_told_by_a_credential_that_is_not_the_organisations<S: Stores>(stores: &S) {
    let (acme, beta) = (organisation(ORGANISATION), organisation(OTHER));
    members(stores, &acme, &[actor(1)]).await;
    members(stores, &beta, &[actor(1)]).await;
    let (ours, elsewhere) = (stores.store_of(&acme), stores.store_of(&beta));
    let (address, laptop) = (address_of(actor(1)), token(1));
    let unit = stores.begin(at(0, 0)).await;
    let keeping = keep_persons_token(&ours, unit, &address, actor(1), &laptop).await;
    stores.finish(sure(keeping, "a person's token")).await;
    let secret = signed_in(stores, &acme, 0, actor(1), 1).await;

    let mut by_token = Vec::new();
    let mut by_sign_in = Vec::new();
    for store in [&elsewhere, &ours] {
        let found = sure(store.of_token(&laptop.hash()).await, "of_token");
        by_token.push(found.and_then(|facts| facts.address));
        let found = sure(store.of_sign_in(secret.digest()).await, "of_sign_in");
        by_sign_in.push(found.and_then(|facts| facts.address));
    }
    signed_out(stores, &acme, &secret).await;
    let found = sure(ours.of_sign_in(secret.digest()).await, "of_sign_in");
    by_sign_in.push(found.and_then(|facts| facts.address));

    let theirs = Some(told(actor(1)));
    assert_eq!(by_token, [None, theirs.clone()]);
    assert_eq!(by_sign_in, [None, theirs, None]);
}
