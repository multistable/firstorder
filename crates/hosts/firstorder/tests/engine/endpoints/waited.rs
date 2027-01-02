// SPDX-License-Identifier: Apache-2.0
//! What a `claim` that waited is answered where its pool's token was ended meanwhile, on the stand-in for the calls.

use serde_json::json;
use wire::Sample as _;
use wire::flow::ClaimCall;

use super::refusal;
use super::standing::{Does, ended, shown, stood};
use crate::asking::{address, post};

/// A `claim` whose pool's token was ended as it waited is refused as one that shows an ended token as it comes, so that its runner (of a pool) is told of one end in one way.
///
/// Scenario: a `claim` of `local`'s pool `main` shows a token that has ended as it comes; and another shows one that is live then, over calls that find it ended meanwhile.
///
/// Expected behavior:
/// - both are 401 `token_ended`, in the same words.
#[tokio::test]
async fn a_claim_whose_token_was_ended_as_it_waited_is_refused_as_at_the_door() {
    let answers = stood(Does::Ends, |listen, _| {
        let claim = json!(ClaimCall::samples()[0]).to_string();
        [ended(), shown("main")].map(|token| {
            let path = address("local", "main", "claim");
            post(listen, &path, Some(&token), &claim)
        })
    })
    .await;

    let refused = (401, json!("token_ended"), json!(false));
    assert_eq!(refusal(&answers[0]), refused);
    assert_eq!(answers[1], answers[0]);
}
