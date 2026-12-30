// SPDX-License-Identifier: Apache-2.0
//! What the endpoint that makes a pool answers where none was made, asked over HTTP, on a stand-in for the making: held here for what no caller of the program meets yet, since a laptop makes the first pool alone, or what no test has its store do. The endpoint over the program's own stores is in the test target `firstorder`, in `endpoints/pools.rs`.

use std::future::ready;

use access_domain::TokenType;
use flow_api::making;
use flow_application::{Failure, MakingAsked, NoBearer, PoolMaker, Token};
use serde_json::{Value, json};
use wire::board::ActorId;
use wire::object::{Id, PoolSpec};

use crate::asking::{put, served, token};

/// The making of an organisation's pools, which knows every token as one person's, and answers each asked for so: kept already where it holds no failure.
#[derive(Clone)]
struct Standing(Option<Failure>);

impl PoolMaker for Standing {
    fn maker_of(
        &self,
        _: &Token,
    ) -> impl Future<Output = Result<Result<ActorId, NoBearer>, Failure>> + Send {
        ready(Ok(Ok(ActorId::numbered(1))))
    }

    fn make(
        &self,
        _: ActorId,
        _: &Id,
        _: PoolSpec,
    ) -> impl Future<Output = Result<MakingAsked, Failure>> + Send {
        ready(self.0.clone().map_or(Ok(MakingAsked::Kept), Err))
    }
}

/// A pool that is there already is refused as such; and a making that failed so that it may have been kept says what to do where it was, since its token was then shown to nobody.
///
/// Scenario: the pool `main` is asked for over a stand-in that has it already; over one whose store is busy; and over one that could draw no token.
///
/// Expected behavior:
/// - the first is 409 `already_exists`, not to be sent again, with a fix that names another id;
/// - the second is 503 `busy`, to be sent again, with a fix that says what a refusal then means, and whom to tell, since no request mends it;
/// - the third is 500 `bug`, which says `no_token`.
#[tokio::test]
async fn a_pool_that_was_not_made_is_answered_by_why() {
    let mut answers = Vec::new();
    for came in [None, Some(Failure::HeadBusy), Some(Failure::NoToken)] {
        let shown = token(TokenType::Laptop, "local", 1).written().to_owned();
        let standing = Standing(came);
        let endpoint = making(move |_| standing.clone());
        let answered = served(endpoint, move |listen| {
            put(listen, "/v1/orgs/local/pools/main", &shown, "{}")
        });
        answers.push(answered.await);
    }

    let said = answers.iter().map(|(status, answer)| {
        let error = &answer["error"];
        (*status, &error["code"], &error["retryable"])
    });
    assert_eq!(
        said.collect::<Vec<(u16, &Value, &Value)>>(),
        [
            (409, &json!("already_exists"), &json!(false)),
            (503, &json!("busy"), &json!(true)),
            (500, &json!("bug"), &json!(false)),
        ]
    );
    let fix = |at: usize| answers[at].1["fix"].as_str().unwrap();
    assert!(fix(0).starts_with("Make the pool under an id that no pool of the organisation has."));
    assert!(fix(1).ends_with("its token was shown to nobody: tell whoever runs this program, since no request gives a pool another token yet."));
    let bug = &answers[2].1["error"]["message"];
    assert_eq!(bug, "The call was not answered: it failed as `no_token`.");
}
