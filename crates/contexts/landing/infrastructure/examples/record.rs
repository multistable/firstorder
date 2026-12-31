// SPDX-License-Identifier: Apache-2.0
//! Records GitHub's answers for pulls of this repository, which the crate's tests replay: the recorder.
//!
//! Run from anywhere in the repository, with the numbers of public pulls of `multistable/firstorder`:
//!
//! `cargo run --package firstorder-landing-infrastructure --example record -- 62 100000`
//!
//! It asks as the account whose token `FIRSTORDER_FORGE_TOKEN` holds, or as none where it is not set, and writes each answer to `tests/infrastructure/recorded/pull-<number>.json`: its status, the headers that the adapter reads and no other, and its body. Read each file before it is committed: a pull's text and its author are public, and nothing else of the account that asked is kept.

use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use firstorder_landing_infrastructure::ADDRESS;
use http::HeaderMap;
use http::header::{AUTHORIZATION, USER_AGENT};
use outward::{Outward, Question, Redirects, called};
use serde_json::{Map, Value, json};

/// The repository whose pulls are recorded.
const REPOSITORY: &str = "multistable/firstorder";

/// The headers that the adapter reads, and so the only ones kept.
const KEPT: [&str; 4] = [
    "date",
    "retry-after",
    "x-ratelimit-remaining",
    "x-ratelimit-reset",
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let numbers: Vec<u32> = std::env::args()
        .skip(1)
        .map(|number| number.parse())
        .collect::<Result<_, _>>()?;
    if numbers.is_empty() {
        return Err("give the numbers of the pulls to record".into());
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/infrastructure/recorded");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let mut headers = HeaderMap::new();
        headers.insert("x-github-api-version", "2022-11-28".parse()?);
        headers.insert(USER_AGENT, "firstorder".parse()?);
        match std::env::var("FIRSTORDER_FORGE_TOKEN") {
            Ok(token) if !token.is_empty() => {
                headers.insert(AUTHORIZATION, format!("Bearer {token}").parse()?);
            }
            Ok(_) | Err(_) => {}
        }
        let outward = Outward::new()?;
        for number in numbers {
            let answer = outward
                .ask(Question {
                    called: called!(GET, "/repos/{owner}/{repo}/pulls/{pull_number}"),
                    address: format!("{ADDRESS}/repos/{REPOSITORY}/pulls/{number}").parse()?,
                    headers: headers.clone(),
                    body: Bytes::new(),
                    longest: Duration::from_secs(30),
                    greatest: 1024 * 1024,
                    redirects: Redirects::OnceOnTheSameServer,
                })
                .await
                .map_err(|unanswered| {
                    format!("the pull {number} was not answered: {unanswered:?}")
                })?;
            let headers: Map<String, Value> = KEPT
                .iter()
                .filter_map(|name| {
                    let value = answer.headers.get(*name)?.to_str().ok()?;
                    Some(((*name).to_owned(), Value::from(value)))
                })
                .collect();
            let body = serde_json::from_slice::<Value>(&answer.body).unwrap_or_else(|_| {
                Value::from(String::from_utf8_lossy(&answer.body).into_owned())
            });
            let recorded = json!({
                "status": answer.status.as_u16(),
                "headers": headers,
                "body": body,
            });
            std::fs::write(
                folder.join(format!("pull-{number}.json")),
                format!("{recorded:#}\n"),
            )?;
        }
        Ok(())
    })
}
