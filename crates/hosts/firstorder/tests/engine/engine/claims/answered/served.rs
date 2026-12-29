// SPDX-License-Identifier: Apache-2.0
//! The four calls made over HTTP, of the flow's endpoints over the program's own stores: tests alone mount them so.

use std::future::ready;

use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use flow_application::{Means, PoolParts};
use flow_infrastructure::PostgresPools;
use serde_json::{Value, json};
use wire::access::OrganisationId;

use super::super::super::micros;
use super::{begun, claimed, claiming, handing, inbox, offered, order, runner};
use crate::asking::{address, post, served};

/// Seconds that pass at once, and the same bytes at each draw.
struct Same;

impl Means for Same {
    fn second(&self) -> impl Future<Output = ()> + Send {
        ready(())
    }

    fn drawn(&self) -> Option<[u8; 32]> {
        Some([1; 32])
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

/// A pool's runner is served over HTTP from its `register` to its `retire`, by the program's own stores.
///
/// Scenario: `local`'s pool `main` has the active runner `one`, and an attempt is offered to it. `two` registers over HTTP. `one` claims; `two` claims at the address of `beta`, which has no pool; then `two` claims at `local`'s, claims again with the attempt named, returns it, retires, and claims once more.
///
/// Expected behavior:
/// - `one` is told to retire, and the call at `beta`'s address is refused `no_pool`;
/// - `two` is handed the attempt with its token and its work order, then nothing; its return and its retire are taken, and its last claim is told to retire;
/// - the inbox holds that `two` claimed the attempt, and that it was returned.
#[tokio::test]
async fn a_pools_runner_is_served_from_its_register_to_its_retire() {
    let (both, lease) = begun(1).await;
    let first = order(&both, 1, 1);
    assert!(offered(&both, &both.attempts(), 2, lease, &first).await);
    let database = both.empty.database().clone();
    let endpoints = flow_api::endpoints(move |organisation: &OrganisationId| {
        let bound = bound_to(database.clone(), organisation);
        PoolParts {
            organisation: organisation.clone(),
            board: BoardStore::new(bound.clone().fixed(micros(6))),
            pools: PostgresPools::new(bound),
            means: Same,
        }
    });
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
            let (status, answer) = post(listen, &address(org, "main", name), &body);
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
            (404, Value::Null, json!("no_pool")),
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
