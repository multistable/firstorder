// SPDX-License-Identifier: Apache-2.0
//! Whether the server can serve, and which build the program is: what `/readyz` answers, to anyone who asks.

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use pg::Database;
use wire::flow::{RunnerBuild, RunnerVersion};
use wire::{Readiness, Refusal};

/// Which build this program is, as its build script was told it. It is the one place that says so: `/readyz` answers it, and [`of_a_runner`] gives it to a runner (of a pool).
pub(crate) const BUILD: Readiness = named(
    option_env!("FIRSTORDER_BUILD_VERSION"),
    option_env!("FIRSTORDER_BUILD_COMMIT"),
);

/// Returns the build of a merge's `version` and `commit`; or, where a build was told neither, the version of the workspace, and that it is unreleased. The build script stops a build that was told one alone.
const fn named(version: Option<&'static str>, commit: Option<&'static str>) -> Readiness {
    match (version, commit) {
        (Some(version), Some(build)) => Readiness { version, build },
        (None, Some(_) | None) | (Some(_), None) => Readiness {
            version: env!("CARGO_PKG_VERSION"),
            build: Readiness::UNRELEASED,
        },
    }
}

/// Returns the version and the build by which a runner (of a pool) that runs in the program of `build` names itself at `register`, and at each call after it: those that `/readyz` of the same program answers.
///
/// # Errors
///
/// `bad_ref` where either is empty, which a build script never lets through.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "no command runs a runner (of a pool) yet, and the first that does names it by this"
    )
)]
pub(crate) fn of_a_runner(build: Readiness) -> Result<(RunnerVersion, RunnerBuild), Box<Refusal>> {
    let version = build.version.parse().map_err(Box::new)?;
    let build = build.build.parse().map_err(Box::new)?;
    Ok((version, build))
}

/// Answers whether the server can serve: 200 where a transaction of its database begins and ends, else 503; and says beside either, in the same words, which build the program is.
pub(super) async fn readyz(State(database): State<Database>) -> Response {
    said(status(&database).await, BUILD)
}

/// Returns 200 where a transaction of `database` begins and ends, else 503.
async fn status(database: &Database) -> StatusCode {
    let Ok(transaction) = database.begin().await else {
        return StatusCode::SERVICE_UNAVAILABLE;
    };
    match transaction.finish().await {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::SERVICE_UNAVAILABLE,
    }
}

/// Returns the answer of `status` whose body is `build`, as JSON. Two texts always write as JSON; were they ever not to, the status, which a probe reads, would still be answered.
fn said(status: StatusCode, build: Readiness) -> Response {
    match serde_json::to_string(&build) {
        Ok(body) => (status, [(header::CONTENT_TYPE, "application/json")], body).into_response(),
        Err(_) => status.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::{Value, json};
    use wire::flow::RegisterCall;

    use super::{BUILD, StatusCode, header, named, of_a_runner, said};

    /// The schema of what `/readyz` answers of the program, as the repository holds it.
    const SCHEMA: &str = include_str!("../../../../../contracts/ready.json");

    /// A merge's version, made up.
    const VERSION: &str = "0.1.0-alpha.1.17";

    /// That merge's commit.
    const COMMIT: &str = "4f0c1d2e3b5a69788796a5b4c3d2e1f00f1e2d3c";

    /// A merge's build says its version and its commit, and any other says the workspace's version and that it is unreleased, each in the same words whether or not it can serve. No run of the built program shows the first, since what the tests build is no merge.
    ///
    /// Scenario: a build that was told a made-up merge's version and commit, and one that was told neither, are each answered with the status 200 and with 503.
    ///
    /// Expected behavior:
    /// - each answer keeps its status, and is JSON;
    /// - each body holds the version and the build of its kind and no other field, the same at both statuses;
    /// - the committed schema admits each body.
    #[tokio::test]
    async fn each_kind_of_build_says_the_same_at_either_status() {
        let schema: Value = serde_json::from_str(SCHEMA).unwrap();
        let contract = jsonschema::validator_for(&schema).unwrap();
        let kinds = [
            (
                named(Some(VERSION), Some(COMMIT)),
                json!({ "version": VERSION, "build": COMMIT }),
            ),
            (
                named(None, None),
                json!({ "version": env!("CARGO_PKG_VERSION"), "build": "unreleased" }),
            ),
        ];

        for (build, expected) in kinds {
            for status in [StatusCode::OK, StatusCode::SERVICE_UNAVAILABLE] {
                let answer = said(status, build);

                assert_eq!(answer.status(), status, "{expected}");
                assert_eq!(answer.headers()[header::CONTENT_TYPE], "application/json");
                let body = to_bytes(answer.into_body(), 1024).await.unwrap();
                let body: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(body, expected, "{status}");
                assert!(contract.is_valid(&body), "{body}");
            }
        }
    }

    /// A runner (of a pool) registers by the version and the build that `/readyz` of the same program answers. No caller could show it, since no command runs a runner yet.
    ///
    /// Scenario: a `register` is made of what a runner is given in a program of a made-up merge's build, and in this one, which was told of no merge.
    ///
    /// Expected behavior:
    /// - the first gives the merge's version, and its commit as the build;
    /// - the second gives the workspace's version, and `unreleased` as the build.
    #[test]
    fn a_runner_registers_by_the_build_that_readyz_answers() {
        let register = |build| {
            let (version, build) = of_a_runner(build).unwrap();
            let runner = "runner-1".parse().unwrap();
            serde_json::to_value(RegisterCall {
                runner,
                version,
                build,
            })
            .unwrap()
        };

        assert_eq!(
            register(named(Some(VERSION), Some(COMMIT))),
            json!({ "runner": "runner-1", "version": VERSION, "build": COMMIT })
        );
        assert_eq!(
            register(BUILD),
            json!({ "runner": "runner-1", "version": env!("CARGO_PKG_VERSION"), "build": "unreleased" })
        );
    }
}
