// SPDX-License-Identifier: Apache-2.0
//! The attempts that a request of a turn host is of: one offered by hand to the pool `main` of an organisation, as the engine does, and claimed over HTTP by that pool's token, which hands the attempt's; and a token of an attempt written and signed by hand, for a request that is refused whatever attempt there is.

use std::net::SocketAddr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use flow_application::{LeaseNumber, hold_lease};
use flow_infrastructure::{PostgresAttempts, PostgresCell};
use pg::TestDatabase;
use ring::rand::SystemRandom;
use ring::signature::{EcdsaKeyPair, KeyPair};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use wire::access::{KeyId, Signature};
use wire::flow::WorkOrder;
use wire::{AttemptText, Sample as _};

use super::{CARD, by, http, pairs};
use crate::by_hand;
use crate::endpoints::runners;
use crate::launched::signing::EnginesKey;
use crate::serve::signing_key;

/// An end that no test's token reaches.
pub(crate) const FAR: &str = "2100-01-01T00:00:00Z";

/// An end that every test's token has reached.
pub(crate) const PAST: &str = "2001-01-01T00:30:00Z";

/// Returns the work order of the attempt 1 of the turn 1 of the card [`CARD`], for the pool `main` of the organisation `org`.
pub(crate) fn order(org: &str) -> WorkOrder {
    let mut order = WorkOrder::samples().remove(0);
    order.org = org.parse().unwrap();
    order.pool = "main".parse().unwrap();
    order.card = CARD.parse().unwrap();
    order
}

/// Claims the first lease of an engine on `test`, where a program's front runs and no engine does, and returns its number, for which an attempt is offered there.
pub(crate) async fn lease(test: &TestDatabase) -> LeaseNumber {
    let cell = PostgresCell::new(test.database().clone());
    hold_lease(&cell, None).await.unwrap().unwrap().number
}

/// Offers the attempt of [`order`] in the organisation `org` on `test`, for the lease numbered `lease`, its order signed by an engine's key drawn for it, which no front knows.
pub(crate) async fn offered(test: &TestDatabase, lease: LeaseNumber, org: &str) {
    let bound = access_infrastructure::bound(test.database().clone(), &org.parse().unwrap());
    let attempts = PostgresAttempts::new(bound.clone());
    let key = EnginesKey::drawn();
    let signs = async |text| key.signs(text);
    let signed = by_hand::offered(&bound, &attempts, lease, &order(org), signs).await;
    assert!(signed.is_some());
}

/// Registers a runner of the pool `main` of the organisation `org` at `listen`, by `pool`, that pool's token, has it claim the one attempt that is offered, and returns the claim as the answer hands it, with the attempt's `work_order` and its `attempt_token`.
pub(crate) fn claimed(listen: SocketAddr, org: &str, pool: &str) -> Value {
    let [(register, body), (claim, polling), ..] = runners::calls();
    let mut polling: Value = serde_json::from_str(&polling).unwrap();
    polling["attempts"] = json!([]);
    let signed = by(pool, None);
    let calls = [(register, body), (claim, polling.to_string())];
    let [_, (_, mut answer)] = calls.map(|(call, body)| {
        let path = format!("/v1/orgs/{org}/pools/main/runner/{call}");
        http(listen, "POST", &path, &pairs(&signed), &body)
    });
    answer["result"]["claims"][0].take()
}

/// Returns the id of `key`, as RFC 7638 has it and as the program gives one: the SHA-256 of its public half, as JSON.
pub(crate) fn thumbprint(key: &EcdsaKeyPair) -> KeyId {
    let point = key.public_key().as_ref();
    let [x, y] = [&point[1..33], &point[33..]].map(|half| URL_SAFE_NO_PAD.encode(half));
    let named = format!(r#"{{"crv":"P-256","kty":"EC","x":"{x}","y":"{y}"}}"#);
    KeyId::read(&URL_SAFE_NO_PAD.encode(Sha256::digest(named))).unwrap()
}

/// Returns the text of a token of the attempt 1 of the turn 1 of `card`, of the organisation `org`, which ends at `ends`: written as a claim writes one, and signed by the key that every test's front signs with, so that a front takes it, whether there is such an attempt or none.
pub(crate) fn signed(org: &str, card: &str, ends: &str) -> String {
    let key = signing_key();
    let says = json!({ "card": card, "turn": 1, "attempt": 1, "kind": "build", "ends": ends });
    let text = AttemptText {
        organisation: org.parse().unwrap(),
        key: thumbprint(&key),
        says: says.to_string().into_bytes(),
    };
    let signature = key.sign(&SystemRandom::new(), text.covered().as_bytes());
    let signature = signature.unwrap().as_ref().try_into().unwrap();
    text.signed(&Signature::new(signature))
}
