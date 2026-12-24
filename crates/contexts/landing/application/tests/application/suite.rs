// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the forge, held to each clause of its port's suite, as every forge is.

use std::future::ready;

use firstorder_landing_application::testing::{Scripted, found};
use landing_ports::suite::{self, Forges, Scripts};
use wire::Time;
use wire::landing::{PullFound, PullRef, PullState};

/// What the stand-in's tests hand the suite: a stand-in scripted as each clause says, a pull found open.
struct Stand;

impl Forges for Stand {
    type Forge = Scripted;

    fn scripted(&self, script: &[(PullRef, Scripts)]) -> impl Future<Output = Scripted> {
        ready(Scripted::new(script.iter().map(|(pull, scripts)| {
            let answer = match scripts {
                Scripts::Found => Ok(PullFound {
                    pull: pull.clone(),
                    ..found(1, PullState::Open)
                }),
                Scripts::Fails(failure) => Err(failure.clone()),
            };
            (pull.clone(), answer)
        })))
    }
}

/// Each pull is answered once, in the order asked, and a missing one ends nothing.
///
/// Scenario: the suite's clause of that name, on the stand-in.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_pull_is_answered_once_in_the_order_asked_and_a_missing_one_ends_nothing() {
    suite::each_pull_is_answered_once_in_the_order_asked_and_a_missing_one_ends_nothing(&Stand)
        .await;
}

/// After the forge's own failure, each later pull is answered as the failed one.
///
/// Scenario: the suite's clause of that name, on the stand-in, limited until 19 December 2026, 08:00 UTC.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn after_the_forges_own_failure_each_later_pull_is_answered_as_the_failed_one() {
    let until: Time = serde_json::from_value(serde_json::json!("2026-12-19T08:00:00Z")).unwrap();
    suite::after_the_forges_own_failure_each_later_pull_is_answered_as_the_failed_one(
        &Stand, until,
    )
    .await;
}
