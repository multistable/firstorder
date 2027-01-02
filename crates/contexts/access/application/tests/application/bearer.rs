// SPDX-License-Identifier: Apache-2.0
//! Whose token a request shows: the token held to the types that its endpoint takes and to the organisation that its address names, then the actor of a live laptop's or of a live automation's, or the pool of a live pool's, why an ended one has none, and none for any other text, nor for a token of another type or of another organisation, which is never looked up; and the refusal of a request that has no bearer. And, in `tokens`, a token ended by its id, and, in `workload`, whether whoever shows no token of ours is a workload that is expected.

#[cfg(test)]
mod tokens;
#[cfg(test)]
mod workload;

use access_infrastructure::testing::Empty;
use access_ports::suite::{
    LONG_AGO, Stores, keep_automations_token, keep_persons_token, keep_pools_token,
};
use firstorder_access_application::{
    Failure, First, NoBearer, Store, Token, TokenEnding, TokenType, When, actor_of, automation_of,
    first_token, no_organisation, owners, pool_of, token_at,
};
use wire::board::ActorId;
use wire::endpoints::Credential;
use wire::object::Id;
use wire::policy::People;
use wire::{Code, Refusal, Sample};

use crate::given::{actor, address, elsewhere, organisation, ours, time, token};

/// Returns the actor of a request that shows `shown` at the address of the tests' organisation, `test`, whose store `store` is, as an endpoint that takes a laptop's token asks for it: the token held to `test`, then read.
async fn asked<S: Store>(
    store: &S,
    shown: Option<&str>,
) -> Result<Result<ActorId, NoBearer>, Failure> {
    match token_at("test", shown, &[Credential::Laptop]) {
        Ok(token) => actor_of(store, &token).await,
        Err(why) => Ok(Err(why)),
    }
}

/// Returns `token`'s text with the last character of its checksum changed.
fn summed(token: &Token) -> String {
    let mut text = token.written().to_owned();
    let last = text.pop().unwrap();
    text.push(if last == 'A' { 'B' } else { 'A' });
    text
}

/// A live token's bearer is its actor; an ended token has none, told apart; and no other text has one.
///
/// Scenario: the first token, of 32 bytes of 6, is kept for the sample people's owner with the id 1 in a unit of 1 January 2001, so that it has ended; then the first token, of 32 bytes of 7, is kept for them now; then the actor is asked, at the organisation's own address, of nothing, of a text that is no token, of a token that the store does not keep, of the ended one, and of the live one.
///
/// Expected behavior:
/// - the first three have none, `Unknown`;
/// - the ended one has none, `Ended`, since it ran out, 30 days after it was made;
/// - the live one is the actor 1's.
#[tokio::test]
async fn a_live_tokens_bearer_is_its_actor_and_no_other_text_has_one() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let owners = owners(&People::samples().remove(0));
    let actor = ActorId::numbered(1);
    let (ended, kept, stranger) = (token(6), token(7), token(8));
    let unit = empty.begin_at(&ours(), LONG_AGO).await.unwrap();
    let (unit, _) = first_token(&store, unit, &owners, When::NoneIsLive, actor, &ended)
        .await
        .unwrap();
    empty.finish(unit).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, _) = first_token(&store, unit, &owners, When::NoneIsLive, actor, &kept)
        .await
        .unwrap();
    empty.finish(unit).await;

    let shown = [
        asked(&store, None).await.unwrap(),
        asked(&store, Some("not a token")).await.unwrap(),
        asked(&store, Some(stranger.written())).await.unwrap(),
        asked(&store, Some(ended.written())).await.unwrap(),
        asked(&store, Some(kept.written())).await.unwrap(),
    ];
    empty.remove().await.unwrap();

    assert_eq!(
        shown,
        [
            Err(NoBearer::Unknown),
            Err(NoBearer::Unknown),
            Err(NoBearer::Unknown),
            Err(NoBearer::Ended(TokenEnding::RanOut(time(
                "2001-01-31T00:00:00Z"
            )))),
            Ok(actor),
        ]
    );
}

/// A pool's live token has its pool for bearer, and is the way in of no person.
///
/// Scenario: a pool's token of `test`, of 32 bytes of 7, is kept for the pool `main` in a unit of now, and its pool is asked; then it is given as the first token of the sample people's owner.
///
/// Expected behavior:
/// - it is the pool `main`'s;
/// - as a first token it is `Misused`.
#[tokio::test]
async fn a_pools_live_tokens_bearer_is_its_pool() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let shown = Token::made(TokenType::Pool, &ours(), &[7; 32]);
    let main: Id = "main".parse().unwrap();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let unit = keep_pools_token(&store, unit, &main, &shown).await.unwrap();
    empty.finish(unit).await;

    let found = pool_of(&store, &shown).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let owners = owners(&People::samples().remove(0));
    let actor = ActorId::numbered(1);
    let first = first_token(&store, unit, &owners, When::Always, actor, &shown)
        .await
        .err();
    empty.remove().await.unwrap();

    assert_eq!(found, Ok(Ok(main)));
    assert!(matches!(first, Some(Failure::Misused(_))), "{first:?}");
}

/// An automation's live token has the automation's own actor for bearer, is the way in of no person, and does not count as an owner's.
///
/// Scenario: the automation's actor 9 is kept by hand in `test`; an automation's token of `test`, of 32 bytes of 7, is kept for it in a unit of now, and its automation is asked; then it is given as the first token of the sample people's owner; and then the laptop's token 7 is, only where no owner holds a live one.
///
/// Expected behavior:
/// - it is the actor 9's;
/// - as a first token it is `Misused`, and the laptop's is kept.
#[tokio::test]
async fn an_automations_live_tokens_bearer_is_its_own_actor() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let shown = Token::made(TokenType::Automation, &ours(), &[7; 32]);
    empty.automation_in(&ours(), actor(9)).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let unit = keep_automations_token(&store, unit, actor(9), &shown)
        .await
        .unwrap();
    empty.finish(unit).await;

    let found = automation_of(&store, &shown).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let owners = owners(&People::samples().remove(0));
    let first = first_token(&store, unit, &owners, When::Always, actor(1), &shown)
        .await
        .err();
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, laptop) = first_token(&store, unit, &owners, When::NoneIsLive, actor(1), &token(7))
        .await
        .unwrap();
    empty.finish(unit).await;
    empty.remove().await.unwrap();

    assert_eq!(found, Ok(Ok(actor(9))));
    assert!(matches!(first, Some(Failure::Misused(_))), "{first:?}");
    assert_eq!(laptop, First::Kept(actor(1)));
}

/// A token that the store keeps for another type's bearer signs nobody in: a laptop's kept for a pool or for an automation has no actor, a pool's kept for an actor has no pool, and an automation's kept for a person is no automation's.
///
/// Scenario: in a unit of now, the laptop's token 7 of `test` is kept for the pool `main`, the pool's token 7 of `test` for Grace's actor 1, and the automation's token 7 of `test` for that actor; the automation's actor 9 is kept by hand, and the laptop's token 8 for it; then the actor, the automation and the pool of each are asked.
///
/// Expected behavior:
/// - each of the twelve is `Unknown`: no token has an actor, an automation or a pool.
#[tokio::test]
async fn a_token_kept_for_the_other_types_bearer_signs_nobody_in() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let (laptop, another) = (token(7), token(8));
    let [pool, automation] = [TokenType::Pool, TokenType::Automation]
        .map(|r#type| Token::made(r#type, &ours(), &[7; 32]));
    let (main, grace) = ("main".parse().unwrap(), address("grace@example.com"));
    empty.automation_in(&ours(), actor(9)).await;
    let unit = empty.begin_now(&ours()).await.unwrap();
    let mut unit = keep_pools_token(&store, unit, &main, &laptop)
        .await
        .unwrap();
    for token in [&pool, &automation] {
        unit = keep_persons_token(&store, unit, &grace, actor(1), token)
            .await
            .unwrap();
    }
    let unit = keep_automations_token(&store, unit, actor(9), &another)
        .await
        .unwrap();
    empty.finish(unit).await;

    let (mut actors, mut pools) = (Vec::new(), Vec::new());
    for token in [&laptop, &another, &pool, &automation] {
        actors.push(actor_of(&store, token).await);
        actors.push(automation_of(&store, token).await);
        pools.push(pool_of(&store, token).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(actors, vec![Ok(Err(NoBearer::Unknown)); 8]);
    assert_eq!(pools, vec![Ok(Err(NoBearer::Unknown)); 4]);
}

/// A token whose checksum is not that of what precedes it, one whose text names another organisation than the store's, and one of another type have no bearer, and are refused before the store is asked anything; a token of the store's organisation, of the type asked, is looked up.
///
/// Scenario: the database of the store of `test` is removed, so that any call of the store fails; the actor is then asked, at the address of `test`, of the token 7 of `test` with the last character of its checksum changed, of the token 7 of `beta`, and of the token 7 of `test` as it was made; the store of `test` is asked, with no address, for the actor of the token 7 of `beta`, for the pool of a pool's token of `beta`, and for the automation of an automation's token of `beta`; and then, of `test` and of `beta`, for the actor of a pool's token and of an automation's, and for the pool and the automation of a laptop's.
///
/// Expected behavior:
/// - the first has none, `Unknown`, and the second none, `Elsewhere`, with no failure of the store, since it was not asked;
/// - the third is a failure of the store, which was asked, and whose database is gone;
/// - the fourth, the fifth and the sixth have none, `Elsewhere`, so that a caller that held the token to no address looks it up in no other organisation's store;
/// - each of the last eight has none, `Unknown`, whatever its organisation, with no failure of the store.
#[tokio::test]
async fn a_token_refused_by_its_text_is_never_looked_up() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    empty.remove().await.unwrap();

    let wrong_sum = asked(&store, Some(&summed(&token(7)))).await;
    let other = asked(&store, Some(elsewhere(7).written())).await;
    let looked_up = asked(&store, Some(token(7).written())).await;
    let unaddressed = actor_of(&store, &elsewhere(7)).await;
    let beta = organisation("beta");
    let theirs = |r#type| Token::made(r#type, &beta, &[7; 32]);
    let unaddressed_pool = pool_of(&store, &theirs(TokenType::Pool)).await;
    let unaddressed_automation = automation_of(&store, &theirs(TokenType::Automation)).await;
    let (mut actors, mut pools) = (Vec::new(), Vec::new());
    for of in [&ours(), &beta] {
        for r#type in [TokenType::Pool, TokenType::Automation] {
            actors.push(actor_of(&store, &Token::made(r#type, of, &[7; 32])).await);
        }
        let laptop = Token::made(TokenType::Laptop, of, &[7; 32]);
        actors.push(automation_of(&store, &laptop).await);
        pools.push(pool_of(&store, &laptop).await);
    }

    assert_eq!(wrong_sum, Ok(Err(NoBearer::Unknown)));
    assert_eq!(other, Ok(Err(NoBearer::Elsewhere)));
    assert!(looked_up.is_err(), "{looked_up:?}");
    assert_eq!(unaddressed, Ok(Err(NoBearer::Elsewhere)));
    assert_eq!(unaddressed_pool, Ok(Err(NoBearer::Elsewhere)));
    assert_eq!(unaddressed_automation, Ok(Err(NoBearer::Elsewhere)));
    assert_eq!(actors, vec![Ok(Err(NoBearer::Unknown)); 6]);
    assert_eq!(pools, vec![Ok(Err(NoBearer::Unknown)); 2]);
}

/// A request that shows no token of ours is not signed in whatever its address gives for the organisation, and one that shows a token of ours is told that the address names none of its organisations by one answer, whatever that text is: another's id, nobody's, or no id.
///
/// Scenario: the token that a request shows is read at an address whose organisation is each of `test`, `beta`, `Test`, `te`, `t`, the empty text and `test/x`, with no token, with a text that is no token, with the token 7 of `test` whose checksum's last character is changed, and with the token 7 of `test`.
///
/// Expected behavior:
/// - the first three are `Unknown` at every address;
/// - the last is the token itself at `test`, and `Elsewhere` at every other address.
#[test]
fn an_address_is_held_to_the_organisation_that_the_token_names_alone() {
    let ours = token(7);
    let summed = summed(&ours);

    for org in ["test", "beta", "Test", "te", "t", "", "test/x"] {
        for shown in [None, Some("not a token"), Some(summed.as_str())] {
            assert_eq!(
                token_at(org, shown, &[Credential::Laptop]),
                Err(NoBearer::Unknown),
                "{org:?} {shown:?}"
            );
        }
        let expected = if org == "test" {
            Ok(ours.clone())
        } else {
            Err(NoBearer::Elsewhere)
        };
        let read = token_at(org, Some(ours.written()), &[Credential::Laptop]);
        assert_eq!(read, expected, "{org:?}");
    }
}

/// An endpoint takes the types of token that its row says and no other, whatever the organisation: a token of another type is answered as none of ours is.
///
/// Scenario: a token of each type, of `test`, is read at the addresses of `test` and of `beta`, by an endpoint that a laptop's token alone opens, by one that a pool's alone does, by one that a laptop's, an automation's and a browser's sign-in open, and by one that an attempt's token alone opens, which is no token of these.
///
/// Expected behavior:
/// - each endpoint takes each type that opens it at `test`, and says `Elsewhere` of it at `beta`;
/// - each says `Unknown` of any other type's at both.
#[test]
fn an_endpoint_takes_the_types_of_token_that_it_names_and_no_other() {
    let (laptop, pool, automation) = (TokenType::Laptop, TokenType::Pool, TokenType::Automation);

    let people = &[
        Credential::Laptop,
        Credential::Automation,
        Credential::SignIn,
    ];

    for (opened_by, taken, others) in [
        (
            &[Credential::Laptop][..],
            vec![laptop],
            vec![pool, automation],
        ),
        (&[Credential::Pool], vec![pool], vec![laptop, automation]),
        (people, vec![laptop, automation], vec![pool]),
        (
            &[Credential::Attempt],
            vec![],
            vec![laptop, pool, automation],
        ),
    ] {
        let shown = |r#type| Token::made(r#type, &ours(), &[7; 32]);
        let at = |org, r#type| token_at(org, Some(shown(r#type).written()), opened_by);

        for one in taken {
            assert_eq!(at("test", one), Ok(shown(one)), "{opened_by:?}");
            assert_eq!(at("beta", one), Err(NoBearer::Elsewhere), "{opened_by:?}");
        }
        for other in others {
            for org in ["test", "beta"] {
                let met = at(org, other);
                assert_eq!(met, Err(NoBearer::Unknown), "{opened_by:?} {other:?} {org}");
            }
        }
    }
}

/// The refusal of an address that names no organisation of the caller's is one, `no_organisation`, with one sentence and no details, so that no answer says which case it was.
///
/// Scenario: the refusal is made.
///
/// Expected behavior:
/// - it is `no_organisation` with its sentence, and nothing else.
#[test]
fn no_organisation_says_one_sentence_and_nothing_of_the_case() {
    let refusal = no_organisation();

    assert_eq!(
        refusal,
        Refusal::new(
            Code::NoOrganisation,
            "The address names no organisation of the caller's."
        )
    );
}

/// The refusal of a request that has no bearer is one for each reason, with one sentence and no details, so that no answer says more than the reason: which organisations there are, or of which type a token is; but that a token's end is said as it was, run out or sooner, and when.
///
/// Scenario: the refusal of each reason is made, and that of an address that names no organisation of the caller's by itself.
///
/// Expected behavior:
/// - a token not known is `not_signed_in`, one of another organisation `no_organisation`, and one that ran out, and one that was ended before its time, `token_ended`, each with its sentence and nothing else;
/// - the refusal of an address by itself is that of another organisation's token.
#[test]
fn a_request_with_no_bearer_is_refused_by_one_sentence_for_each_reason() {
    let end = time("2027-01-31T00:00:00Z");
    let refusals = [
        NoBearer::Unknown,
        NoBearer::Elsewhere,
        NoBearer::Ended(TokenEnding::RanOut(end)),
        NoBearer::Ended(TokenEnding::EndedSooner(end)),
    ]
    .map(NoBearer::refusal);

    assert_eq!(
        refusals,
        [
            Refusal::new(
                Code::NotSignedIn,
                "The request shows no token of ours that this endpoint takes and the program keeps."
            ),
            Refusal::new(
                Code::NoOrganisation,
                "The address names no organisation of the caller's."
            ),
            Refusal::new(
                Code::TokenEnded,
                "The request's token ran out at 2027-01-31T00:00:00Z."
            ),
            Refusal::new(
                Code::TokenEnded,
                "The request's token was ended at 2027-01-31T00:00:00Z, before its time."
            ),
        ]
    );
    assert_eq!(no_organisation(), refusals[1]);
}

/// The organisation that `wire` reads from a token's text, for a program that holds a token and calls with it, is the one that the token was made of, so that the two readings of a token's text never part.
///
/// Scenario: a laptop's token is made of each of four organisations, `ab`, `test`, `a-1` and `z9-`, of 32 bytes of 7, and of 32 bytes of 255, whose characters in the URL-safe alphabet hold underscores.
///
/// Expected behavior:
/// - `wire::organisation_of` reads each token's own organisation from its text.
#[test]
fn wire_reads_the_organisation_that_a_token_was_made_of() {
    for name in ["ab", "test", "a-1", "z9-"] {
        for byte in [7, 255] {
            let organisation = organisation(name);
            let token = Token::made(TokenType::Laptop, &organisation, &[byte; 32]);

            assert_eq!(
                wire::organisation_of(token.written()),
                Some(organisation),
                "{name} {byte}"
            );
        }
    }
}
