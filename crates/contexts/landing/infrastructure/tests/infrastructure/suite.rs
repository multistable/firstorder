// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub, held to each clause of its port's suite, against a stand-in for GitHub that answers as each clause scripts.

use firstorder_landing_infrastructure::GitHub;
use jiff::Timestamp;
use landing_domain::{OnPull, Said};
use landing_ports::suite::{self, Forges, Scripts};
use landing_ports::{Forge, Unreadable};
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{
    BranchName, EventName, ForgeFailure, Login, PullFound, PullRef, RepositoryName,
};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::stand_in::{answer, answering, open_body};
use crate::standing::{everything, no_pull};

/// Returns what GitHub answers a question that is scripted as `scripts` says: `holds`, or the answer that its documentation gives for the failure.
fn given(scripts: &Scripts, holds: &Value) -> ResponseTemplate {
    let empty = json!({"message": "planted"});
    match scripts {
        Scripts::Found => answer(200, holds),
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
    }
}

/// The forge on GitHub, with the stand-in for GitHub that it asks, which lives as long as it.
struct Served {
    /// The stand-in for GitHub.
    _server: MockServer,
    /// The forge, asking the stand-in by no account.
    forge: GitHub,
}

impl Served {
    /// Returns the forge that asks `server`.
    fn by(server: MockServer) -> Self {
        let forge = GitHub::new(&server.uri(), None).unwrap();
        Self {
            _server: server,
            forge,
        }
    }
}

impl Forge for Served {
    fn read(
        &self,
        pulls: &[PullRef],
    ) -> impl Future<Output = Vec<Result<PullFound, ForgeFailure>>> + Send {
        self.forge.read(pulls)
    }

    async fn of_branch(
        &self,
        repository: &RepositoryName,
        branch: &BranchName,
    ) -> Result<Vec<PullFound>, ForgeFailure> {
        self.forge.of_branch(repository, branch).await
    }

    async fn on(&self, pull: &PullRef) -> Result<OnPull, ForgeFailure> {
        self.forge.on(pull).await
    }

    async fn may_write(
        &self,
        repository: &RepositoryName,
        person: &Login,
    ) -> Result<bool, ForgeFailure> {
        self.forge.may_write(repository, person).await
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
        let answers = script
            .iter()
            .map(|(pull, holds)| {
                (
                    format!("/repos/{}/pulls/{}", pull.repository, pull.number),
                    given(holds, &open_body()),
                )
            })
            .collect();
        Served::by(answering(answers).await)
    }

    async fn standing(&self, scripts: &Scripts) -> Served {
        let mut listed = open_body();
        listed["number"] = json!(1);
        listed["head"]["ref"] = json!("reminder");
        let repository = "/repos/multistable/firstorder";
        let server = answering(vec![
            (
                format!("{repository}/pulls"),
                given(scripts, &json!([listed])),
            ),
            (
                format!("{repository}/collaborators/ada/permission"),
                given(scripts, &json!({"permission": "write"})),
            ),
        ])
        .await;
        for (n, holds) in [(1, everything()), (2, no_pull())] {
            Mock::given(method("POST"))
                .and(path("/graphql"))
                .and(body_partial_json(json!({"variables": {"number": n}})))
                .respond_with(given(scripts, &holds))
                .mount(&server)
                .await;
        }
        Served::by(server)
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

/// What stands on a pull is answered, or is the forge's failure.
///
/// Scenario: the suite's clause of that name, on GitHub's stand-in, which lists the recorded open pull under the number 1 and the branch `reminder`, answers of pull 2 as GitHub does of one that is not there, and answers 401, 403 with no question remaining and the reset at `1797869381`, 503 and 422 for the four failures, limited until that reset.
///
/// Expected behavior:
/// - each outcome that the clause's doc lists.
#[tokio::test]
async fn what_stands_on_a_pull_is_answered_or_is_the_forges_failure() {
    let until = Time::from(Timestamp::from_second(1_797_869_381).unwrap());
    suite::what_stands_on_a_pull_is_answered_or_is_the_forges_failure(&OnGitHub, until).await;
}
