// SPDX-License-Identifier: Apache-2.0
//! The stand-in for the forge, held to each clause of its port's suite, as every forge is.

use std::future::ready;

use firstorder_landing_application::testing::{Scripted, found};
use landing_domain::{Conflict, OnPull, Runs};
use landing_ports::suite::{self, Forges, Scripts, pull};
use wire::Time;
use wire::landing::{PullFound, PullRef, PullState};

/// What the stand-in's tests hand the suite: a stand-in scripted as each clause says, a pull found open.
struct Stand;

impl Forges for Stand {
    type Forge = Scripted;

    fn scripted(&self, script: &[(PullRef, Scripts)]) -> impl Future<Output = Scripted> {
        ready(Scripted::new(script.iter().map(|(pull, scripts)| {
            let open = PullFound {
                pull: pull.clone(),
                ..found(1, PullState::Open)
            };
            (pull.clone(), scripts.answer(open))
        })))
    }

    fn standing(&self, scripts: &Scripts) -> impl Future<Output = Scripted> {
        let open = found(1, PullState::Open);
        let on = OnPull {
            latest: open.latest.clone(),
            runs: Runs::All(Vec::new()),
            conflict: Conflict::No,
            words: Vec::new(),
        };
        let repository = pull(1).repository;
        let (branch, ada) = ("reminder".parse().unwrap(), "ada".parse().unwrap());
        let mut forge = Scripted::default();
        forge.script_branch(repository.clone(), branch, scripts.answer(vec![open]));
        forge.script_on(pull(1), scripts.answer(on));
        forge.script_may_write(repository, ada, scripts.answer(true));
        ready(forge)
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

/// What stands on a pull is answered, or is the forge's failure.
///
/// Scenario: the suite's clause of that name, on the stand-in, limited until 19 December 2026, 08:00 UTC.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_stands_on_a_pull_is_answered_or_is_the_forges_failure() {
    let until: Time = serde_json::from_value(serde_json::json!("2026-12-19T08:00:00Z")).unwrap();
    suite::what_stands_on_a_pull_is_answered_or_is_the_forges_failure(&Stand, until).await;
}
