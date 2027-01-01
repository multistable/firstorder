// SPDX-License-Identifier: Apache-2.0
//! What each event that the forge sends says, against law 19 of `docs/spec/landing.md`.

use firstorder_landing_infrastructure::deliveries::said;
use landing_domain::{
    EnvironmentName, InstallationAct, InstallationId, PullAct, PushAct, PushedTo, ReviewAct, Said,
    ThreadAct,
};
use serde_json::{Value, json};
use wire::Open;
use wire::landing::{Account, StatusState};

use super::bodies::{
    COMMIT, OTHER, REPOSITORY, body, commit, event, pull, read_events, sender, with,
};

/// Returns what the delivery of the event `name` whose body is `body` says.
fn read(name: &str, body: &Value) -> Said {
    said(&event(name), body.to_string().as_bytes())
        .unwrap_or_else(|refused| panic!("{name}: {refused} {body}"))
}

/// What was done to a pull is said with the pull and its latest commit.
///
/// Scenario: a body of a pull's event is read with each action that the program reads, and with the action `closed` once where the forge says that the pull merged and once where it says that it did not. Then an edit whose changes hold the pull's title alone.
///
/// Expected behavior:
/// - each says the pull, the commit of its head and not of its base, and what was done: opened, updated, merged or closed;
/// - the last says that the pull was updated.
#[test]
fn a_pulls_event_says_what_was_done_to_it_at_its_latest_commit() {
    for (action, merged, act) in [
        ("opened", false, PullAct::Opened),
        ("reopened", false, PullAct::Opened),
        ("synchronize", false, PullAct::Updated),
        ("edited", false, PullAct::Updated),
        ("converted_to_draft", false, PullAct::Updated),
        ("ready_for_review", false, PullAct::Updated),
        ("enqueued", false, PullAct::Updated),
        ("dequeued", false, PullAct::Updated),
        ("closed", true, PullAct::Merged),
        ("closed", false, PullAct::Closed),
    ] {
        let body = with(
            "pull_request",
            &[
                ("action", json!(action)),
                ("pull_request.merged", json!(merged)),
            ],
        );

        assert_eq!(
            read("pull_request", &body),
            Said::Pull {
                pull: pull(),
                latest: Some(commit(COMMIT)),
                act
            },
            "{action}, merged: {merged}"
        );
    }
    let mut titled = with("pull_request", &[("action", json!("edited"))]);
    titled["changes"] = json!({"title": {"from": "An invented title"}});
    assert_eq!(
        read("pull_request", &titled),
        Said::Pull {
            pull: pull(),
            latest: Some(commit(COMMIT)),
            act: PullAct::Updated
        }
    );
}

/// What was done to a review, a comment or a thread is said with the pull and the account that the forge names as who did it.
///
/// Scenario: a body of each of the four events of what is said on a pull is read with each action that the program reads, sent by one account, where the review and the comment are another's. Then a review of words alone, which the forge calls `commented`; one that a bot takes back; and one whose sender is `ghost`, the forge's placeholder account.
///
/// Expected behavior:
/// - each says the pull, the sender and never the other account, and what was done;
/// - the review of words alone is said as any other that was given;
/// - the bot is said as a bot, and the placeholder as the account that the forge names.
#[test]
fn what_is_said_on_a_pull_names_the_account_that_did_it() {
    let review = |act| Said::Review {
        pull: pull(),
        by: Some(sender()),
        act,
    };
    let comment = || Said::Comment {
        pull: pull(),
        by: Some(sender()),
    };
    let thread = |act| Said::Thread {
        pull: pull(),
        by: Some(sender()),
        act,
    };
    let in_a_thread = "pull_request_review_comment";
    let of_a_thread = "pull_request_review_thread";

    for (name, action, expected) in [
        ("pull_request_review", "submitted", review(ReviewAct::Given)),
        ("pull_request_review", "edited", review(ReviewAct::Given)),
        (
            "pull_request_review",
            "dismissed",
            review(ReviewAct::TakenBack),
        ),
        ("issue_comment", "created", comment()),
        ("issue_comment", "edited", comment()),
        (in_a_thread, "created", thread(ThreadAct::Commented)),
        (in_a_thread, "edited", thread(ThreadAct::Commented)),
        (in_a_thread, "deleted", thread(ThreadAct::Commented)),
        (of_a_thread, "resolved", thread(ThreadAct::Resolved)),
        (of_a_thread, "unresolved", thread(ThreadAct::Reopened)),
    ] {
        let body = with(name, &[("action", json!(action))]);

        assert_eq!(read(name, &body), expected, "{name}, {action}");
    }
    for (changed, by, act) in [
        (
            vec![("review.state", json!("commented"))],
            sender(),
            ReviewAct::Given,
        ),
        (
            vec![
                ("action", json!("dismissed")),
                ("sender.login", json!("invented-bot")),
                ("sender.type", json!("Bot")),
            ],
            Account::Bot("invented-bot".parse().unwrap()),
            ReviewAct::TakenBack,
        ),
        (
            vec![("sender.login", json!("ghost"))],
            Account::Person("ghost".parse().unwrap()),
            ReviewAct::Given,
        ),
    ] {
        let (pull, by) = (pull(), Some(by));

        assert_eq!(
            read(
                "pull_request_review",
                &with("pull_request_review", &changed)
            ),
            Said::Review { pull, by, act },
            "{changed:?}"
        );
    }
}

/// A run of a named status is said with its commit, its name and its state in landing's words.
///
/// Scenario: a check that has not ended is read in each status that the forge gives one, made or ended by its action and with a result that is null; one that has ended, with each result; and a commit's status in each of its states. Then a check with the result `stale`, and each of the two with a word that nobody knows.
///
/// Expected behavior:
/// - each says the repository, the commit and the name, and the state pending, passed, skipped, cancelled or failed;
/// - each of the last three says a state that is kept as it came.
#[test]
fn a_status_or_a_check_says_the_state_of_a_run_on_its_commit() {
    let said = |name: &str, state| Said::Status {
        repository: REPOSITORY.parse().unwrap(),
        commit: commit(COMMIT),
        name: name.parse().unwrap(),
        state,
    };

    for word in ["queued", "in_progress", "waiting", "requested", "pending"] {
        for action in ["created", "completed"] {
            let body = with(
                "check_run",
                &[
                    ("action", json!(action)),
                    ("check_run.status", json!(word)),
                    ("check_run.conclusion", Value::Null),
                ],
            );

            assert_eq!(
                read("check_run", &body),
                said("invented / check", Open::Known(StatusState::Pending)),
                "{word}, {action}"
            );
        }
    }
    for (word, state) in [
        ("success", Open::Known(StatusState::Passed)),
        ("neutral", Open::Known(StatusState::Passed)),
        ("skipped", Open::Known(StatusState::Skipped)),
        ("cancelled", Open::Known(StatusState::Cancelled)),
        ("failure", Open::Known(StatusState::Failed)),
        ("timed_out", Open::Known(StatusState::Failed)),
        ("action_required", Open::Known(StatusState::Failed)),
        ("stale", Open::Unknown(json!("stale"))),
        ("invented", Open::Unknown(json!("invented"))),
    ] {
        for action in ["created", "completed"] {
            let body = with(
                "check_run",
                &[
                    ("action", json!(action)),
                    ("check_run.conclusion", json!(word)),
                ],
            );

            assert_eq!(
                read("check_run", &body),
                said("invented / check", state.clone()),
                "{word}, {action}"
            );
        }
    }
    for (word, state) in [
        ("pending", Open::Known(StatusState::Pending)),
        ("success", Open::Known(StatusState::Passed)),
        ("failure", Open::Known(StatusState::Failed)),
        ("error", Open::Known(StatusState::Failed)),
        ("invented", Open::Unknown(json!("invented"))),
    ] {
        let body = with("status", &[("state", json!(word))]);

        assert_eq!(
            read("status", &body),
            said("invented / status", state),
            "{word}"
        );
    }
}

/// A push says what it was to, what it did to it, and the account that pushed.
///
/// Scenario: a push moves a branch whose name holds a `/`; one makes that branch, and one removes it, the forge writing forty zeros for the commit that there is not; one makes a tag whose name ends as the branch's does, sent by a bot; and one makes an annotated tag, whose own id the forge gives where it gives a branch's commit, with the commit that it is of beside it. The body names a pusher beside the sender.
///
/// Expected behavior:
/// - the first says the commit that the branch left and the one that it came to, the second the one that it stands at, and the third the one that it stood at;
/// - each tag is said by its whole name, as no branch, and the annotated one with its own id and not its commit's;
/// - each says the sender, and never the pusher.
#[test]
fn a_push_says_its_branch_its_ends_and_the_account_that_pushed() {
    let none = json!("0".repeat(40));
    let branch = || PushedTo::Branch("invented/branch".parse().unwrap());
    let tag = "refs/tags/invented/branch";
    let bot = Account::Bot("invented-bot".parse().unwrap());
    let annotated = "3".repeat(40);

    for (changed, to, act, by) in [
        (
            vec![],
            branch(),
            PushAct::Moved {
                from: commit(OTHER),
                to: commit(COMMIT),
            },
            sender(),
        ),
        (
            vec![("before", none.clone())],
            branch(),
            PushAct::Made { at: commit(COMMIT) },
            sender(),
        ),
        (
            vec![("after", none.clone())],
            branch(),
            PushAct::Removed {
                from: commit(OTHER),
            },
            sender(),
        ),
        (
            vec![
                ("ref", json!(tag)),
                ("before", none.clone()),
                ("sender.login", json!("invented-bot")),
                ("sender.type", json!("Bot")),
            ],
            PushedTo::Elsewhere(tag.to_owned()),
            PushAct::Made { at: commit(COMMIT) },
            bot,
        ),
        (
            vec![
                ("ref", json!(tag)),
                ("before", none),
                ("after", json!(annotated)),
            ],
            PushedTo::Elsewhere(tag.to_owned()),
            PushAct::Made {
                at: commit(&annotated),
            },
            sender(),
        ),
    ] {
        assert_eq!(
            read("push", &with("push", &changed)),
            Said::Push {
                repository: REPOSITORY.parse().unwrap(),
                to,
                act,
                by: Some(by)
            },
            "{changed:?}"
        );
    }
}

/// A deployment says its environment, its commit and its state.
///
/// Scenario: a deployment's status is read in each state that the forge gives one.
///
/// Expected behavior:
/// - each says the repository, the environment by its name as it is written, the commit, and the state pending, passed or failed;
/// - `inactive` is a state that is kept as it came.
#[test]
fn a_deployment_says_its_environment_its_commit_and_its_state() {
    for (word, state) in [
        ("pending", Open::Known(StatusState::Pending)),
        ("queued", Open::Known(StatusState::Pending)),
        ("in_progress", Open::Known(StatusState::Pending)),
        ("success", Open::Known(StatusState::Passed)),
        ("failure", Open::Known(StatusState::Failed)),
        ("error", Open::Known(StatusState::Failed)),
        ("inactive", Open::Unknown(json!("inactive"))),
    ] {
        let body = with(
            "deployment_status",
            &[("deployment_status.state", json!(word))],
        );

        assert_eq!(
            read("deployment_status", &body),
            Said::Deployment {
                repository: REPOSITORY.parse().unwrap(),
                environment: EnvironmentName::read("invented environment").unwrap(),
                commit: commit(COMMIT),
                state,
            },
            "{word}"
        );
    }
}

/// An installation says its number and what was done to it.
///
/// Scenario: an installation is made, suspended, resumed and removed; then its repositories change, with two added and one removed, by each of the two actions; then with both lists empty.
///
/// Expected behavior:
/// - each says the installation's number, and not the app's, and what was done;
/// - the repositories are said by their names, in the body's order, and empty lists are a value too.
#[test]
fn an_installation_says_its_number_and_what_was_done_to_it() {
    let said = |act| Said::Installation {
        installation: InstallationId::numbered(43),
        act,
    };

    for (action, act) in [
        ("created", InstallationAct::Made),
        ("suspend", InstallationAct::Suspended),
        ("unsuspend", InstallationAct::Resumed),
        ("deleted", InstallationAct::Removed),
    ] {
        let body = with("installation", &[("action", json!(action))]);

        assert_eq!(read("installation", &body), said(act), "{action}");
    }
    let name = "installation_repositories";
    for action in ["added", "removed"] {
        assert_eq!(
            read(name, &with(name, &[("action", json!(action))])),
            said(InstallationAct::Repositories {
                added: vec![
                    REPOSITORY.parse().unwrap(),
                    "invented-owner/another".parse().unwrap()
                ],
                removed: vec!["invented-owner/gone".parse().unwrap()],
            }),
            "{action}"
        );
    }
    let emptied = [
        ("action", json!("removed")),
        ("repositories_added", json!([])),
        ("repositories_removed", json!([])),
    ];
    assert_eq!(
        read(name, &with(name, &emptied)),
        said(InstallationAct::Repositories {
            added: vec![],
            removed: vec![],
        })
    );
}

/// An event, or an act, that the program does not read is a value that says so, and no failure.
///
/// Scenario: a body that holds an action alone is read under each event that has actions and that the program reads, with an invented action; under the read events with actions of the forge's that the program does not read; and under an event of the forge's that it does not read and an invented one. Each action of a read event is read again in that event's whole body. Then that invented event with no action, and with one that is a number. Then a comment on an issue, whose body names no pull and lacks every field but the action and the issue's number.
///
/// Expected behavior:
/// - each says the event's name and the action as the forge writes them;
/// - the action is none where the body has none that is a text.
#[test]
fn what_the_program_does_not_read_is_a_value_and_no_failure() {
    let unread = |name: &str, action: Option<&str>| Said::Unread {
        event: event(name),
        action: action.map(str::to_owned),
    };
    let mut cases: Vec<(&str, &str)> = read_events()
        .into_iter()
        .filter(|name| !["status", "push"].contains(name))
        .map(|name| (name, "invented"))
        .collect();
    assert_eq!(cases.len(), 9);
    cases.extend([
        ("pull_request", "labeled"),
        ("pull_request", "review_requested"),
        ("issue_comment", "deleted"),
        ("check_run", "rerequested"),
        ("installation", "new_permissions_accepted"),
        ("check_suite", "completed"),
        ("invented_event", "invented"),
    ]);

    for (name, action) in cases {
        assert_eq!(
            read(name, &json!({"action": action})),
            unread(name, Some(action)),
            "{name}, {action}"
        );
        if read_events().contains(&name) {
            assert_eq!(
                read(name, &with(name, &[("action", json!(action))])),
                unread(name, Some(action)),
                "{name}, {action}, in a whole body"
            );
        }
    }
    for body in [json!({}), json!({"action": 7})] {
        assert_eq!(
            read("invented_event", &body),
            unread("invented_event", None),
            "{body}"
        );
    }
    let on_an_issue = json!({"action": "created", "issue": {"number": 7}});
    assert_eq!(
        read("issue_comment", &on_an_issue),
        unread("issue_comment", Some("created"))
    );
}

/// A delivery that is read twice says the same.
///
/// Scenario: the body of each event that the program reads is read twice.
///
/// Expected behavior:
/// - both times it says the same, and it is read: no body of a read event says that it is unread.
#[test]
fn a_delivery_read_twice_says_the_same() {
    for name in read_events() {
        let body = body(name);
        let first = read(name, &body);

        assert_eq!(read(name, &body), first, "{name}");
        assert_ne!(
            first,
            Said::Unread {
                event: event(name),
                action: body["action"].as_str().map(str::to_owned),
            },
            "{name}"
        );
    }
}
