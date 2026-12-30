// SPDX-License-Identifier: Apache-2.0
//! Whose token a request shows: the token held to the type that its endpoint takes and to the organisation that its address names, then the actor of a live laptop's or the pool of a live pool's, why an ended one has none, and none for any other text, nor for a token of the other type or of another organisation, which is never looked up; and the refusal of a request that has no bearer.

use access_infrastructure::testing::Empty;
use access_ports::suite::Stores;
use firstorder_access_application::{
    Bearer, Failure, NoBearer, Store, Token, TokenType, When, actor_of, first_token,
    no_organisation, owners, pool_of, token_at,
};
use wire::board::ActorId;
use wire::object::Id;
use wire::policy::People;
use wire::{Code, Refusal, Sample};

use crate::given::{actor, address, elsewhere, organisation, ours, token};

/// 1 January 2001, 00:00:00 UTC, in microseconds since the Unix epoch: a token made then has ended by any clock that a test runs under.
const LONG_AGO: i64 = 978_307_200_000_000;

/// Returns the actor of a request that shows `shown` at the address of the tests' organisation, `test`, whose store `store` is, as an endpoint that takes a laptop's token asks for it: the token held to `test`, then read.
async fn asked<S: Store>(
    store: &S,
    shown: Option<&str>,
) -> Result<Result<ActorId, NoBearer>, Failure> {
    match token_at("test", shown, TokenType::Laptop) {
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
/// - the ended one has none, `Ended`;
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
            Err(NoBearer::Ended),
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
    let (unit, _) = store.live(unit, &[]).await.unwrap();
    let kept = Bearer::Pool(main.clone());
    let unit = store.keep_token(unit, &shown.hash(), &kept).await.unwrap();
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

/// A token that the store keeps for the other type's bearer signs nobody in: a laptop's kept for a pool has no actor, and a pool's kept for an actor has no pool.
///
/// Scenario: in a unit of now, the laptop's token 7 of `test` is kept for the pool `main`, and the pool's token 7 of `test` for Grace's actor 1; then the actor and the pool of each are asked.
///
/// Expected behavior:
/// - each of the four is `Unknown`: neither token has an actor, and neither has a pool.
#[tokio::test]
async fn a_token_kept_for_the_other_types_bearer_signs_nobody_in() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    let laptop = token(7);
    let pool = Token::made(TokenType::Pool, &ours(), &[7; 32]);
    let grace = address("grace@example.com");
    let unit = empty.begin_now(&ours()).await.unwrap();
    let (unit, _) = store.live(unit, &[]).await.unwrap();
    let main = Bearer::Pool("main".parse().unwrap());
    let unit = store.keep_token(unit, &laptop.hash(), &main).await.unwrap();
    let (unit, holder) = store.actor(unit, &grace, actor(1)).await.unwrap();
    let person = Bearer::Laptop(holder);
    let unit = store.keep_token(unit, &pool.hash(), &person).await.unwrap();
    empty.finish(unit).await;

    let actors = [
        actor_of(&store, &laptop).await,
        actor_of(&store, &pool).await,
    ];
    let pools = [pool_of(&store, &laptop).await, pool_of(&store, &pool).await];
    empty.remove().await.unwrap();

    assert_eq!(actors, [const { Ok(Err(NoBearer::Unknown)) }; 2]);
    assert_eq!(pools, [const { Ok(Err(NoBearer::Unknown)) }; 2]);
}

/// A token whose checksum is not that of what precedes it, one whose text names another organisation than the store's, and one of the other type have no bearer, and are refused before the store is asked anything; a token of the store's organisation, of the type asked, is looked up.
///
/// Scenario: the database of the store of `test` is removed, so that any call of the store fails; the actor is then asked, at the address of `test`, of the token 7 of `test` with the last character of its checksum changed, of the token 7 of `beta`, and of the token 7 of `test` as it was made; the store of `test` is asked, with no address, for the actor of the token 7 of `beta`, and for the pool of a pool's token of `beta`; and then for the actor of a pool's token of `test` and of one of `beta`, and for the pool of a laptop's token of each.
///
/// Expected behavior:
/// - the first has none, `Unknown`, and the second none, `Elsewhere`, with no failure of the store, since it was not asked;
/// - the third is a failure of the store, which was asked, and whose database is gone;
/// - the fourth and the fifth have none, `Elsewhere`, so that a caller that held the token to no address looks it up in no other organisation's store;
/// - each of the last four has none, `Unknown`, whatever its organisation, with no failure of the store.
#[tokio::test]
async fn a_token_refused_by_its_text_is_never_looked_up() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    empty.remove().await.unwrap();

    let wrong_sum = asked(&store, Some(&summed(&token(7)))).await;
    let other = asked(&store, Some(elsewhere(7).written())).await;
    let looked_up = asked(&store, Some(token(7).written())).await;
    let unaddressed = actor_of(&store, &elsewhere(7)).await;
    let pools =
        [ours(), organisation("beta")].map(|of| Token::made(TokenType::Pool, &of, &[7; 32]));
    let unaddressed_pool = pool_of(&store, &pools[1]).await;
    let actors = [
        actor_of(&store, &pools[0]).await,
        actor_of(&store, &pools[1]).await,
    ];
    let of_laptops = [
        pool_of(&store, &token(7)).await,
        pool_of(&store, &elsewhere(7)).await,
    ];

    assert_eq!(wrong_sum, Ok(Err(NoBearer::Unknown)));
    assert_eq!(other, Ok(Err(NoBearer::Elsewhere)));
    assert!(looked_up.is_err(), "{looked_up:?}");
    assert_eq!(unaddressed, Ok(Err(NoBearer::Elsewhere)));
    assert_eq!(unaddressed_pool, Ok(Err(NoBearer::Elsewhere)));
    assert_eq!(actors, [const { Ok(Err(NoBearer::Unknown)) }; 2]);
    assert_eq!(of_laptops, [const { Ok(Err(NoBearer::Unknown)) }; 2]);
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
                token_at(org, shown, TokenType::Laptop),
                Err(NoBearer::Unknown),
                "{org:?} {shown:?}"
            );
        }
        let expected = if org == "test" {
            Ok(ours.clone())
        } else {
            Err(NoBearer::Elsewhere)
        };
        let read = token_at(org, Some(ours.written()), TokenType::Laptop);
        assert_eq!(read, expected, "{org:?}");
    }
}

/// An endpoint takes one type of token and no other, whatever the organisation: a token of another type is answered as none of ours is.
///
/// Scenario: a laptop's token and a pool's, each of `test`, are read at the addresses of `test` and of `beta`, by an endpoint that takes a laptop's and by one that takes a pool's.
///
/// Expected behavior:
/// - each endpoint takes its own type's at `test`, and says `Elsewhere` of it at `beta`;
/// - each says `Unknown` of the other type's at both.
#[test]
fn an_endpoint_takes_one_type_of_token_and_no_other() {
    let of = |r#type| Token::made(r#type, &ours(), &[7; 32]);
    let (laptop, pool) = (of(TokenType::Laptop), of(TokenType::Pool));

    for (taken, other) in [(&laptop, &pool), (&pool, &laptop)] {
        let at = |org, shown: &Token| token_at(org, Some(shown.written()), taken.r#type());

        assert_eq!(at("test", taken), Ok(taken.clone()));
        assert_eq!(at("beta", taken), Err(NoBearer::Elsewhere));
        assert_eq!(at("test", other), Err(NoBearer::Unknown));
        assert_eq!(at("beta", other), Err(NoBearer::Unknown));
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

/// The refusal of a request that has no bearer is one for each reason, with one sentence and no details, so that no answer says more than the reason: which organisations there are, or of which type a token is.
///
/// Scenario: the refusal of each reason is made, and that of an address that names no organisation of the caller's by itself.
///
/// Expected behavior:
/// - a token not known is `not_signed_in`, one of another organisation `no_organisation`, and one that ended `token_ended`, each with its sentence and nothing else;
/// - the refusal of an address by itself is that of another organisation's token.
#[test]
fn a_request_with_no_bearer_is_refused_by_one_sentence_for_each_reason() {
    let refusals = [NoBearer::Unknown, NoBearer::Elsewhere, NoBearer::Ended].map(NoBearer::refusal);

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
            Refusal::new(Code::TokenEnded, "The request's token has ended."),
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
