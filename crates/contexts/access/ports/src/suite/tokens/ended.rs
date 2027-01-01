// SPDX-License-Identifier: Apache-2.0
//! The clauses of a token's end before its time: it is found by its id and ended by it, under the tokens' lock, once, and by its own organisation's store alone; and that of the list of those that have not ended.

use access_domain::token::lasts;
use access_domain::{Bearer, TokenEnding, TokenType};
use wire::Time;
use wire::access::TokenId;
use wire::board::ActorId;

use crate::suite::Stores;
use crate::suite::given::{
    ORGANISATION, OTHER, actor, at, case, email, organisation, pool, sure, token,
};
use crate::{Failure, Found, KeptToken, SignIns as _, Store, Tokens as _};

/// Keeps the token `n` of `acme` for `bearer`, whose actor the store keeps already where it is an actor's, in `unit`, keeps the unit, and returns the id that the store drew for the token.
async fn made<S: Stores>(
    stores: &S,
    unit: <S::Store as Store>::Unit,
    n: u8,
    bearer: &Bearer,
) -> TokenId {
    let store = stores.store();
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    let kept = store.keep_token(unit, &token(n).hash(), bearer).await;
    let (unit, id) = sure(kept, "keep_token");
    stores.finish(unit).await;
    id
}

/// Returns what the store of the organisation `org` finds of the token `id`, in a unit of it at `seconds` that locks the tokens and writes nothing.
async fn found<S: Stores>(stores: &S, org: &str, seconds: i64, id: TokenId) -> Option<KeptToken> {
    let store = stores.store_of(&organisation(org));
    let unit = stores.begin_in(organisation(org), at(seconds, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    sure(store.kept_token(unit, id).await, "kept_token").1
}

/// Returns the tokens that the store of the organisation `org` lists in a unit of it at `seconds`, each of them, or those of the actor `whose` where it names one.
async fn listed<S: Stores>(
    stores: &S,
    org: &str,
    seconds: i64,
    whose: Option<ActorId>,
) -> Vec<KeptToken> {
    let store = stores.store_of(&organisation(org));
    let unit = stores.begin_in(organisation(org), at(seconds, 0)).await;
    sure(store.live_tokens(unit, whose).await, "live_tokens").1
}

/// Ends the token `id` by the store of the organisation `org`, in a unit of it at `seconds` that locks the tokens and is kept where the store ended the token; returns what it failed with.
async fn ended<S: Stores>(stores: &S, org: &str, seconds: i64, id: TokenId) -> Option<Failure> {
    let store = stores.store_of(&organisation(org));
    let unit = stores.begin_in(organisation(org), at(seconds, 0)).await;
    let unit = sure(store.lock_tokens(unit).await, "lock_tokens");
    match store.end_token(unit, id).await {
        Ok((unit, _)) => {
            stores.finish(unit).await;
            None
        }
        Err(failure) => Some(failure),
    }
}

/// Returns the live token `id` of `bearer` that was made at `made`, as a store tells of it: it ends as its type has lasted.
fn standing(id: TokenId, bearer: &Bearer, made: Time) -> KeptToken {
    KeptToken {
        id,
        bearer: bearer.clone(),
        made,
        ends: made.plus_seconds(lasts(bearer.r#type())),
        live: true,
    }
}

/// Returns `kept` as a store tells of it once it ended at `ends`.
fn over(kept: KeptToken, ends: Time) -> KeptToken {
    KeptToken {
        ends,
        live: false,
        ..kept
    }
}

/// A token is found by the id that the store drew for it as it kept it, and ended by that id, at the unit's time; its hash is then read as an ended one's, and every other token stays as it was.
///
/// Scenario: Grace's token 1, by her laptop, and the tokens 2 and 3 of the pool `main` are kept, each in a unit of its own by the database's clock. One unit finds the three by their ids and ends the first two, and is kept; the three are then read by their hashes.
///
/// Expected behavior:
/// - the three ids differ, and each token is found as its bearer's, live, ending as long after it was made as its type lasts;
/// - each of the two is answered as it was, but ended, at the unit's time;
/// - by their hashes, the two have ended, before their time and at the unit's, and the token 3 is live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_ended_by_its_id_and_no_other_is<S: Stores>(stores: &S) {
    let store = stores.store();
    let acme = || stores.begin_by_clock(organisation(ORGANISATION));
    let grace = email("grace@example.com");
    let (unit, person) = sure(store.actor(acme().await, &grace, actor(1)).await, "actor");
    stores.finish(unit).await;
    let (laptop, main) = (Bearer::Laptop(person), Bearer::Pool(pool("main")));
    let first = made(stores, acme().await, 1, &laptop).await;
    let second = made(stores, acme().await, 2, &main).await;
    let third = made(stores, acme().await, 3, &main).await;

    let mut unit = sure(store.lock_tokens(acme().await).await, "lock_tokens");
    let mut before = Vec::new();
    for id in [first, second, third] {
        let kept;
        (unit, kept) = sure(store.kept_token(unit, id).await, "kept_token");
        before.push(sure(kept.ok_or("no token of the id"), "kept_token"));
    }
    let (unit, one) = sure(store.end_token(unit, first).await, "end_token");
    let (unit, two) = sure(store.end_token(unit, second).await, "end_token");
    let (unit, now) = sure(store.now(unit).await, "now");
    stores.finish(unit).await;
    let mut read = Vec::new();
    for n in 1..=3 {
        read.push(sure(store.token(&token(n).hash()).await, "token"));
    }

    assert!(first != second && second != third && first != third);
    let bearers = [(first, &laptop), (second, &main), (third, &main)];
    for (kept, (id, bearer)) in before.iter().zip(bearers) {
        assert_eq!(*kept, standing(id, bearer, kept.made));
    }
    let ended: Vec<KeptToken> = before
        .into_iter()
        .take(2)
        .map(|kept| over(kept, now))
        .collect();
    assert_eq!([one, two], *ended);
    let sooner = Found::Ended(TokenEnding::EndedSooner(now));
    assert_eq!(read, [sooner.clone(), sooner, Found::Live(main)]);
}

/// The tokens that are listed are the organisation's own that have not ended by the unit's time, whoever they are given to, in the order of their ids; and, of one actor, theirs alone.
///
/// Scenario: Grace's tokens 1 and 2, by her laptop, and the token 3 of the pool `main` are kept in `acme` at 0 s, and the token 1 is ended at 10 s. The tokens of `acme` are listed at 5 s, at 20 s, and at the instant at which a laptop's has lasted; those of Grace, and of an actor who has none, at 20 s; and those of `beta` at 20 s. No unit of a list locks the tokens.
///
/// Expected behavior:
/// - at 5 s the three are listed, in the order of their ids, each as it was made; at 20 s the tokens 2 and 3; and at that instant the token 3 alone;
/// - of Grace, the token 2 is listed alone, and of the other actor none;
/// - `beta` lists none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn the_live_tokens_are_listed_and_an_actors_own_where_one_is_named<S: Stores>(
    stores: &S,
) {
    let grace = email("grace@example.com");
    let unit = stores.begin(at(0, 0)).await;
    let (unit, person) = sure(stores.store().actor(unit, &grace, actor(1)).await, "actor");
    stores.finish(unit).await;
    let (laptop, main) = (Bearer::Laptop(person), Bearer::Pool(pool("main")));
    let zero = async || stores.begin(at(0, 0)).await;
    let ended_first = made(stores, zero().await, 1, &laptop).await;
    let second = made(stores, zero().await, 2, &laptop).await;
    let second = standing(second, &laptop, at(0, 0));
    let third = made(stores, zero().await, 3, &main).await;
    let third = standing(third, &main, at(0, 0));
    let first = standing(ended_first, &laptop, at(0, 0));
    let mut all = vec![first, second.clone(), third.clone()];

    let before = listed(stores, ORGANISATION, 5, None).await;
    let end = ended(stores, ORGANISATION, 10, ended_first).await;
    let after = listed(stores, ORGANISATION, 20, None).await;
    let lasted = i64::from(lasts(TokenType::Laptop));
    let later = listed(stores, ORGANISATION, lasted, None).await;
    let own = listed(stores, ORGANISATION, 20, Some(person)).await;
    let nobodys = listed(stores, ORGANISATION, 20, Some(actor(9))).await;
    let theirs = listed(stores, OTHER, 20, None).await;

    assert_eq!(case(end.as_ref()), None);
    all.sort_by_key(|kept| kept.id);
    assert_eq!(before, all);
    all.retain(|kept| kept.id != ended_first);
    assert_eq!(after, all);
    assert_eq!(later, [third]);
    assert_eq!(own, [second]);
    assert_eq!([nobodys, theirs], [const { Vec::new() }; 2]);
}

/// A token is ended once, and one that ran out, or that the organisation does not keep, is not ended: each such end is `Corrupt`, and leaves when the token ended as it was.
///
/// Scenario: the tokens 1 and 2 of the pool `main` are kept at 0 s. The token 1 is ended at 10 s, and again at 20 s; the token 2 at the instant at which its type has lasted; and an id that no token has at 20 s. Each of the three is then looked for by its id, at 30 s and, the token 2, at the instant at which its type has lasted.
///
/// Expected behavior:
/// - the first end is kept, and each of the other three is `Corrupt`;
/// - the token 1 ended at 10 s, and the token 2 as its type has lasted, which at 30 s it has not and at that instant it has;
/// - the id that no token has finds none.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_that_has_ended_is_not_ended_again<S: Stores>(stores: &S) {
    let main = Bearer::Pool(pool("main"));
    let first = made(stores, stores.begin(at(0, 0)).await, 1, &main).await;
    let second = made(stores, stores.begin(at(0, 0)).await, 2, &main).await;
    let nobodys = TokenId::numbered(9);
    let lasted = i64::from(lasts(TokenType::Pool));

    let mut answers = Vec::new();
    for (seconds, id) in [(10, first), (20, first), (lasted, second), (20, nobodys)] {
        let failure = ended(stores, ORGANISATION, seconds, id).await;
        answers.push(case(failure.as_ref()));
    }
    let then = [
        found(stores, ORGANISATION, 30, first).await,
        found(stores, ORGANISATION, 30, second).await,
        found(stores, ORGANISATION, lasted, second).await,
        found(stores, ORGANISATION, 30, nobodys).await,
    ];

    let corrupt = Some("Corrupt");
    assert_eq!(answers, [None, corrupt, corrupt, corrupt]);
    assert_eq!(
        then,
        [
            Some(over(standing(first, &main, at(0, 0)), at(10, 0))),
            Some(standing(second, &main, at(0, 0))),
            Some(over(standing(second, &main, at(0, 0)), at(lasted, 0))),
            None,
        ]
    );
}

/// A token looked for by its id, or ended, in a unit that has not locked the tokens is misused, by a sentence that names the call that locks them, and no token is ended.
///
/// Scenario: the token 1 of the pool `main` is kept at 0 s; a unit at 1 s looks for it by its id, and another ends it, and neither has locked the tokens; the token is then looked for under the lock.
///
/// Expected behavior:
/// - each of the two is `Misused`, and its sentence names `lock_tokens`;
/// - the token is live.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_found_or_ended_without_the_tokens_lock_is_misused<S: Stores>(stores: &S) {
    let store = stores.store();
    let main = Bearer::Pool(pool("main"));
    let id = made(stores, stores.begin(at(0, 0)).await, 1, &main).await;

    let sought = store.kept_token(stores.begin(at(1, 0)).await, id).await;
    let over = store.end_token(stores.begin(at(1, 0)).await, id).await;
    let after = found(stores, ORGANISATION, 2, id).await;

    for misused in [sought.err(), over.err()] {
        assert!(
            matches!(&misused, Some(Failure::Misused(said)) if said.contains("`lock_tokens`")),
            "{misused:?}"
        );
    }
    assert!(after.is_some_and(|kept| kept.live), "no token was ended");
}

/// A token of one organisation is neither found by its id nor ended by another's store, in a unit that is bound to that other: its end is `Corrupt`, as that of a token that nobody keeps is, and leaves it live.
///
/// Scenario: the token 1 of the pool `main` is kept in `acme` at 0 s; `beta`'s store looks for its id at 1 s, and ends it at 2 s, each in a unit of `beta` that has locked its tokens; `acme`'s store then looks for it at 3 s.
///
/// Expected behavior:
/// - `beta` finds none, and its end is `Corrupt`;
/// - in `acme`, the token is live, and ends as its type has lasted.
///
/// # Panics
///
/// Where the store does not do what the clause states, as an assertion does.
pub async fn a_token_is_neither_found_nor_ended_by_another_organisation<S: Stores>(stores: &S) {
    let main = Bearer::Pool(pool("main"));
    let id = made(stores, stores.begin(at(0, 0)).await, 1, &main).await;

    let theirs = found(stores, OTHER, 1, id).await;
    let refused = ended(stores, OTHER, 2, id).await;
    let ours = found(stores, ORGANISATION, 3, id).await;

    assert_eq!(theirs, None);
    assert_eq!(case(refused.as_ref()), Some("Corrupt"));
    assert_eq!(ours, Some(standing(id, &main, at(0, 0))));
}
