// SPDX-License-Identifier: Apache-2.0
//! Whose an account is, by each answer that GitHub gives of it.

use jiff::Timestamp;
use landing_domain::Covers;
use landing_ports::{Failed, Owned, Unowned};
use outward::Does;
use serde_json::{Value, json};

use super::{
    INSTALLATION, ORGANISATION, PERSON, given, installed_on, list, membership, of_answers,
    organisations, owned_by_the_organisation, owned_by_the_person, persons, replies, says,
};

/// Returns what comes of an exchange for the installation on `account`, of whose owner GitHub answers `whose`, and how many questions it was.
async fn on(account: &Value, whose: Does) -> (Result<Owned, Unowned>, usize) {
    let listed = list(&[installed_on(account)]);
    of_answers(vec![says(&given()), says(&listed), whose]).await
}

/// An organisation's installation is theirs who own the organisation at the forge, by a membership of it that stands, and nobody else's whom the forge lists it for.
///
/// Scenario: a code is exchanged for an installation on the account of the organisation 42, which GitHub lists for the person; and GitHub says in turn that they are an active admin of it; an active member; an active manager of its bills; an admin who was invited; an admin in a state that the program does not know; an active admin of the organisation 43; and that it knows no membership of theirs.
///
/// Expected behavior:
/// - the first owns it, and is told the account, with its number, its name and its sort, and that the installation covers the repositories that were chosen;
/// - to each of the others it is not theirs;
/// - each was three questions.
#[tokio::test]
async fn an_active_owner_alone_owns_an_organisations_installation() {
    let not_found = json!({"message": "planted"}).to_string();
    let member = |state, role, organisation| says(&membership(state, role, organisation));
    for (case, answer, expected) in [
        (
            "an owner",
            member("active", "admin", ORGANISATION),
            Ok(owned_by_the_organisation()),
        ),
        (
            "a member",
            member("active", "member", ORGANISATION),
            Err(Unowned::NotTheirs),
        ),
        (
            "a manager of bills",
            member("active", "billing_manager", ORGANISATION),
            Err(Unowned::NotTheirs),
        ),
        (
            "an invited owner",
            member("pending", "admin", ORGANISATION),
            Err(Unowned::NotTheirs),
        ),
        (
            "an owner in no known state",
            member("planted", "admin", ORGANISATION),
            Err(Unowned::NotTheirs),
        ),
        (
            "an owner of another organisation",
            member("active", "admin", 43),
            Err(Unowned::NotTheirs),
        ),
        (
            "a stranger",
            replies("404 Not Found", "", &not_found),
            Err(Unowned::NotTheirs),
        ),
    ] {
        let (whose, questions) = on(&organisations(), answer).await;

        assert_eq!(whose, expected, "{case}");
        assert_eq!(questions, 3, "{case}");
    }
}

/// An organisation that does not let the app read its members is told as that, and never as one that is not theirs, since the forge said nothing of the person; and a limit that the forge says by the same status is told as a limit.
///
/// Scenario: a code is exchanged for an installation on an organisation's account, and GitHub answers the question of the person's membership with 403; with 403, a date and `retry-after: 30`; and with 403, a date and a message that names its rate limit.
///
/// Expected behavior:
/// - the first says that the members are not read;
/// - the second is a limit until 30 seconds after the date, and the third one until a minute after it.
#[tokio::test]
async fn an_organisation_whose_members_the_app_may_not_read_is_told_as_that() {
    let date = "date: Thu, 31 Dec 2026 12:00:01 GMT\r\n";
    let until = |seconds: i64| {
        let until = Timestamp::from_second(1_798_718_401 + seconds).unwrap();
        Unowned::Failed(Failed::Limited {
            until: until.into(),
        })
    };
    for (case, headers, message, expected) in [
        ("blocked", String::new(), "planted", Unowned::MembersUnread),
        (
            "retry-after",
            format!("{date}retry-after: 30\r\n"),
            "planted",
            until(30),
        ),
        (
            "a limit's message",
            date.to_owned(),
            "You have exceeded a secondary rate limit.",
            until(60),
        ),
    ] {
        let body = json!({"message": message}).to_string();
        let answer = replies("403 Forbidden", &headers, &body);

        let (whose, _) = on(&organisations(), answer).await;

        assert_eq!(whose, Err(expected), "{case}");
    }
}

/// A person's installation is theirs whose own account it is on, and nobody else's whom the forge lists it for, such as one who was let into a repository there.
///
/// Scenario: a code is exchanged for an installation that covers every repository of a person's account, which GitHub lists for whoever brought the code back; and GitHub says in turn that they are that person, and another.
///
/// Expected behavior:
/// - it is that person's, with the account's number, its name and its sort, and it covers every repository of theirs;
/// - to the other it is not theirs;
/// - each was three questions.
#[tokio::test]
async fn a_persons_installation_is_theirs_alone() {
    let mut all = installed_on(&persons(PERSON));
    all["repository_selection"] = json!("all");
    let every = Owned {
        covers: Covers::All,
        ..owned_by_the_person()
    };
    for (person, expected) in [(PERSON, Ok(every)), (12, Err(Unowned::NotTheirs))] {
        let does = [given(), list(&[all.clone()]), persons(person)];

        let (whose, questions) = of_answers(does.iter().map(says).collect()).await;

        assert_eq!(whose, expected, "the person {person}");
        assert_eq!(questions, 3, "the person {person}");
    }
}

/// An installation that the forge does not list for the person is not theirs, whatever else they own there, and nothing is asked about it.
///
/// Scenario: a code is exchanged for the installation 7, and GitHub lists for the person the installations 6 and 70, on their own account and on the organisation's, and no other; and GitHub would say, if it was asked, that the person is the one whose account that is.
///
/// Expected behavior:
/// - the installation is not listed;
/// - GitHub was asked for the token and for the list, and for no account.
#[tokio::test]
async fn an_installation_that_is_not_in_their_list_is_not_theirs() {
    let numbered = |number: u64, account: &Value| {
        let mut other = installed_on(account);
        other["id"] = json!(number);
        other
    };
    let others = [
        numbered(INSTALLATION - 1, &persons(PERSON)),
        numbered(INSTALLATION * 10, &organisations()),
    ];
    let does = [given(), list(&others), persons(PERSON)];

    let (whose, questions) = of_answers(does.iter().map(says).collect()).await;

    assert_eq!(whose, Err(Unowned::NotListed));
    assert_eq!(questions, 2);
}

/// An account that is neither a person's nor an organisation's is nobody's that the forge could be asked about, and is never taken for theirs.
///
/// Scenario: a code is exchanged for an installation on an enterprise, which has no login and no type; on an account of a type that the program does not know; and on no account.
///
/// Expected behavior:
/// - none is theirs;
/// - GitHub was asked for the token and for the list, and for no account.
#[tokio::test]
async fn an_account_of_no_known_sort_is_nobodys() {
    let enterprise = json!({"id": PERSON, "slug": "octo-enterprise", "name": "Octo"});
    let planted = json!({"id": PERSON, "login": "ada", "type": "Planted"});
    for account in [enterprise, planted, Value::Null] {
        let (whose, questions) = on(&account, says(&persons(PERSON))).await;

        assert_eq!(whose, Err(Unowned::NotTheirs), "{account}");
        assert_eq!(questions, 2, "{account}");
    }
}
