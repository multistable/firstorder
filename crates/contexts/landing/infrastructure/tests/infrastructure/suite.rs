// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub, held to each clause of its port's suite, against a stand-in for GitHub that answers as each clause scripts.

use firstorder_landing_infrastructure::GitHub;
use jiff::Timestamp;
use landing_domain::Said;
use landing_ports::suite::{self, Forges, Scripts};
use landing_ports::{Forge, Unreadable};
use wire::Time;
use wire::landing::{EventName, ForgeFailure, PullFound, PullRef};
use wiremock::{MockServer, ResponseTemplate};

use crate::stand_in::{answer, answering, open_body};

/// The forge on GitHub, with the stand-in for GitHub that it asks, which lives as long as it.
struct Served {
    /// The stand-in for GitHub.
    _server: MockServer,
    /// The forge, asking the stand-in by no account.
    forge: GitHub,
}

impl Forge for Served {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.forge.read(pulls)
    }

    fn told(&self, event: &EventName, body: &str) -> Result<Said, Unreadable> {
        self.forge.told(event, body)
    }
}

/// What the adapter's tests hand the suite: a stand-in for GitHub that gives, for each pull scripted, the answer that GitHub's documentation gives for it.
struct OnGitHub;

impl Forges for OnGitHub {
    type Forge = Served;

    async fn scripted(&self, script: &[(PullRef, Scripts)]) -> Served {
        let empty = serde_json::json!({"message": "planted"});
        let answers = script
            .iter()
            .map(|(pull, holds)| {
                let given: ResponseTemplate = match holds {
                    Scripts::Found => answer(200, &open_body()),
                    Scripts::Fails(ForgeFailure::Missing) => answer(404, &empty),
                    Scripts::Fails(ForgeFailure::Refused) => answer(401, &empty),
                    Scripts::Fails(ForgeFailure::Limited { until }) => answer(403, &empty)
                        .insert_header("x-ratelimit-remaining", "0")
                        .insert_header(
                            "x-ratelimit-reset",
                            Timestamp::from(*until).as_second().to_string(),
                        ),
                    Scripts::Fails(ForgeFailure::Unreachable) => answer(503, &empty),
                    Scripts::Fails(ForgeFailure::Unreadable) => answer(422, &empty),
                };
                (
                    format!("/repos/{}/pulls/{}", pull.repository, pull.number),
                    given,
                )
            })
            .collect();
        let server = answering(answers).await;
        let forge = GitHub::new(&server.uri(), None).unwrap();
        Served {
            _server: server,
            forge,
        }
    }
}

/// Each pull is answered once, in the order asked, and a missing one ends nothing.
///
/// Scenario: the suite's clause of that name, on GitHub's stand-in, a pull found answered by the recorded open pull and one not held by 404.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn each_pull_is_answered_once_in_the_order_asked_and_a_missing_one_ends_nothing() {
    suite::each_pull_is_answered_once_in_the_order_asked_and_a_missing_one_ends_nothing(&OnGitHub)
        .await;
}

/// After the forge's own failure, each later pull is answered as the failed one.
///
/// Scenario: the suite's clause of that name, on GitHub's stand-in, which answers 401, 403 with no question remaining and the reset at `1797869381`, 503 and 422 for the four failures, limited until that reset.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn after_the_forges_own_failure_each_later_pull_is_answered_as_the_failed_one() {
    let until = Time::from(Timestamp::from_second(1_797_869_381).unwrap());
    suite::after_the_forges_own_failure_each_later_pull_is_answered_as_the_failed_one(
        &OnGitHub, until,
    )
    .await;
}
