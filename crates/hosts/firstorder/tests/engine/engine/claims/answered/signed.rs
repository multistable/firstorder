// SPDX-License-Identifier: Apache-2.0
//! The attempt token that a claim is handed with: what the check of it answers, until when, and what a claim whose token was not signed costs.

use flow_application::{ATTEMPT_TOKEN_SECONDS, AttemptBearer, Failure, NoAttempt, attempt_of};
use serde_json::json;
use wire::Open;
use wire::access::Kind;

use super::super::super::at;
use super::{Given, answered, begun, claimed, claiming, handing, hands, inbox, offered, order};

/// A claim is handed a token that says its attempt, and that lasts thirty minutes from the claim by the store's time.
///
/// Scenario: an attempt of a build's session is offered, and claimed in a unit at 6 s. The token that the claim was handed is checked by the keys that signed it, at the organisation's own address: a second before thirty minutes from the claim, and at them.
///
/// Expected behavior:
/// - the token lasts 1,800 seconds;
/// - the first check answers the attempt, by its card, its turn and its number, the kind of its session, and that the token ends at 1,806 s;
/// - the second answers that it has ended.
#[tokio::test]
async fn a_claims_token_says_its_attempt_for_thirty_minutes() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let given = Given::new(&both, lease);

    let answer = answered(&both, &given, &claiming("one", Some(&[]), 1)).await;
    let said = json!(answer.unwrap());
    let token = said["claims"][0]["attempt_token"].as_str();
    let signed = attempt_of("local", token, &&given).unwrap();
    let checked = [1_805, 1_806].map(|second| signed.clone().lasting(at(second)));
    both.remove().await;

    assert_eq!(signed.attempt_ref(), first.attempt_ref());
    let bearer = AttemptBearer {
        attempt: first.attempt_ref(),
        kind: Open::Known(Kind::Build),
        ends: at(1_806),
    };
    assert_eq!(ATTEMPT_TOKEN_SECONDS, 1_800);
    assert_eq!(checked, [Ok(bearer), Err(NoAttempt::Ended(at(1_806)))]);
}

/// A claim whose token could not be signed costs its attempt nothing: the call is refused, what it claimed stays claimed, and the pool's next call is handed each attempt again, under a new token.
///
/// Scenario: two attempts are offered to a pool of 2 slots; a call has the first's token signed, and not the second's; then the pool, which holds nothing, calls again, and both are signed.
///
/// Expected behavior:
/// - the first call fails, for want of a token, and the inbox holds after it that each was claimed;
/// - the second is handed both, each under a token that the first call did not make, and the inbox holds nothing more.
#[tokio::test]
async fn a_claim_whose_token_is_not_signed_is_refused_and_handed_out_again() {
    let (both, lease) = begun(2).await;
    let [first, second] = [1, 2].map(|n| order(&both, n, 1));
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    assert!(offered(&both, &both.attempts(), 3, lease, &second).await);
    let given = Given {
        unsigned: Some(2),
        ..Given::new(&both, lease)
    };
    let call = claiming("one", Some(&[]), 1);

    let failed = answered(&both, &given, &call).await;
    let before = inbox(&both).await;
    let answer = answered(&both, &given, &call).await;
    let held = inbox(&both).await;
    both.remove().await;

    assert_eq!(failed, Err(Failure::NoToken));
    let told = [claimed(&first), claimed(&second)];
    assert_eq!(before, told);
    let again = vec![handing(&first, 3), handing(&second, 4)];
    assert_eq!(answer, Ok(Some(hands(again))));
    assert_eq!(held, told);
}
