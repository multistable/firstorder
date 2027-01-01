// SPDX-License-Identifier: Apache-2.0
//! What the adapter tells of a delivery by the forge's port, and which of the events that the program reads name a pull, as law 22 of `docs/spec/landing.md` says.

use firstorder_landing_infrastructure::deliveries::said;
use landing_ports::{Forge as _, Unreadable};

use super::bodies::{body, event, pull, read_events};
use crate::stand_in::{self, answers, in_memory};

/// The forge on GitHub tells what a delivery says by the delivery alone, and asks GitHub nothing; and five of the events that the program reads name a pull.
///
/// Scenario: the body of each event that the program reads is handed to the adapter, over a stand-in for GitHub, as a text, and then a text that is no JSON object; and last the forge is asked for the pull 1 of `multistable/firstorder`, so that the stand-in, which would answer each of them 404, has one question to hear.
///
/// Expected behavior:
/// - each is told as it is read;
/// - a pull's event, a review's, a comment's, a thread's comment's and a thread's each name the pull, and no other event names one;
/// - the text that is no object is refused as none;
/// - the stand-in heard one question, the last, for that pull.
#[tokio::test]
async fn five_of_the_events_name_a_pull_and_the_forge_is_asked_nothing() {
    let events = read_events();
    let (mut server, forge) = in_memory(vec![answers("404 Not Found", "", "{}"); events.len() + 2]);
    let mut named = Vec::new();

    for name in events {
        let body = body(name).to_string();
        let told = forge.told(&event(name), &body);

        assert_eq!(told, said(&event(name), body.as_bytes()), "{name}");
        if let Some(of) = told.unwrap().pull() {
            named.push((name, of.clone()));
        }
    }
    let refused = forge.told(&event("push"), "[]");
    forge.read(&[stand_in::pull(1)]).await;
    let heard = server.heard();

    assert_eq!(
        named,
        [
            "pull_request",
            "pull_request_review",
            "issue_comment",
            "pull_request_review_comment",
            "pull_request_review_thread",
        ]
        .map(|name| (name, pull()))
    );
    assert_eq!(refused, Err(Unreadable::NoObject));
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert!(
        heard[0].starts_with("GET /repos/multistable/firstorder/pulls/1 "),
        "{heard:?}"
    );
}
