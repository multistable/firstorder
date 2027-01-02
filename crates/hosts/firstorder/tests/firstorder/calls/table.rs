// SPDX-License-Identifier: Apache-2.0
//! A request that an endpoint of the table reads, made from its row alone, so that a test which walks the table asks an endpoint from the change that declares it.

use std::net::SocketAddr;

use pg::TestDatabase;
use serde_json::json;
use wire::Sample as _;
use wire::board::Command;
use wire::endpoints::{Asks, Credential, Endpoint, Shape, Takes, declared};
use wire::flow::{EndCall, ReportCall};
use wire::object::{PoolSpec, Write};

use super::{CARD, OTHER, answer_text, by, pairs};
use crate::endpoints::runners;
use crate::serve::LOCAL;

/// What a request puts for each part of a path that stands in braces: `local`, and the id of a thing that `local` holds as the test asks, a repository where its policy is that of `with_repositories`, and a token where [`token_held`] kept it; and the app at GitHub, whose secret each front of the tests is given.
pub(crate) const HELD: [(&str, &str); 9] = [
    ("{org}", LOCAL),
    ("{card}", CARD),
    ("{pool}", "main"),
    ("{board}", "fo"),
    ("{tag}", "paused"),
    ("{repository}", "core"),
    ("{turn}", "1"),
    ("{token}", "00000000-0000-4000-8000-0000000000f0"),
    ("{app}", "github"),
];

/// Keeps in each organisation that `test` holds the token of [`HELD`], by hand, since the store draws the id of each that it keeps: a live one of a pool `main`, which nobody has the text of.
pub(crate) async fn token_held(test: &TestDatabase) {
    test.kept(
        "INSERT INTO tokens (org, hash, pool, kind, made, ends, id)
        SELECT id, sha256('held'), 'main', 'pool', now(), now() + interval '90 days',
            '00000000-0000-4000-8000-0000000000f0'
        FROM organisations",
    )
    .await
    .unwrap();
}

/// The body of a delivery that is of no installation (of the forge's app), as GitHub sends one to an app's own address as the address is given.
const DELIVERY: &str = r#"{"zen":"Keep it logically awesome."}"#;

/// A request that an endpoint reads.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Asked {
    /// The endpoint's name.
    pub(crate) name: String,
    /// What the endpoint asks of its caller.
    pub(crate) asks: Asks,
    /// The credentials that open the endpoint, as its row says.
    pub(crate) opened_by: &'static [Credential],
    /// Whether the path names an organisation, as the row says: where it does not, the endpoint answers for the one that the credential is of, whichever it is.
    pub(crate) names_its_organisation: bool,
    /// The method.
    pub(crate) method: String,
    /// The path, with nothing left to fill.
    pub(crate) path: String,
    /// What the endpoint takes, as its row says.
    pub(crate) takes: Takes,
    /// The key, where the endpoint takes one.
    pub(crate) key: Option<String>,
    /// The body, empty where the endpoint takes none.
    pub(crate) body: String,
}

impl Asked {
    /// Sends the request at `listen`, showing `token`, and returns the whole text that it answers, as [`answer_text`] does.
    pub(crate) fn answered(&self, listen: SocketAddr, token: &str) -> String {
        let mut headers = by(token, self.key.as_deref());
        headers.extend(making(self.takes));
        let (method, path) = (&self.method, &self.path);
        answer_text(listen, method, path, &pairs(&headers), &self.body)
    }
}

/// Returns the header by which a request says that it makes an object, for an endpoint that takes a making, as `takes` says; none for any other.
pub(crate) fn making(takes: Takes) -> Option<(&'static str, String)> {
    match takes {
        Takes::Make(_) => Some(("If-None-Match", "*".to_owned())),
        Takes::Nothing | Takes::Command(_) | Takes::Call(_) | Takes::Delivery => None,
    }
}

/// Returns a request that `endpoint` reads, at an address of `local`, as [`asked_of`] makes one at any organisation's.
///
/// # Errors
///
/// As [`asked_of`] says.
pub(crate) fn asked(endpoint: &Endpoint) -> Result<Asked, String> {
    asked_of(LOCAL, endpoint)
}

/// Returns a request that `endpoint` reads, at an address of the organisation that `org` gives, whatever text it is, made from its row alone. It gives no query, since a row's names are each what a query may hold.
///
/// # Errors
///
/// A sentence that names the endpoint and says what to add here, where its row asks for what this cannot make.
pub(crate) fn asked_of(org: &str, endpoint: &Endpoint) -> Result<Asked, String> {
    let name = endpoint.name();
    let named = endpoint.path().replace("{org}", org);
    let path = HELD
        .iter()
        .fold(named, |path, (part, held)| path.replace(part, held));
    if path.contains(['{', '}']) {
        return Err(format!(
            "`{name}`: `HELD` fills no more of its path than `{path}`: make in `local` what the part in braces names, and add its id there."
        ));
    }
    let body = |shape: Shape| {
        sample(shape).ok_or_else(|| {
            format!(
                "`{name}`: no sample is a body of `{}` in `{}`: add to `sample` where one is found.",
                shape.definition, shape.contract
            )
        })
    };
    let (key, body) = match endpoint.takes {
        Takes::Nothing => (None, String::new()),
        Takes::Command(shape) => (Some(name.clone()), body(shape)?),
        Takes::Call(shape) | Takes::Make(shape) => (None, body(shape)?),
        Takes::Delivery => (None, DELIVERY.to_owned()),
    };
    let address = endpoint.address.to_string();
    let (method, _) = address.split_once(' ').unwrap();
    Ok(Asked {
        name,
        asks: endpoint.asks,
        opened_by: endpoint.opened_by,
        names_its_organisation: endpoint.names_its_organisation(),
        method: method.to_owned(),
        path,
        takes: endpoint.takes,
        key,
        body,
    })
}

/// Returns a request for each endpoint of the table that a laptop's token opens, which is every one but those of a pool's runner (of a pool), those of a turn host and the one that a forge calls, at an address of the organisation that `org` gives, whatever text it is. A create is of the card 2 on `fo`, a board of the tests' policy, so that a read finds the card where one was made that should not have been.
pub(crate) fn asked_of_each(org: &str) -> Vec<Asked> {
    let rows = declared().filter(|row| row.opened_by.contains(&Credential::Laptop));
    let each: Vec<Asked> = rows
        .map(|row| {
            let request = asked_of(org, row).unwrap();
            if request.name != "cards.create" {
                return request;
            }
            let card = json!({ "id": OTHER, "title": "Elsewhere", "board": "fo", "tags": [] });
            Asked {
                body: card.to_string(),
                ..request
            }
        })
        .collect();
    assert_ne!(each, []);
    each
}

/// Returns a body of `shape`, from the samples of the published shapes; none where they hold none.
fn sample(shape: Shape) -> Option<String> {
    match shape.contract {
        "commands.json" => Command::samples()
            .iter()
            .map(|command| serde_json::to_value(command).unwrap())
            .find(|command| command["command"] == shape.definition)
            .map(|command| command["args"].to_string()),
        "pool-runner.json" => runners::calls()
            .into_iter()
            .find(|(call, _)| format!("{call}call").eq_ignore_ascii_case(shape.definition))
            .map(|(_, body)| body),
        "pools.json" if shape.definition == "PoolWrite" => Write::<PoolSpec>::samples()
            .first()
            .map(|write| serde_json::to_string(write).unwrap()),
        "turn-host.json" => match shape.definition {
            "ReportCall" => ReportCall::samples()
                .last()
                .map(|report| serde_json::to_string(report).unwrap()),
            "EndCall" => EndCall::samples()
                .first()
                .map(|end| serde_json::to_string(end).unwrap()),
            _ => None,
        },
        _ => None,
    }
}
