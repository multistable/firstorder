// SPDX-License-Identifier: Apache-2.0
//! The exchanges that say nothing of whose an installation is, each told as what whoever asked can do next.

use firstorder_landing_infrastructure::{ADDRESS, AppClient, ClientSecret, GitHubExchange, SITE};
use jiff::Timestamp;
use landing_ports::{Failed, Unowned};
use outward::{Does, TestServer};
use serde_json::{Value, json};

use super::{
    ORGANISATION, PERSON, SECRET, THE_API, THE_SITE, TOKEN, given, installed_on, list, membership,
    of_answers, organisations, persons, replies, says,
};

/// An answer that the program cannot read, of a forge that has taken the code, or may have.
const UNREADABLE: Unowned = Unowned::Spent(Failed::Unreadable);

/// A code that the forge takes no more is told from a setting of the app's that it does not take, though the forge answers both with a success: the first ends with the code, and the second is for whoever runs the program to mend.
///
/// Scenario: a code is exchanged, and GitHub answers each time with a success: with each of the four errors that it documents; with one of them beside a token; with an error that the program does not know; with neither a token nor an error; and with a token that is empty, and one that holds a line's end.
///
/// Expected behavior:
/// - `bad_verification_code` says that the code is lost, beside a token too;
/// - `incorrect_client_credentials` and `redirect_uri_mismatch` say that the app is misconfigured;
/// - `unverified_user_email` says that the person's address is unverified;
/// - each of the rest is an answer that the program cannot read, by which the code may be spent;
/// - each was one question.
#[tokio::test]
async fn a_spent_code_is_told_from_a_wrong_client() {
    let error = |error: &str| json!({"error": error, "error_description": "planted"});
    for (case, body, expected) in [
        ("spent", error("bad_verification_code"), Unowned::Lost),
        (
            "a wrong client",
            error("incorrect_client_credentials"),
            Unowned::Misconfigured,
        ),
        (
            "a wrong address",
            error("redirect_uri_mismatch"),
            Unowned::Misconfigured,
        ),
        (
            "an unverified address",
            error("unverified_user_email"),
            Unowned::Unverified,
        ),
        (
            "beside a token",
            json!({"error": "bad_verification_code", "access_token": TOKEN}),
            Unowned::Lost,
        ),
        ("an unknown error", error("planted"), UNREADABLE),
        ("nothing", json!({}), UNREADABLE),
        ("an empty token", json!({"access_token": ""}), UNREADABLE),
        (
            "a line's end",
            json!({"access_token": "made\nup"}),
            UNREADABLE,
        ),
    ] {
        let does = [body, list(&[installed_on(&persons(PERSON))])];

        let (whose, questions) = of_answers(does.iter().map(says).collect()).await;

        assert_eq!(whose, Err(expected), "{case}");
        assert_eq!(questions, 1, "{case}");
    }
}

/// Each answer of the forge that says nothing of whose the account is, to whichever question, is its failure, and never that it is not theirs; nothing is asked after it; and it is told with whether the code is spent, which it is from the person's token on.
///
/// Scenario: a code is exchanged for an installation on a person's account, and then for one on an organisation's; and GitHub answers each question in its turn with 401; 403 with a date and `retry-after: 30`; 429 with a date; 503; 302 to another address; and a success that is no JSON. Each question but that of the membership it answers with 403 and with 404 too.
///
/// Expected behavior:
/// - 403 with `retry-after` is a limit until 30 seconds after the date, 429 one until a minute after it, and 503 a forge that did not answer;
/// - 401 and 404 to the question of the token say that the app is misconfigured, and to a later one a refusal, and an answer that the program cannot read;
/// - each of the rest is an answer that the program cannot read;
/// - of the question of the token, each that is no success left the code as it was; each other answer, and each to a later question, spent it;
/// - the question that failed was the last.
#[tokio::test]
async fn each_answer_that_says_nothing_of_the_account_is_its_failure() {
    let date = "date: Thu, 31 Dec 2026 12:00:01 GMT\r\n";
    let retried = format!("{date}retry-after: 30\r\n");
    let limited = |seconds: i64| {
        let until = Timestamp::from_second(1_798_718_401 + seconds).unwrap();
        Failed::Limited {
            until: until.into(),
        }
    };
    let elsewhere = "location: http://127.0.0.2/elsewhere\r\n";
    let message = json!({"message": "planted"}).to_string();
    let (away, unread) = (Failed::Unreachable, Failed::Unreadable);
    let planted = [
        ("401 Unauthorized", "", message.as_str(), Failed::Refused),
        ("403 Forbidden", &retried, &message, limited(30)),
        ("429 Too Many Requests", date, &message, limited(60)),
        ("503 Service Unavailable", "", &message, away),
        ("302 Found", elsewhere, &message, unread),
        ("200 OK", "", "made up", unread),
        ("403 Forbidden", "", &message, unread),
        ("404 Not Found", "", &message, unread),
    ];

    for (account, whose) in [
        (persons(PERSON), persons(PERSON)),
        (organisations(), membership("active", "admin", ORGANISATION)),
    ] {
        let of_a_membership = account == organisations();
        let good = [given(), list(&[installed_on(&account)]), whose];
        for place in 0..good.len() {
            // What these two say of a membership is no failure, and is held by `owners`.
            let asked = if of_a_membership && place == 2 {
                &planted[..6]
            } else {
                &planted[..]
            };
            for (status, headers, body, failed) in asked {
                let mut does: Vec<Does> = good.iter().map(says).collect();
                does[place] = replies(status, headers, body);
                let expected = match (place, *status) {
                    (0, "401 Unauthorized" | "404 Not Found") => Unowned::Misconfigured,
                    (0, "200 OK") | (1.., _) => Unowned::Spent(*failed),
                    (0, _) => Unowned::Failed(*failed),
                };

                let (whose, questions) = of_answers(does).await;

                assert_eq!(whose, Err(expected), "{account}, {place}, {status}");
                assert_eq!(questions, place + 1, "{account}, {place}, {status}");
            }
        }
    }
}

/// A code that was never sent, since GitHub took no connection, is as good as it was, so that the same may be asked again.
///
/// Scenario: a code is exchanged at a GitHub that takes no connection.
///
/// Expected behavior:
/// - GitHub did not answer, and the code is not spent;
/// - it heard no question.
#[tokio::test]
async fn a_code_that_no_connection_took_is_not_spent() {
    let (whose, questions) = of_answers(Vec::new()).await;

    assert_eq!(whose, Err(Unowned::Failed(Failed::Unreachable)));
    assert_eq!(questions, 0);
}

/// A code whose connection broke may have been taken, so that it is spent; and so is one that GitHub gave the person's token for, though it takes no connection after that.
///
/// Scenario: a code is exchanged at a GitHub that hears the question and ends the connection with no word, and at one that ends it within its answer, each of which would answer a second question well; and at one that gives the token, and then takes no connection.
///
/// Expected behavior:
/// - each did not answer, and the code is spent;
/// - each heard one question.
#[tokio::test]
async fn a_code_whose_connection_broke_is_spent() {
    let well = says(&given());
    let cut = b"HTTP/1.1 200 OK\r\ncontent-length: 1000\r\n\r\n{\"access_token\":";
    for (case, does) in [
        ("no word", vec![Does::Answers(Vec::new()), well.clone()]),
        ("a part", vec![Does::Answers(cut.into()), well.clone()]),
        ("the token", vec![well]),
    ] {
        let (whose, questions) = of_answers(does).await;

        assert_eq!(whose, Err(Unowned::Spent(Failed::Unreachable)), "{case}");
        assert_eq!(questions, 1, "{case}");
    }
}

/// An installation or a list that lacks what the program reads of it, or says it in no form that it knows, is a failure, and no name that the forge could not have is asked about.
///
/// Scenario: a code is exchanged for an installation on an organisation's account, whose place in the list has no word of the repositories that it covers; an unknown word of them; no name of its account; a name that would lead the next question to another path; or whose list has no count.
///
/// Expected behavior:
/// - each is an answer that the program cannot read;
/// - GitHub was asked for the token and for the list, and for no membership.
#[tokio::test]
async fn an_installation_that_does_not_read_is_a_failure() {
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut listed = list(&[installed_on(&organisations())]);
        change(&mut listed);
        listed
    };
    let without = |at: &str, field: &str| {
        changed(&|listed| {
            let held = listed.pointer_mut(at).unwrap();
            held.as_object_mut().unwrap().remove(field);
        })
    };
    let first = "/installations/0";
    let account = "/installations/0/account";
    for (case, listed) in [
        ("no word", without(first, "repository_selection")),
        (
            "an unknown word",
            changed(&|listed| {
                listed["installations"][0]["repository_selection"] = json!("planted");
            }),
        ),
        ("no name", without(account, "login")),
        (
            "another path",
            changed(&|listed| {
                listed["installations"][0]["account"]["login"] = json!("octo-org/../../other");
            }),
        ),
        ("no count", without("", "total_count")),
    ] {
        let owner = membership("active", "admin", ORGANISATION);
        let does = [given(), listed, owner];

        let (whose, questions) = of_answers(does.iter().map(says).collect()).await;

        assert_eq!(whose, Err(UNREADABLE), "{case}");
        assert_eq!(questions, 2, "{case}");
    }
}

/// No code is exchanged at an address where it, the client secret or a token could be read on the way.
///
/// Scenario: an exchange is made with a name asked in the clear in place of GitHub's site, and then in place of its REST API; then with the addresses of the tests' own stand-in, and with GitHub's own.
///
/// Expected behavior:
/// - each of the first two is refused, and the refusal says which addresses may be asked;
/// - the others make one.
#[tokio::test]
async fn a_code_is_exchanged_at_no_address_where_it_could_be_read_on_the_way() {
    let made_at = |site: &str, address: &str| {
        let (_server, outward) = TestServer::start(vec![], None).unwrap();
        let client = AppClient::read("made-up-client-id").unwrap();
        let secret = ClientSecret::read(SECRET).unwrap();
        let refused = GitHubExchange::new(outward, site, address, client, secret).err();
        refused.map(|unbuilt| unbuilt.to_string())
    };
    let refusal = "GitHub's client could not be made: its address is none of https, nor of http at a loopback address, written as an address, or it names a user";

    let clear = "http://forge.example";
    assert_eq!(made_at(clear, THE_API).as_deref(), Some(refusal));
    assert_eq!(made_at(THE_SITE, clear).as_deref(), Some(refusal));
    assert_eq!(made_at(THE_SITE, THE_API), None);
    assert_eq!(made_at(SITE, ADDRESS), None);
}
