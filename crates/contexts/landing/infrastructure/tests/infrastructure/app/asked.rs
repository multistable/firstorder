// SPDX-License-Identifier: Apache-2.0
//! What an exchange asks GitHub, where, with what, in which order and within which bounds.

use firstorder_landing_infrastructure::{ADDRESS, SITE};
use landing_ports::{Failed, Unowned};
use outward::Does;
use serde_json::{Value, json};
use tokio::time::Instant;

use super::{
    ORGANISATION, PERSON, TOKEN, asked_of, given, installed_on, list, membership, of_answers,
    organisations, owned_by_the_organisation, owned_by_the_person, persons, replies, says, whose,
};

/// A question as the stand-in heard it. It has no `Debug`, since it may hold a secret.
struct Heard {
    /// The server that it was asked of.
    host: String,
    /// Its first line.
    line: String,
    /// Its other headers, each as it was written.
    headers: Vec<String>,
    /// Its body.
    body: String,
}

/// Returns `question`, as the stand-in heard it, in its parts.
fn parted(question: &str) -> Heard {
    let (head, body) = question.split_once("\r\n\r\n").unwrap();
    let mut lines = head.lines().map(str::to_owned);
    let line = lines.next().unwrap();
    let (hosts, headers): (Vec<String>, Vec<String>) =
        lines.partition(|header| header.starts_with("host: "));
    Heard {
        host: hosts.concat().replace("host: ", ""),
        line,
        headers,
        body: body.to_owned(),
    }
}

/// Returns the page `page` of a list of `total` installations, on accounts that are not the person's, numbered from 1,000 on, as GitHub parts a list into pages of a hundred.
fn page_of(total: u64, page: u64) -> Value {
    let before = (page - 1) * 100;
    let here = (before..total).take(100);
    let installations: Vec<Value> = here
        .map(|n| json!({"id": 1000 + n, "account": persons(5), "repository_selection": "all"}))
        .collect();
    json!({"total_count": total, "installations": installations})
}

/// An exchange asks GitHub's site for the person's token, and its REST API, by that token, for the installations of the person and for whose the account is, and asks no other address anything. It is the one test that lists each address at which the right to read an organisation's members is used.
///
/// Scenario: a code is exchanged for an installation that is the last of a list of 101, on a person's account, and then for one that is on an organisation's, and GitHub says that each is the person's who brought the code back.
///
/// Expected behavior:
/// - GitHub's own addresses are `https://github.com` and `https://api.github.com`;
/// - the code is exchanged first, at the site, by a form that holds the client id, the client secret and the code and nothing else, with no token, and asks for JSON;
/// - then the two pages of the list are asked for, a hundred installations each, and then the person, or their membership of the organisation by its name, each of the REST API, with the person's token and no body;
/// - each question is by `firstorder`, and there is no other.
#[tokio::test]
async fn the_exchange_asks_these_addresses_and_no_other() {
    assert_eq!(SITE, "https://github.com");
    assert_eq!(ADDRESS, "https://api.github.com");

    for (account, last, says_whose, expected) in [
        (
            persons(PERSON),
            "GET /user HTTP/1.1",
            persons(PERSON),
            owned_by_the_person(),
        ),
        (
            organisations(),
            "GET /user/memberships/orgs/octo-org HTTP/1.1",
            membership("active", "admin", ORGANISATION),
            owned_by_the_organisation(),
        ),
    ] {
        let mut second = page_of(101, 2);
        second["installations"] = json!([installed_on(&account)]);
        let first = page_of(101, 1);
        let does = [given(), first, second, says_whose];
        let (mut server, exchange) = asked_of(does.iter().map(says).collect());

        let whose = whose(&exchange).await;

        assert_eq!(whose, Ok(expected), "{last}");
        let heard: Vec<Heard> = server.heard().iter().map(|one| parted(one)).collect();
        let asked: Vec<(&str, &str)> = heard
            .iter()
            .map(|one| (one.host.as_str(), one.line.as_str()))
            .collect();
        let list = "GET /user/installations?per_page=100&page=";
        assert_eq!(
            asked,
            [
                ("127.0.0.1", "POST /login/oauth/access_token HTTP/1.1"),
                ("127.0.0.2", &format!("{list}1 HTTP/1.1")),
                ("127.0.0.2", &format!("{list}2 HTTP/1.1")),
                ("127.0.0.2", last),
            ]
        );
        let holds = |one: &Heard, header: &str| one.headers.iter().any(|held| held == header);
        let form = "client_id=made-up-client-id&client_secret=made-up-client-secret&code=made-up%2Fcode%2Bof%26a%3Dperson";
        assert!(heard[0].body == form, "{last}: another form was sent");
        for header in [
            "accept: application/json",
            "content-type: application/x-www-form-urlencoded",
        ] {
            assert!(holds(&heard[0], header), "{last}: {header}");
        }
        let shown = |one: &Heard| {
            let mut headers = one.headers.iter();
            headers.any(|header| header.starts_with("authorization: "))
        };
        assert!(!shown(&heard[0]), "{last}: the exchange shows a token");
        for (n, one) in heard.iter().enumerate() {
            assert!(holds(one, "user-agent: firstorder"), "{last}: {n}");
            if n > 0 {
                let bearer = format!("authorization: Bearer {TOKEN}");
                assert!(holds(one, &bearer), "{last}: {n} shows another token");
                assert!(one.body.is_empty(), "{last}: {n} has a body");
            }
        }
    }
}

/// The list is read until it ends, as its own count says, and no further than its fifth page, so that an installation past the first five hundred is one that is not listed.
///
/// Scenario: a code is exchanged for an installation that is in none of the pages that are read, of a list of none, of 100, of 101, of 500, of 501 and of 10,000; and then for one that is the last of a list of 500, on the person's account.
///
/// Expected behavior:
/// - the lists are read in one, one, two, five, five and five pages, and the installation is not listed in any;
/// - the last of 500 is found, and is the person's.
#[tokio::test]
async fn the_list_is_read_to_its_end_and_no_further_than_five_pages() {
    for (total, pages) in [(0, 1), (100, 1), (101, 2), (500, 5), (501, 5), (10_000, 5)] {
        let mut does = vec![says(&given())];
        does.extend((1..=6).map(|page| says(&page_of(total, page))));

        let (whose, questions) = of_answers(does).await;

        assert_eq!(whose, Err(Unowned::NotListed), "of {total}");
        assert_eq!(questions, 1 + pages, "of {total}");
    }

    let mut does = vec![says(&given())];
    does.extend((1..=4).map(|page| says(&page_of(500, page))));
    let mut fifth = page_of(500, 5);
    fifth["installations"][99] = installed_on(&persons(PERSON));
    does.extend([says(&fifth), says(&persons(PERSON))]);

    let (whose, questions) = of_answers(does).await;

    assert_eq!(whose, Ok(owned_by_the_person()));
    assert_eq!(questions, 7);
}

/// GitHub has 10 seconds for the whole of each answer, which is read up to 1 MiB and no byte further; and one that is given up, or a success that is not read whole, may have taken the code, whichever question it is to.
///
/// Scenario: a code is exchanged for an installation on an organisation's account; each of the three questions in its turn is one that GitHub never answers, while the test's clock moves by itself, and then one whose good answer, with spaces after it, is 1 MiB, and then a byte longer; and last the first question is one that GitHub answers with 503 and a byte more than 1 MiB.
///
/// Expected behavior:
/// - the GitHub that never answers did not answer, and was given up after 10 seconds, whichever question it was, and the code is spent;
/// - the answer of 1 MiB is read, and the installation is the person's;
/// - the one that is a byte longer is one that the program cannot read, the code is spent, and nothing is asked after it;
/// - the one of 503 is told by its status: GitHub did not answer, and the code is not spent.
#[tokio::test(start_paused = true)]
async fn each_question_has_ten_seconds_and_a_mebibyte() {
    let good = [
        given(),
        list(&[installed_on(&organisations())]),
        membership("active", "admin", ORGANISATION),
    ];
    let with = |place: usize, does: Does| {
        let mut all: Vec<Does> = good.iter().map(says).collect();
        all[place] = does;
        all
    };
    for (place, body) in good.iter().enumerate() {
        let begun = Instant::now();
        let (whose, questions) = of_answers(with(place, Does::KeepsSilent)).await;
        assert_eq!(whose, Err(Unowned::Spent(Failed::Unreachable)), "{place}");
        assert_eq!(begun.elapsed().as_secs(), 10, "{place}");
        assert_eq!(questions, place + 1);

        let body = body.to_string();
        let most = 1024 * 1024;
        for (bytes, expected, asked) in [
            (most, Ok(owned_by_the_organisation()), 3),
            (most + 1, Err(Unowned::Spent(Failed::Unreadable)), place + 1),
        ] {
            let long = format!("{body}{}", " ".repeat(bytes - body.len()));
            let (whose, questions) = of_answers(with(place, replies("200 OK", "", &long))).await;
            assert_eq!(whose, expected, "{place}, {bytes} bytes");
            assert_eq!(questions, asked, "{place}, {bytes} bytes");
        }
    }
    let long = " ".repeat(1024 * 1024 + 1);
    let away = with(0, replies("503 Service Unavailable", "", &long));
    let (whose, _) = of_answers(away).await;
    assert_eq!(whose, Err(Unowned::Failed(Failed::Unreachable)));
}
