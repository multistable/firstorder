// SPDX-License-Identifier: Apache-2.0
//! How GitHub is asked what stands on a pull, which pulls come from a branch and whether a person may write, and the answers of the last two.

use firstorder_landing_infrastructure::GitHub;
use landing_ports::Forge;
use serde_json::{Value, json};
use wire::landing::{Account, BranchName, ForgeFailure, Login, PullFound, PullState};
use wiremock::ResponseTemplate;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer};

use super::{COMMIT, everything, with, without};
use crate::stand_in::{answer, answering, forge_at, outside, pull};

/// The path of a repository's pulls on GitHub's REST API.
const PULLS: &str = "/repos/multistable/firstorder/pulls";

/// Returns the pull `n` as GitHub lists it, open, from `branch` in its own repository, as the program's bot opened it.
fn listed(n: usize, branch: &str) -> Value {
    json!({
        "number": n,
        "state": "open",
        "merged_at": null,
        "merge_commit_sha": null,
        "draft": false,
        "head": {"ref": branch, "sha": COMMIT, "repo": {"id": 7}},
        "base": {"repo": {"id": 7}},
        "user": {"login": "firstorder[bot]", "type": "Bot"},
        "body": "Card: FO-12",
    })
}

/// Returns what one forge says of the pulls of each branch in `asked`, asked in turn of a GitHub that answers each as it is given there, and the query of each question.
async fn of_branches(
    asked: Vec<(&str, ResponseTemplate)>,
) -> Vec<(Result<Vec<PullFound>, ForgeFailure>, Vec<(String, String)>)> {
    let server = MockServer::start().await;
    let mut branches: Vec<BranchName> = Vec::new();
    for (branch, answer) in asked {
        branches.push(branch.parse().unwrap());
        Mock::given(method("GET"))
            .and(path(PULLS))
            .respond_with(answer)
            .up_to_n_times(1)
            .mount(&server)
            .await;
    }
    let forge = forge_at(&server);
    let mut answers = Vec::new();
    for branch in &branches {
        answers.push(forge.of_branch(&pull(1).repository, branch).await);
    }
    let questions = server.received_requests().await.unwrap();
    let queries = questions
        .iter()
        .map(|question| question.url.query_pairs().into_owned().collect());
    answers.into_iter().zip(queries).collect()
}

/// What stands on a pull is asked in one question, by the account's token, that names the pull beside the query, asks for the newest of each list, and asks for no word that anybody wrote.
///
/// Scenario: a forge with a made-up token asks the stand-in once what stands on pull 12.
///
/// Expected behavior:
/// - the stand-in was asked one question, in JSON, with the token as a bearer's;
/// - the repository's owner and name and the pull's number are the query's variables, and the query names none of them;
/// - the query asks for the last hundred reviews, the last comment in a thread of each, and the last hundred comments, and for the first hundred runs and whether there are more;
/// - the query asks for no title and no text: none of GitHub's fields that hold one stands in it.
#[tokio::test]
async fn what_stands_on_a_pull_is_asked_in_one_question_that_asks_for_no_words() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/graphql"))
        .respond_with(answer(200, &everything()))
        .mount(&server)
        .await;
    let token = Some("made-up-token-0000".to_owned());
    let forge = GitHub::new(outside(), &server.uri(), token).unwrap();

    let stands = forge.on(&pull(12)).await;

    assert!(stands.is_ok(), "{stands:?}");
    let asked = server.received_requests().await.unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0].headers["authorization"],
        "Bearer made-up-token-0000"
    );
    assert_eq!(asked[0].headers["content-type"], "application/json");
    let body: Value = serde_json::from_slice(&asked[0].body).unwrap();
    assert_eq!(
        body["variables"],
        json!({"owner": "multistable", "name": "firstorder", "number": 12})
    );
    let query = body["query"].as_str().unwrap();
    let words: Vec<&str> = query.split_whitespace().collect();
    let line = words.join(" ");
    for asks in [
        "contexts(first: 100) { pageInfo { hasNextPage } nodes {",
        "reviews(last: 100) { nodes {",
        "comments(last: 1) { nodes { fullDatabaseId } }",
        "comments(last: 100) { nodes {",
    ] {
        assert_eq!(line.matches(asks).count(), 1, "{asks}");
    }
    for never in [
        "multistable",
        "title",
        "body",
        "bodyText",
        "bodyHTML",
        "path",
        "diffHunk",
        "url",
        "email",
    ] {
        let words = query.split(|letter: char| !letter.is_ascii_alphanumeric());
        assert_eq!(words.filter(|word| *word == never).count(), 0, "{never}");
    }
}

/// The pulls of a branch are those that were opened from it in its own repository, in whatever state, each as found.
///
/// Scenario: GitHub lists, for the branch `reminder`: pull 9 open; pull 8 merged by a commit; pull 7 closed; pull 6 from a fork's branch of that name; pull 5 from a fork that was deleted; and pull 4 from the branch `Reminder`. Then it lists none for a branch whose name holds `&`, `#`, `%`, `+` and `=`.
///
/// Expected behavior:
/// - pulls 9, 8 and 7 are found, open, merged by that commit and closed, each from no fork, by the program's bot;
/// - GitHub was asked for the pulls from `multistable:reminder`, in every state, a hundred at most; and for the other branch by its whole name;
/// - the other branch has none.
#[tokio::test]
async fn the_pulls_of_a_branch_are_those_opened_from_it_in_its_own_repository() {
    let merged = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
    let set = |n: usize, changes: &[(&str, Value)]| {
        let listed = listed(n, "reminder");
        changes
            .iter()
            .fold(listed, |pull, (at, value)| with(pull, at, value.clone()))
    };
    let closed = ("/state", json!("closed"));
    let by = ("/merge_commit_sha", json!(merged));
    let at = ("/merged_at", json!("2026-12-20T09:00:00Z"));
    let pulls = json!([
        listed(9, "reminder"),
        set(8, &[closed.clone(), at, by.clone()]),
        set(7, &[closed, by]),
        set(6, &[("/head/repo/id", json!(8))]),
        set(5, &[("/head/repo", Value::Null)]),
        listed(4, "Reminder"),
    ]);

    let odd = "a&b#c%d+e=f";
    let asked = vec![
        ("reminder", answer(200, &pulls)),
        (odd, answer(200, &json!([]))),
    ];
    let answers = of_branches(asked).await;

    let found = answers[0].0.as_ref().unwrap();
    let states: Vec<_> = found
        .iter()
        .map(|found| (found.pull.clone(), found.state.clone()))
        .collect();
    let commit = merged.parse().unwrap();
    assert_eq!(
        states,
        [
            (pull(9), PullState::Open),
            (pull(8), PullState::Merged { commit }),
            (pull(7), PullState::Closed),
        ]
    );
    let bot = Account::Bot("firstorder[bot]".parse().unwrap());
    assert!(found.iter().all(|found| !found.fork && found.author == bot));
    let asked = |head: &str| {
        [("head", head), ("state", "all"), ("per_page", "100")]
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
    };
    assert_eq!(answers[0].1, asked("multistable:reminder"));
    assert_eq!(
        answers[1],
        (
            Ok(Vec::new()),
            asked(&format!("multistable:{odd}")).to_vec()
        )
    );
}

/// A list of pulls that may go on, or that holds a pull that lacks a field, cannot be read, and is never a branch with no pull.
///
/// Scenario: GitHub lists 99 pulls of a branch; an open pull with no merge's commit; one pull with each other field that is read left out, one at a time, its text and its branch's repository among them, which are null where there is none; and 100 pulls. Then it answers 404 and 503.
///
/// Expected behavior:
/// - the 99 are found, and so is the open pull;
/// - each list whose pull lacks another field is unreadable, and so is the list of 100;
/// - 404 is missing and 503 unreachable.
#[tokio::test]
async fn a_list_of_pulls_that_may_go_on_or_lacks_a_field_is_unreadable() {
    let many = |most: usize| {
        let pulls: Vec<Value> = (1..=most).map(|n| listed(n, "reminder")).collect();
        answer(200, &json!(pulls))
    };
    let fields = [
        "/number",
        "/state",
        "/merged_at",
        "/draft",
        "/head",
        "/head/ref",
        "/head/sha",
        "/head/repo",
        "/base",
        "/base/repo",
        "/user",
        "/user/login",
        "/user/type",
        "/body",
    ];
    let lacking = fields.map(|field| {
        let pulls = json!([without(listed(9, "reminder"), field)]);
        (field, answer(200, &pulls), ForgeFailure::Unreadable)
    });
    let bare = without(listed(9, "reminder"), "/merge_commit_sha");
    let failing = [
        ("a hundred", many(100), ForgeFailure::Unreadable),
        ("404", answer(404, &json!({})), ForgeFailure::Missing),
        ("503", answer(503, &json!({})), ForgeFailure::Unreachable),
    ];
    let mut cases = vec![("99", Ok(99)), ("an open pull's least", Ok(1))];
    let mut asked = vec![
        ("reminder", many(99)),
        ("reminder", answer(200, &json!([bare]))),
    ];
    for (case, answer, failure) in lacking.into_iter().chain(failing) {
        cases.push((case, Err(failure)));
        asked.push(("reminder", answer));
    }

    let answers = of_branches(asked).await;

    assert_eq!(answers.len(), cases.len());
    for ((case, expected), (pulls, _)) in cases.into_iter().zip(answers) {
        assert_eq!(pulls.map(|pulls| pulls.len()), expected, "{case}");
    }
}

/// A person may write to a repository where GitHub gives them `write` or `admin` there, and only there.
///
/// Scenario: GitHub answers of one person each: `admin`; `write`; `read`; `none`; a word that is none of its four; no permission at all; 404, as of a person whom it does not know there; 403; 403 with no question remaining and a reset; and 401. Then the forge is asked of a person whose login holds a `/`.
///
/// Expected behavior:
/// - the first two may write; `read`, `none` and 404 may not;
/// - the fifth and the sixth are unreadable; 403 is missing, 403 with a reset limited until it, and 401 refused;
/// - of the last, who may not, GitHub was not asked.
#[tokio::test]
async fn a_person_may_write_where_github_gives_them_write_or_admin() {
    let given = |role: &str| answer(200, &json!({"permission": role, "role_name": "planted"}));
    let limited = ForgeFailure::Limited {
        until: super::time("2026-12-21T16:09:41Z"),
    };
    let table = [
        ("ada", given("admin"), Ok(true)),
        ("grace", given("write"), Ok(true)),
        ("lin", given("read"), Ok(false)),
        ("mallory", given("none"), Ok(false)),
        ("odd", given("maintain"), Err(ForgeFailure::Unreadable)),
        (
            "short",
            answer(200, &json!({})),
            Err(ForgeFailure::Unreadable),
        ),
        ("gone", answer(404, &json!({})), Ok(false)),
        (
            "untold",
            answer(403, &json!({})),
            Err(ForgeFailure::Missing),
        ),
        (
            "limited",
            answer(403, &json!({}))
                .insert_header("x-ratelimit-remaining", "0")
                .insert_header("x-ratelimit-reset", "1797869381"),
            Err(limited),
        ),
        (
            "refused",
            answer(401, &json!({})),
            Err(ForgeFailure::Refused),
        ),
    ];
    let of =
        |person: &str| format!("/repos/multistable/firstorder/collaborators/{person}/permission");
    let answers = table
        .iter()
        .map(|(person, answer, _)| (of(person), answer.clone()));
    let server = answering(answers.collect()).await;
    let forge = forge_at(&server);
    let repository = pull(1).repository;
    let login = |login: &str| login.parse::<Login>().unwrap();

    for (person, _, expected) in &table {
        let answer = forge.may_write(&repository, &login(person)).await;

        assert_eq!(&answer, expected, "{person}");
    }
    let odd = forge.may_write(&repository, &login("ada/../grace")).await;
    assert_eq!(odd, Ok(false));
    assert_eq!(server.received_requests().await.unwrap().len(), table.len());
}
