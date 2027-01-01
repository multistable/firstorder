// SPDX-License-Identifier: Apache-2.0
//! What stands on a pull, read from GitHub's answer to one question of its GraphQL API, whose shape is that of GitHub's published schema: what it holds, what it leaves out, and what it says went wrong. The two answers of what is not there are GitHub's own; no other is, since it answers that question to nobody without a token.

mod asked;
mod bounds;

use firstorder_landing_infrastructure::GitHub;
use landing_domain::{Conflict, OnPull, Reviewed, Runs, Word, WordNumber, Wrote};
use landing_ports::Forge;
use serde_json::{Value, json};
use wire::landing::{Account, ForgeFailure, StatusRun, StatusState};
use wire::{Open, Time};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::stand_in::{answer, pull};

/// The latest commit of each pull of these tests.
const COMMIT: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// A later commit than [`COMMIT`].
const NEXT: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// Returns the path of GitHub's answer where what it says of the pull stands, with `rest` after it.
fn of_the_pull(rest: &str) -> String {
    format!("/data/repository/pullRequest{rest}")
}

/// Returns the time `minute` minutes after 9:00 of one day, as GitHub writes it.
fn at(minute: u32) -> String {
    format!("2026-12-20T09:{minute:02}:00Z")
}

/// Returns the time that GitHub writes as `text`.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns GitHub's answer of a pull on which something of every sort stands.
pub(crate) fn everything() -> Value {
    let user = |login: &str| json!({"__typename": "User", "login": login});
    let bot = |login: &str| json!({"__typename": "Bot", "login": login});
    let run = |name: &str, status: &str, conclusion: Value, completed: Value| json!({"__typename": "CheckRun", "name": name, "status": status, "conclusion": conclusion, "completedAt": completed});
    let context = |name: &str, state: &str| json!({"__typename": "StatusContext", "context": name, "state": state, "createdAt": at(3)});
    let review = |number: &str, state: &str, submitted: Value, author: Value, threaded: Value| json!({"fullDatabaseId": number, "state": state, "submittedAt": submitted, "author": author, "comments": {"nodes": threaded}});
    let comment = |number: &str, author: Value| json!({"fullDatabaseId": number, "createdAt": at(9), "author": author});
    json!({"data": {"repository": {"pullRequest": {
        "headRefOid": COMMIT,
        "mergeable": "MERGEABLE",
        "statusCheckRollup": {
            "commit": {"oid": COMMIT},
            "contexts": {
                "pageInfo": {"hasNextPage": false},
                "nodes": [
                    run("build", "COMPLETED", json!("SUCCESS"), json!(at(1))),
                    run("lint", "COMPLETED", json!("TIMED_OUT"), json!(at(2))),
                    run("test", "IN_PROGRESS", Value::Null, Value::Null),
                    run("old", "COMPLETED", json!("STALE"), json!(at(2))),
                    run("again", "IN_PROGRESS", json!("FAILURE"), json!(at(2))),
                    context("deploy", "FAILURE"),
                    context("preview", "PENDING"),
                ],
            },
        },
        "reviews": {"nodes": [
            review("9007199254740993", "CHANGES_REQUESTED", json!(at(4)), user("ada"), json!([])),
            review("12", "COMMENTED", json!(at(5)), user("ada"), json!([{"fullDatabaseId": "70"}])),
            review("13", "APPROVED", json!(at(6)), bot("reviewer"), json!([])),
            review("14", "DISMISSED", json!(at(7)), bot("reviewer[bot]"), json!([])),
            review("15", "PENDING", Value::Null, bot("firstorder"), json!([])),
        ]},
        "comments": {"nodes": [
            comment("30", bot("firstorder")),
            comment("31", Value::Null),
            comment("32", json!({"__typename": "Mannequin", "login": "ada"})),
        ]},
    }}}})
}

/// Returns GitHub's answer of a repository that is not there, letter for letter as it gave it.
fn no_repository() -> Value {
    json!({"data": {"repository": null}, "errors": [{"type": "NOT_FOUND", "path": ["repository"], "locations": [{"line": 1, "column": 2}], "message": "Could not resolve to a Repository with the name 'octocat/no-such-repository-here'."}]})
}

/// Returns GitHub's answer of a pull that is not there, in a repository that is, letter for letter as it gave it.
pub(crate) fn no_pull() -> Value {
    json!({"data": {"repository": {"pullRequest": null}}, "errors": [{"type": "NOT_FOUND", "path": ["repository", "pullRequest"], "locations": [{"line": 1, "column": 49}], "message": "Could not resolve to a PullRequest with the number of 99999999."}]})
}

/// Returns `base` with what stands at the path `at` set to `value`.
fn with(mut base: Value, at: &str, value: Value) -> Value {
    *base.pointer_mut(at).unwrap() = value;
    base
}

/// Returns `base` with no field at the path `at`.
fn without(mut base: Value, at: &str) -> Value {
    let (holder, field) = at.rsplit_once('/').unwrap();
    let holder = base.pointer_mut(holder).unwrap().as_object_mut().unwrap();
    holder.remove(field).unwrap();
    base
}

/// Returns the path of each field in `value`, which stands at the path `at`, however deep the field stands.
fn fields(value: &Value, at: &str) -> Vec<String> {
    let mut found = Vec::new();
    match value {
        Value::Object(held) => {
            for (field, value) in held {
                let at = format!("{at}/{field}");
                found.extend(fields(value, &at));
                found.push(at);
            }
        }
        Value::Array(held) => {
            for (n, value) in held.iter().enumerate() {
                found.extend(fields(value, &format!("{at}/{n}")));
            }
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
    found
}

/// Returns what one forge answers of what stands on each of the pulls that the stand-in answers with `answers`, from the pull 1 on, each asked once.
async fn stands(answers: Vec<ResponseTemplate>) -> Vec<Result<OnPull, ForgeFailure>> {
    let server = MockServer::start().await;
    let mut asked = Vec::new();
    for (n, answer) in (1_u32..).zip(answers) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .and(body_partial_json(json!({"variables": {"number": n}})))
            .respond_with(answer)
            .expect(1)
            .mount(&server)
            .await;
        asked.push(pull(n));
    }
    let forge = GitHub::new(&server.uri(), None).unwrap();
    let mut stands = Vec::new();
    for pull in &asked {
        stands.push(forge.on(pull).await);
    }
    stands
}

/// What stands on a pull is read in landing's words: its latest commit, the state of each run there, whether it conflicts, and each review and comment by its number, its account and its time.
///
/// Scenario: GitHub answers a pull with a run of each sort: passed, timed out, in progress, stale, and in progress again with the ending and the time of a run before, a commit's status that failed and one that is pending; five reviews: one that asks for changes, whose number is greater than a double holds, one in words with a comment in a thread, an approval and one that was taken back, of a bot whose login is written without `[bot]` and then with it, and one that was not submitted; and three comments: of a bot, of nobody, and of a placeholder account of the login `ada`.
///
/// Expected behavior:
/// - each run has its state, one that is stale kept as the word that it is, and when it ended, where it did; and the one in progress again is pending, whatever ending stands beside it;
/// - each review says what it says and the number of its comment in a thread, and the one that was not submitted is not there;
/// - both forms of the bot's login are one account, `reviewer[bot]`; and nobody, and the placeholder, are no account.
#[tokio::test]
async fn what_stands_on_a_pull_is_read_in_landings_words() {
    let run = |name: &str, state: Open<StatusState>, ended: Option<u32>| StatusRun {
        name: name.parse().unwrap(),
        state,
        at: ended.map(|minute| time(&at(minute))),
    };
    let person = |login: &str| Some(Account::Person(login.parse().unwrap()));
    let bot = |login: &str| Some(Account::Bot(login.parse().unwrap()));
    let word = |number: u64, by: Option<Account>, minute: u32, wrote: Wrote| Word {
        number: WordNumber::numbered(number),
        by,
        at: time(&at(minute)),
        wrote,
    };
    let review = |said: Reviewed, thread: Option<u64>| Wrote::Review {
        said,
        thread: thread.map(WordNumber::numbered),
    };

    let stands = stands(vec![answer(200, &everything())]).await;

    assert_eq!(
        stands,
        [Ok(OnPull {
            latest: COMMIT.parse().unwrap(),
            runs: Runs::All(vec![
                run("build", Open::Known(StatusState::Passed), Some(1)),
                run("lint", Open::Known(StatusState::Failed), Some(2)),
                run("test", Open::Known(StatusState::Pending), None),
                run("old", Open::Unknown("stale".into()), Some(2)),
                run("again", Open::Known(StatusState::Pending), None),
                run("deploy", Open::Known(StatusState::Failed), Some(3)),
                run("preview", Open::Known(StatusState::Pending), None),
            ]),
            conflict: Conflict::No,
            words: vec![
                word(
                    9_007_199_254_740_993,
                    person("ada"),
                    4,
                    review(Reviewed::ChangesAsked, None)
                ),
                word(12, person("ada"), 5, review(Reviewed::Words, Some(70))),
                word(
                    13,
                    bot("reviewer[bot]"),
                    6,
                    review(Reviewed::Approved, None)
                ),
                word(
                    14,
                    bot("reviewer[bot]"),
                    7,
                    review(Reviewed::TakenBack, None)
                ),
                word(30, bot("firstorder[bot]"), 9, Wrote::Comment),
                word(31, None, 9, Wrote::Comment),
                word(32, None, 9, Wrote::Comment),
            ],
        })]
    );
}

/// What GitHub says that it does not know is no conflict and no run, and more runs than one answer lists are too many.
///
/// Scenario: GitHub answers that a pull conflicts, that it does not know yet, and a word that the program does not know; that no run is reported; and that its list of the runs goes on.
///
/// Expected behavior:
/// - the first conflicts, and of the next two it is not known;
/// - where no run is reported there is none, and where the list goes on there are too many, though it holds seven.
#[tokio::test]
async fn what_github_does_not_know_of_a_pull_is_not_known() {
    let set = |at: &str, value: Value| answer(200, &with(everything(), &of_the_pull(at), value));
    let goes_on = "/statusCheckRollup/contexts/pageInfo/hasNextPage";

    let stands = stands(vec![
        set("/mergeable", json!("CONFLICTING")),
        set("/mergeable", json!("UNKNOWN")),
        set("/mergeable", json!("LATER")),
        set("/statusCheckRollup", Value::Null),
        set(goes_on, json!(true)),
    ])
    .await;

    let on: Vec<OnPull> = stands.into_iter().map(Result::unwrap).collect();
    let conflicts: Vec<Conflict> = on[..3].iter().map(|on| on.conflict).collect();
    assert_eq!(
        conflicts,
        [Conflict::Yes, Conflict::NotKnown, Conflict::NotKnown]
    );
    assert_eq!(on[3].runs, Runs::All(Vec::new()));
    assert_eq!(on[4].runs, Runs::TooMany);
}

/// An answer that holds less than was asked, or something else, cannot be read, and is never a pull on which nothing stands.
///
/// Scenario: GitHub answers the pull on which something of every sort stands with each field that it holds left out, one at a time, however deep it stands; with nothing in the place of a run, a review and a comment; with a commit, a review's number, a review's state and a sort of run of another form; with the runs of another commit; with a submitted review that says no time; with no data at all; and with a body that is one text. Then it answers as GitHub does of a repository that is not there, and of a pull that is not there.
///
/// Expected behavior:
/// - each is unreadable, but the last two, of which the pull is missing.
#[tokio::test]
async fn an_answer_that_holds_less_than_was_asked_is_unreadable() {
    let whole = everything();
    let pull = of_the_pull("");
    let left_out = fields(whole.pointer(&pull).unwrap(), &pull)
        .into_iter()
        .map(|at| (format!("no {at}"), without(everything(), &at)));
    let runs = "/statusCheckRollup/contexts/nodes";
    let other = [
        (format!("{runs}/2"), Value::Null),
        ("/reviews/nodes/2".to_owned(), Value::Null),
        ("/comments/nodes/2".to_owned(), Value::Null),
        ("/headRefOid".to_owned(), json!("main")),
        ("/reviews/nodes/0/fullDatabaseId".to_owned(), json!("one")),
        ("/reviews/nodes/0/state".to_owned(), json!("LATER")),
        ("/reviews/nodes/0/submittedAt".to_owned(), Value::Null),
        (format!("{runs}/0/__typename"), json!("Later")),
        ("/statusCheckRollup/commit/oid".to_owned(), json!(NEXT)),
    ]
    .map(|(at, value)| {
        let case = format!("{at} is {value}");
        (case, with(everything(), &of_the_pull(&at), value))
    });
    let nothing = [
        ("nothing".to_owned(), json!({})),
        ("no data".to_owned(), json!({"data": null})),
        ("no repository's field".to_owned(), json!({"data": {}})),
        (
            "no pull's field".to_owned(),
            json!({"data": {"repository": {}}}),
        ),
        ("a text".to_owned(), json!("made up")),
    ];
    let (mut cases, mut answers) = (Vec::new(), Vec::new());
    for (case, body) in left_out.into_iter().chain(other).chain(nothing) {
        cases.push(case);
        answers.push(answer(200, &body));
    }
    let asked = cases.len();
    assert!(asked > 50, "{asked} cases");
    answers.push(answer(200, &no_repository()));
    answers.push(answer(200, &no_pull()));

    let stands = stands(answers).await;

    for (case, stands) in cases.iter().zip(&stands) {
        assert_eq!(stands, &Err(ForgeFailure::Unreadable), "{case}");
    }
    assert_eq!(
        stands[asked..],
        [Err(ForgeFailure::Missing), Err(ForgeFailure::Missing)]
    );
}

/// What GitHub says went wrong is a failure, though it says so with the status of a success and whatever it gives beside it: a limit where a header or a message names one, and else an answer that the program cannot read.
///
/// Scenario: GitHub answers 200 with errors: that its limit is reached, with no question remaining and the reset `1797869381`; that its secondary limit is, with `retry-after: 30` and a date, and with a date alone; that the query took too much, with the whole pull beside it; and that it holds no such repository, in its own words. Then it answers 401, 403 with the message of its secondary limit and a date, and 502.
///
/// Expected behavior:
/// - the first is limited until the reset, the second until 30 s after the date, and the third until a minute after it;
/// - the fourth is unreadable, and the fifth is missing;
/// - the last three are refused, limited until a minute after the date, and unreachable.
#[tokio::test]
async fn what_github_says_went_wrong_is_a_failure_whatever_it_gives_beside_it() {
    let date = "Mon, 21 Dec 2026 15:09:42 GMT";
    let limited = |after: &str| Err(ForgeFailure::Limited { until: time(after) });
    let wrong = |message: &str| {
        let errors = json!([{"message": "planted"}, {"message": message}]);
        answer(200, &json!({"data": null, "errors": errors}))
    };
    let secondary = "You have exceeded a secondary rate limit.";
    let mut partly = everything();
    partly["errors"] = json!([{"message": "Resource limits for this query exceeded."}]);

    let stands = stands(vec![
        wrong("API limit reached.")
            .insert_header("x-ratelimit-remaining", "0")
            .insert_header("x-ratelimit-reset", "1797869381"),
        wrong(secondary)
            .insert_header("date", date)
            .insert_header("retry-after", "30"),
        wrong(secondary).insert_header("date", date),
        answer(200, &partly),
        answer(200, &no_repository()),
        answer(401, &json!({"message": "Bad credentials"})),
        answer(403, &json!({"message": secondary})).insert_header("date", date),
        answer(502, &json!({"message": "planted"})),
    ])
    .await;

    assert_eq!(
        stands,
        [
            limited("2026-12-21T16:09:41Z"),
            limited("2026-12-21T15:10:12Z"),
            limited("2026-12-21T15:10:42Z"),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Refused),
            limited("2026-12-21T15:10:42Z"),
            Err(ForgeFailure::Unreachable),
        ]
    );
}

/// What GitHub does not hold, or does not show, is missing, which is no failure of GitHub's own: only where nothing of the pull is there, each error says so, and none says a limit.
///
/// Scenario: GitHub answers of a pull that is not there, as it does; with the error's type `FORBIDDEN` in place of `NOT_FOUND`; with no type, and with a type that the program does not know; with an error of no type beside the first; with no data; with the whole pull beside the error; and with no question remaining and the reset `1797869381`. Then it says its secondary limit, beside a pull whose reviews are null.
///
/// Expected behavior:
/// - the first two are missing;
/// - the next five are unreadable;
/// - the last two are limited, until the reset and until a minute after the date.
#[tokio::test]
async fn what_github_does_not_hold_or_show_is_missing_and_no_failure_of_its_own() {
    let typed = |kind: &str| with(no_pull(), "/errors/0/type", json!(kind));
    let mut two = no_pull();
    let errors = two["errors"].as_array_mut().unwrap();
    errors.push(json!({"message": "Something went wrong."}));
    let mut whole = everything();
    whole["errors"] = no_pull()["errors"].clone();
    let mut part = with(everything(), &of_the_pull("/reviews"), Value::Null);
    part["errors"] = json!([{"message": "You have exceeded a secondary rate limit."}]);
    let limited = |until: &str| Err(ForgeFailure::Limited { until: time(until) });

    let stands = stands(vec![
        answer(200, &no_pull()),
        answer(200, &typed("FORBIDDEN")),
        answer(200, &without(no_pull(), "/errors/0/type")),
        answer(200, &typed("LATER")),
        answer(200, &two),
        answer(200, &with(no_pull(), "/data", Value::Null)),
        answer(200, &whole),
        answer(200, &no_pull())
            .insert_header("x-ratelimit-remaining", "0")
            .insert_header("x-ratelimit-reset", "1797869381"),
        answer(200, &part).insert_header("date", "Mon, 21 Dec 2026 15:09:42 GMT"),
    ])
    .await;

    assert_eq!(
        stands,
        [
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Missing),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Unreadable),
            Err(ForgeFailure::Unreadable),
            limited("2026-12-21T16:09:41Z"),
            limited("2026-12-21T15:10:42Z"),
        ]
    );
}
