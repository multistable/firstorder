// SPDX-License-Identifier: Apache-2.0
//! A token's bearer: the token that a request shows held to the organisation that its address names, then the actor and the type of a live token, why an ended one has none, and none for any other text, nor for a token of another organisation, which is never looked up.

use access_infrastructure::testing::Empty;
use access_ports::suite::Stores;
use firstorder_access_application::{
    Bearer, Failure, NoBearer, Store, Token, TokenType, When, bearer, first_token, no_organisation,
    owners, token_at,
};
use wire::board::ActorId;
use wire::policy::People;
use wire::{Code, Refusal, Sample};

use crate::given::{elsewhere, organisation, ours, token};

/// 1 January 2001, 00:00:00 UTC, in microseconds since the Unix epoch: a token made then has ended by any clock that a test runs under.
const LONG_AGO: i64 = 978_307_200_000_000;

/// Returns the bearer of a request that shows `shown` at the address of the tests' organisation, `test`, whose store `store` is, as an endpoint asks for it: the token held to `test`, then read.
async fn asked<S: Store>(
    store: &S,
    shown: Option<&str>,
) -> Result<Result<Bearer, NoBearer>, Failure> {
    match token_at("test", shown) {
        Ok(token) => bearer(store, &token).await,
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

/// A live token's bearer is its actor, with its type; an ended token has none, told apart; and no other text has one.
///
/// Scenario: the first token, of 32 bytes of 6, is kept for the sample people's owner with the id 1 in a unit of 1 January 2001, so that it has ended; then the first token, of 32 bytes of 7, is kept for them now; then bearer is asked, at the organisation's own address, of nothing, of a text that is no token, of a token that the store does not keep, of the ended one, and of the live one.
///
/// Expected behavior:
/// - the first three have none, `Unknown`;
/// - the ended one has none, `Ended`;
/// - the live one is the actor 1's, of the type `laptop`.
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
            Ok(Bearer {
                actor,
                r#type: TokenType::Laptop
            }),
        ]
    );
}

/// A token whose checksum is not that of what precedes it, and one whose text names another organisation than the store's, have no bearer, told apart, and are refused before the store is asked anything; a token of the store's organisation is looked up.
///
/// Scenario: the database of the store of `test` is removed, so that any call of the store fails; bearer is then asked, at the address of `test`, of the token 7 of `test` with the last character of its checksum changed, of the token 7 of `beta`, and of the token 7 of `test` as it was made; and the store of `test` is asked, with no address, for the bearer of the token 7 of `beta`.
///
/// Expected behavior:
/// - the first has none, `Unknown`, and the second none, `Elsewhere`, with no failure of the store, since it was not asked;
/// - the third is a failure of the store, which was asked, and whose database is gone;
/// - the last has none, `Elsewhere`, so that a caller that held the token to no address looks it up in no other organisation's store.
#[tokio::test]
async fn a_token_refused_by_its_text_is_never_looked_up() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store_of(&ours());
    empty.remove().await.unwrap();

    let wrong_sum = asked(&store, Some(&summed(&token(7)))).await;
    let other = asked(&store, Some(elsewhere(7).written())).await;
    let looked_up = asked(&store, Some(token(7).written())).await;
    let unaddressed = bearer(&store, &elsewhere(7)).await;

    assert_eq!(wrong_sum, Ok(Err(NoBearer::Unknown)));
    assert_eq!(other, Ok(Err(NoBearer::Elsewhere)));
    assert!(looked_up.is_err(), "{looked_up:?}");
    assert_eq!(unaddressed, Ok(Err(NoBearer::Elsewhere)));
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
                token_at(org, shown),
                Err(NoBearer::Unknown),
                "{org:?} {shown:?}"
            );
        }
        let expected = if org == "test" {
            Ok(ours.clone())
        } else {
            Err(NoBearer::Elsewhere)
        };
        assert_eq!(token_at(org, Some(ours.written())), expected, "{org:?}");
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
