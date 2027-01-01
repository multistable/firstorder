// SPDX-License-Identifier: Apache-2.0
//! What guards a repository, read from GitHub's answers, against law 38 of `docs/spec/landing.md`: what each answer says, what one that is not shown leaves unknown, and what ends the asking. Each answer is written by hand, in the shape that GitHub documents, for one made-up repository.

use std::collections::BTreeMap;

use firstorder_landing_infrastructure::{GitHub, workflows};
use landing_domain::guards::{
    BranchRule, Bypass, GuardsRead, LaterPush, OlderProtection, OwnersAsked, OwnersFile, PullRule,
    RuleAsks, RulesRead, TeamsAsked,
};
use landing_domain::workflows::{WorkflowRead, Workflows};
use landing_ports::Guards;
use serde_json::{Value, json};
use wire::landing::ForgeFailure;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::stand_in::{answer, outside};

mod branch;
mod files;

/// The repository's own path, before each path of these tests.
const CORE: &str = "/repos/acme/core";

/// The latest commit of the repository's default branch.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// Where GitHub gives the rules of the default branch.
const RULES: &str = "/rules/branches/main";

/// Where GitHub gives the one ruleset that holds them.
const RULESET: &str = "/rulesets/42";

/// Where GitHub gives the first place of an owners file.
const OWNERS: &str = "/contents/.github/CODEOWNERS";

/// Where GitHub lists the workflows.
const WORKFLOWS: &str = "/contents/.github/workflows";

/// Where GitHub gives the one workflow.
const BUILD: &str = "/contents/.github/workflows/build.yml";

/// The text of the one workflow.
const BUILD_TEXT: &str = "on: pull_request\npermissions: {}\njobs: {test: {}}\n";

/// What GitHub answers at each path below [`CORE`], of which the empty one is the repository itself. It answers 404 at any other.
type Answers = BTreeMap<&'static str, ResponseTemplate>;

/// Returns what GitHub answers of a file, whose bytes are `text`.
fn raw(text: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_string(text)
}

/// Returns an answer of `status` that says nothing of a limit.
fn refusal(status: u16) -> ResponseTemplate {
    answer(status, &json!({"message": "Not shown."}))
}

/// Returns what a rule asks of a pull request, as GitHub gives it: one approval, of an owner of the code, which a later push takes back.
fn parameters() -> Value {
    json!({
        "allowed_merge_methods": ["squash"],
        "dismiss_stale_reviews_on_push": true,
        "require_code_owner_review": true,
        "require_last_push_approval": false,
        "required_approving_review_count": 1,
        "required_review_thread_resolution": false,
        "required_reviewers": []
    })
}

/// Returns a rule of the sort `sort`, of the one ruleset, that asks `parameters`.
fn rule(sort: &str, parameters: &Value) -> Value {
    json!({"type": sort, "ruleset_source_type": "Repository", "ruleset_source": "acme/core", "ruleset_id": 42, "parameters": parameters})
}

/// Returns what GitHub answers of a repository whose default branch is well guarded, by one ruleset and no older protection, and that has one workflow.
fn guarded() -> Answers {
    let branch = json!({"name": "main", "commit": {"sha": COMMIT}, "protected": true, "protection": {"enabled": false}});
    let deletion = json!({"type": "deletion", "ruleset_id": 42});
    let rules = json!([deletion, rule("pull_request", &parameters())]);
    let listed = json!([{"name": "build.yml", "path": ".github/workflows/build.yml", "type": "file", "size": 1}]);
    BTreeMap::from([
        ("", answer(200, &json!({"id": 7, "default_branch": "main"}))),
        ("/branches/main", answer(200, &branch)),
        (RULES, answer(200, &rules)),
        (
            RULESET,
            answer(200, &json!({"id": 42, "current_user_can_bypass": "never"})),
        ),
        (OWNERS, raw("* @acme/core\n")),
        (WORKFLOWS, answer(200, &listed)),
        (BUILD, raw(BUILD_TEXT)),
    ])
}

/// What a pull request has to meet by [`parameters`].
fn asked() -> PullRule {
    PullRule {
        approvals: 1,
        owners: OwnersAsked::Yes(OwnersFile::EveryPath),
        teams: TeamsAsked::No,
        later_push: LaterPush::TakesItBack,
    }
}

/// Returns the one rule of the default branch, where it asks `asks` and the account that asks may not bypass it, as the rules are read.
fn of_one(asks: RuleAsks) -> RulesRead {
    let bypass = Bypass::Never;
    RulesRead::Read(vec![BranchRule { asks, bypass }])
}

/// Returns the one workflow, read whole.
fn build() -> WorkflowRead {
    let path = ".github/workflows/build.yml".parse().unwrap();
    WorkflowRead::Whole(workflows::read(path, BUILD_TEXT.as_bytes()).unwrap())
}

/// Returns what is read of [`guarded`].
fn well() -> GuardsRead {
    GuardsRead {
        branch: "main".parse().unwrap(),
        commit: COMMIT.parse().unwrap(),
        rules: of_one(RuleAsks::Pull(asked())),
        older: OlderProtection::None,
        workflows: Workflows::Read(vec![build()]),
    }
}

/// What is read of a repository, and each question that was asked, by its path below [`CORE`] and its query.
type Read = (Result<GuardsRead, ForgeFailure>, Vec<String>);

/// Returns the forge at `server`, asked by the account of a made-up token.
fn account_at(server: &MockServer) -> GitHub {
    let token = Some("made-up-token-0000".to_owned());
    GitHub::new(outside(), &server.uri(), token).unwrap()
}

/// Reads what guards `acme/core` of a stand-in that gives `answers`, each at its path, as an account.
async fn read(answers: Answers) -> Read {
    read_by(answers, account_at).await
}

/// Reads what guards `acme/core` of a stand-in that gives `answers`, each at its path, by what `forge` returns for it.
async fn read_by(answers: Answers, forge: fn(&MockServer) -> GitHub) -> Read {
    let server = MockServer::start().await;
    for (at, answer) in answers {
        Mock::given(method("GET"))
            .and(path(format!("{CORE}{at}")))
            .respond_with(answer)
            .mount(&server)
            .await;
    }
    let repository = "acme/core".parse().unwrap();
    let read = forge(&server).guards_of(&repository).await;
    let heard = server.received_requests().await.unwrap();
    let asked = heard.iter().map(|request| {
        let url = request.url.as_str();
        let (_, asked) = url.split_once(CORE).unwrap();
        asked.to_owned()
    });
    (read, asked.collect())
}

/// Reads what guards `acme/core` of a stand-in that gives what [`guarded`] does, but `answer` at the path `at`.
async fn with(at: &'static str, answer: ResponseTemplate) -> Read {
    let mut answers = guarded();
    answers.insert(at, answer);
    read(answers).await
}

/// What guards a repository is read whole, by one question for each thing, and each of its files at the commit at which the branch stood.
///
/// Scenario: a repository whose default branch has a ruleset that asks for an owner's approval and keeps the branch from being deleted, an owners file that gives every path an owner, no older protection, and one workflow.
///
/// Expected behavior:
/// - the branch, its commit, its one rule that guards it from a change, who may bypass it and the workflow are as GitHub gave them;
/// - each thing was asked for once, in the order below, the ruleset too, which holds two rules.
#[tokio::test]
async fn what_guards_a_repository_is_read_whole_by_one_question_for_each_thing() {
    let (read, asked) = read(guarded()).await;

    assert_eq!(read, Ok(well()));
    let at = |path: &str| format!("{path}?ref={COMMIT}");
    assert_eq!(
        asked,
        [
            String::new(),
            "/branches/main".to_owned(),
            "/rules/branches/main?per_page=100".to_owned(),
            at(OWNERS),
            RULESET.to_owned(),
            at(WORKFLOWS),
            at(BUILD),
        ]
    );
}

/// A repository, or a branch, that GitHub does not show is the repository's own failure, whatever GitHub's word for it: nothing of it is known, and nothing more is asked.
///
/// Scenario: GitHub answers the repository 404, and 403 with no limit; and the branch 404, as it does of a repository with no commit.
///
/// Expected behavior:
/// - each is missing, and is the last thing that was asked.
#[tokio::test]
async fn a_repository_that_is_not_shown_is_missing() {
    for (at, status) in [("", 404), ("", 403), ("/branches/main", 404)] {
        let (read, asked) = with(at, refusal(status)).await;

        assert_eq!(read, Err(ForgeFailure::Missing), "{at}: {status}");
        assert_eq!(asked.last().unwrap(), at);
    }
}

/// GitHub's own failure ends the asking wherever it comes, and nothing that was read before it is given as if it were the whole.
///
/// Scenario: at each of the seven things that are asked for, in turn, GitHub cannot answer, 500; refuses the token, 401; and limits the account, 403 with the time at which it takes questions again.
///
/// Expected behavior:
/// - each is that failure, and the thing at which it came is the last that was asked for.
#[tokio::test]
async fn githubs_own_failure_ends_the_asking() {
    let limited = refusal(403)
        .insert_header("x-ratelimit-remaining", "0")
        .insert_header("x-ratelimit-reset", "1798804800");
    let until = serde_json::from_value(json!("2027-01-01T12:00:00Z")).unwrap();
    for (answer, failure) in [
        (refusal(500), ForgeFailure::Unreachable),
        (refusal(401), ForgeFailure::Refused),
        (limited, ForgeFailure::Limited { until }),
    ] {
        for at in guarded().into_keys() {
            let (read, asked) = with(at, answer.clone()).await;

            assert_eq!(read, Err(failure.clone()), "{at}");
            let last = asked.last().unwrap();
            assert_eq!(last.split('?').next().unwrap(), at);
        }
    }
}
