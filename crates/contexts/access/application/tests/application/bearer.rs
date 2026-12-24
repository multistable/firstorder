// SPDX-License-Identifier: Apache-2.0
//! A token's bearer: the actor and the type of a live token, why an ended one has none, and none for any other text, nor for a token of another organisation, which is never looked up.

use std::str::FromStr;

use access_infrastructure::testing::Empty;
use firstorder_access_application::{Bearer, NoBearer, TokenType, bearer, first_token};
use wire::Sample;
use wire::board::ActorId;
use wire::policy::People;

use crate::given::{elsewhere, token};

/// 1 January 2001, 00:00:00 UTC, in microseconds since the Unix epoch: a token made then has ended by any clock that a test runs under.
const LONG_AGO: i64 = 978_307_200_000_000;

/// A live token's bearer is its actor, with its type; an ended token has none, told apart; and no other text has one.
///
/// Scenario: the first token, of 32 bytes of 6, is kept for the sample people's owner with the id 1 in a unit of 1 January 2001, so that it has ended; then the first token, of 32 bytes of 7, is kept for them now; then bearer is asked of nothing, of a text that is no token, of a token that the store does not keep, of the ended one, and of the live one.
///
/// Expected behavior:
/// - the first three have none, `Unknown`;
/// - the ended one has none, `Ended`;
/// - the live one is the actor 1's, of the type `laptop`.
#[tokio::test]
async fn a_live_tokens_bearer_is_its_actor_and_no_other_text_has_one() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let people = People::samples().remove(0);
    let actor = ActorId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let (ended, kept, stranger) = (token(6), token(7), token(8));
    let unit = empty.begin_at(LONG_AGO).await.unwrap();
    let (unit, _) = first_token(&store, unit, &people, actor, &ended)
        .await
        .unwrap();
    empty.finish(unit).await.unwrap();
    let unit = empty.begin().await.unwrap();
    let (unit, _) = first_token(&store, unit, &people, actor, &kept)
        .await
        .unwrap();
    empty.finish(unit).await.unwrap();

    let shown = [
        bearer(&store, None).await.unwrap(),
        bearer(&store, Some("not a token")).await.unwrap(),
        bearer(&store, Some(stranger.written())).await.unwrap(),
        bearer(&store, Some(ended.written())).await.unwrap(),
        bearer(&store, Some(kept.written())).await.unwrap(),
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

/// A token whose checksum is not that of what precedes it, and one whose text names another organisation than the store's, have no bearer, and are refused before the store is asked anything; a token of the store's organisation is looked up.
///
/// Scenario: the database of the store of `test` is removed, so that any call of the store fails; bearer is then asked of the token 7 of `test` with the last character of its checksum changed, of the token 7 of `beta`, and of the token 7 of `test` as it was made.
///
/// Expected behavior:
/// - the first two have none, `Unknown`, with no failure of the store, since it was not asked;
/// - the third is a failure of the store, which was asked, and whose database is gone.
#[tokio::test]
async fn a_token_refused_by_its_text_is_never_looked_up() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let mut summed = token(7).written().to_owned();
    let last = summed.pop().unwrap();
    summed.push(if last == 'A' { 'B' } else { 'A' });
    empty.remove().await.unwrap();

    let wrong_sum = bearer(&store, Some(&summed)).await;
    let other = bearer(&store, Some(elsewhere(7).written())).await;
    let looked_up = bearer(&store, Some(token(7).written())).await;

    assert_eq!(wrong_sum, Ok(Err(NoBearer::Unknown)));
    assert_eq!(other, Ok(Err(NoBearer::Unknown)));
    assert!(looked_up.is_err(), "{looked_up:?}");
}
