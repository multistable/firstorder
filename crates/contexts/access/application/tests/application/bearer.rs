// SPDX-License-Identifier: Apache-2.0
//! A token's bearer: the actor and the kind of a live token, and none for any other text.

use std::str::FromStr;

use access_infrastructure::testing::Empty;
use firstorder_access_application::{Bearer, NoBearer, Token, TokenKind, bearer, first_token};
use wire::Sample;
use wire::board::ActorId;
use wire::policy::People;

/// A live token's bearer is its actor, with its kind, and no text but a kept token's has one.
///
/// Scenario: the first token, of 32 bytes of 7, is kept for the sample people's owner with the id 1; then bearer is asked of nothing, of a text that is no token, of a token that the store does not keep, and of the kept one.
///
/// Expected behavior:
/// - the first three have none, `Unknown`;
/// - the kept one is the actor 1's, of the kind `laptop`.
#[tokio::test]
async fn a_live_tokens_bearer_is_its_actor_and_no_other_text_has_one() {
    let empty = Empty::create().await.unwrap();
    let store = empty.store();
    let actor = ActorId::from_str("00000000-0000-0000-0000-000000000001").unwrap();
    let kept = Token::made(TokenKind::Laptop, &[7; 32]);
    let stranger = Token::made(TokenKind::Laptop, &[8; 32]);
    let unit = empty.begin().await.unwrap();
    let (unit, _) = first_token(&store, unit, &People::samples().remove(0), actor, &kept)
        .await
        .unwrap();
    empty.finish(unit).await.unwrap();

    let shown = [
        bearer(&store, None).await.unwrap(),
        bearer(&store, Some("not a token")).await.unwrap(),
        bearer(&store, Some(stranger.written())).await.unwrap(),
        bearer(&store, Some(kept.written())).await.unwrap(),
    ];
    empty.remove().await.unwrap();

    assert_eq!(
        shown,
        [
            Err(NoBearer::Unknown),
            Err(NoBearer::Unknown),
            Err(NoBearer::Unknown),
            Ok(Bearer {
                actor,
                kind: TokenKind::Laptop
            }),
        ]
    );
}
