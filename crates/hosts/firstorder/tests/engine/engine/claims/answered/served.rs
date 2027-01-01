// SPDX-License-Identifier: Apache-2.0
//! The four calls made over HTTP, of the flow's endpoints over the program's own stores, at a time that the test chooses, which the built program takes of its database alone.

use std::future::ready;

use access_domain::TokenType;
use access_infrastructure::{ClusterIssuers, PostgresStore as AccessStore};
use access_ports::suite::keep_pools_token;
use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use flow_application::{Means, PoolParts, Waited};
use flow_infrastructure::PostgresPools;
use serde_json::{Value, json};
use wire::access::{KeyId, KnownKeys, OrganisationId, Signature, Signatures, Unsigned};

use super::super::super::micros;
use super::{Both, KEY, POOL, begun, claimed, claiming, handing, inbox, offered, order, runner};
use crate::asking::{address, post, served, token};

/// Seconds that pass at once, no bytes at random, which none of the four calls takes, and the same signature of each message, by the key that it holds the id of.
struct Same(KeyId);

impl Means for Same {
    fn second(&self) -> impl Future<Output = Waited> + Send {
        ready(Waited::Second)
    }

    fn drawn(&self) -> Option<[u8; 32]> {
        None
    }
}

impl Signatures for Same {
    fn signing_key(&self) -> &KeyId {
        &self.0
    }

    fn sign(&self, _: &[u8]) -> impl Future<Output = Result<Signature, Unsigned>> + Send {
        ready(Ok(Signature::new([1; 64])))
    }
}

impl KnownKeys for Same {
    fn holds(&self, _: &KeyId, _: &[u8], _: &Signature) -> bool {
        false
    }
}

/// Returns the body of a call of the runner `id` that names it, and then the fields `more`.
fn by(id: &str, more: &[(&str, Value)]) -> String {
    let by = runner(id);
    let mut body = json!({ "runner": by.id, "version": by.version, "build": by.build });
    for (field, value) in more {
        body[field] = value.clone();
    }
    body.to_string()
}

/// Keeps a live token of the organisation's pool `main`, and returns its text.
async fn token_of_main(both: &Both) -> String {
    let made = token(TokenType::Pool, both.organisation.as_str(), 1);
    let unit = both.bound().begin().await.unwrap();
    let kept = keep_pools_token(&both.access(), unit, &POOL.parse().unwrap(), &made).await;
    kept.unwrap().finish().await.unwrap();
    made.written().to_owned()
}

/// A pool's runner is served over HTTP from its `register` to its `retire`, by the program's own stores.
///
/// Scenario: `local`'s pool `main` has the active runner `one`, and an attempt is offered to it. Each call shows the pool's own token. `two` registers over HTTP. `one` claims; `two` claims at the address of `beta`, which has no pool; then `two` claims at `local`'s, claims again with the attempt named, returns it, retires, and claims once more.
///
/// Expected behavior:
/// - `one` is told to retire, and the call at `beta`'s address is refused `no_organisation`;
/// - `two` is handed the attempt with its token and its work order, then nothing; its return and its retire are taken, and its last claim is told to retire;
/// - the inbox holds that `two` claimed the attempt, and that it was returned.
#[tokio::test]
async fn a_pools_runner_is_served_from_its_register_to_its_retire() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let shown = token_of_main(&both).await;
    let database = both.empty.database().clone();
    let key = || KeyId::read(KEY).unwrap();
    let calls = move |organisation: &OrganisationId| {
        let bound = bound_to(database.clone(), organisation);
        PoolParts {
            organisation: organisation.clone(),
            access: AccessStore::new(bound.clone()),
            board: BoardStore::new(bound.clone().fixed(micros(6))),
            pools: PostgresPools::new(bound),
            means: Same(key()),
            signatures: Same(key()),
            issuers: ClusterIssuers::new([]).unwrap(),
        }
    };
    let endpoints = flow_api::endpoints(calls, None);
    let claim = |id, names| json!(claiming(id, Some(names), 1)).to_string();
    let (nothing, held) = ([], [first.attempt_ref()]);
    let back = [
        ("card", json!(first.card)),
        ("turn", json!(first.turn)),
        ("attempt", json!(first.attempt)),
        ("how", json!("crashed")),
    ];
    let asks = [
        ("local", "register", by("two", &[])),
        ("local", "claim", claim("one", &nothing)),
        ("beta", "claim", claim("two", &nothing)),
        ("local", "claim", claim("two", &nothing)),
        ("local", "claim", claim("two", &held)),
        ("local", "return", by("two", &back)),
        ("local", "retire", by("two", &[])),
        ("local", "claim", claim("two", &nothing)),
    ];

    let answers = served(endpoints, move |listen| {
        asks.map(|(org, name, body)| {
            let path = address(org, POOL, name);
            let (status, answer) = post(listen, &path, Some(&shown), &body);
            (
                status,
                answer["result"].clone(),
                answer["error"]["code"].clone(),
            )
        })
    })
    .await;
    let kept = inbox(&both).await;
    both.remove().await;

    let handed = json!({ "claims": [handing(&first, 1)], "stopped": [], "lapsed": [] });
    let empty = json!({ "claims": [], "stopped": [], "lapsed": [] });
    let retires = || (200, json!({ "retire": true }), Value::Null);
    let taken = || (200, json!({}), Value::Null);
    assert_eq!(
        answers,
        [
            taken(),
            retires(),
            (404, Value::Null, json!("no_organisation")),
            (200, handed, Value::Null),
            (200, empty, Value::Null),
            taken(),
            taken(),
            retires(),
        ]
    );
    let (kind, mut body) = claimed(&first);
    body["runner"] = json!("two");
    let returned = json!({
        "card": first.card, "turn": first.turn, "attempt": first.attempt, "how": "crashed",
    });
    let bodies: Vec<_> = kept.iter().map(|(_, body)| body).collect();
    assert_eq!(bodies, [&body, &returned]);
    assert_eq!(kept[0].0, kind);
}
