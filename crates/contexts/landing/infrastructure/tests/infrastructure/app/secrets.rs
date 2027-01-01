// SPDX-License-Identifier: Apache-2.0
//! A code, the person's token, what renews it and the client secret are secrets: none is in a line of the log, in a span or in what an exchange answers, and nor is any of the forge's own words.

use std::sync::Mutex;

use firstorder_landing_infrastructure::ClientSecret;
use serde_json::json;
use tracing::Level;
use tracing::subscriber::set_default;
use tracing_subscriber::fmt::MakeWriter as _;
use tracing_subscriber::fmt::format::FmtSpan;

use super::{
    CODE, ORGANISATION, PERSON, RENEWAL, SECRET, TOKEN, asked_of, given, installed_on, list,
    membership, of_answers, organisations, owned_by_the_person, persons, replies, says, whose,
};

/// What the forge says in each planted answer, which nothing of the program's repeats.
const FORGES: &str = "the forge's own planted sentence";

/// The code as the form of an exchange writes it.
const FORMED: &str = "made-up%2Fcode%2Bof%26a%3Dperson";

/// No line of the log, no span and no answer's `Debug` holds the code, the client secret, the person's token, what renews it or the forge's own words, whatever the forge answers.
///
/// Scenario: a logger like the program's writes each line of every crate at every level, and each span as it closes. A made-up code is exchanged eight times with a made-up client secret, and GitHub: says that the installation is the person's; refuses the code, with a sentence of its own that holds the code; refuses it by an error that it does not document, which is that sentence; gives a token in a body that is cut; gives one, and then refuses the list with 401 and a message that holds the token; gives one, and lists an installation whose account has that sentence for its name; gives one, and forbids the question of the membership with that message; and gives one, and answers the membership with that sentence for the role.
///
/// Expected behavior:
/// - the logger wrote the span of each question: eight exchanges, five lists, one person and two memberships;
/// - nothing that it wrote, and no answer's `Debug`, holds the code, as it is or as a form writes it, the client secret, the token, what renews it, or the forge's sentence.
#[tokio::test]
async fn nothing_writes_a_code_a_token_or_the_clients_secret() {
    static KEPT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let logger = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_max_level(Level::TRACE)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(|| KEPT.make_writer())
        .finish();
    let gives = || says(&given());
    let on = |account| says(&list(&[installed_on(&account)]));
    let message = json!({"message": format!("{FORGES}: {TOKEN} {CODE} {SECRET}")}).to_string();
    let token = given().to_string();
    let mut renamed = organisations();
    renamed["login"] = json!(FORGES);
    let refused = json!({
        "error": "bad_verification_code",
        "error_description": format!("{FORGES}: {CODE}"),
    });
    let exchanges = [
        vec![gives(), on(persons(PERSON)), says(&persons(PERSON))],
        vec![says(&refused)],
        vec![says(&json!({"error": FORGES}))],
        vec![replies("200 OK", "", token.strip_suffix('}').unwrap())],
        vec![gives(), replies("401 Unauthorized", "", &message)],
        vec![gives(), on(renamed)],
        vec![
            gives(),
            on(organisations()),
            replies("403 Forbidden", "", &message),
        ],
        vec![
            gives(),
            on(organisations()),
            says(&membership("active", FORGES, ORGANISATION)),
        ],
    ];
    let (mut server, exchange) = asked_of(exchanges.concat());
    let guard = set_default(logger);

    let mut written = Vec::new();
    for _ in 0..exchanges.len() {
        written.push(format!("{:?}", whose(&exchange).await));
    }

    drop(guard);
    assert_eq!(server.heard().len(), 16);
    let lines = String::from_utf8(KEPT.lock().unwrap().clone()).unwrap();
    let spans = |named: &str| {
        let closed = lines.lines().filter(|line| line.contains("close"));
        closed
            .filter(|line| line.contains(&format!("url.template=\"{named}\"")))
            .count()
    };
    for (named, count) in [
        ("/login/oauth/access_token", 8),
        ("/user/installations", 5),
        ("/user", 1),
        ("/user/memberships/orgs/{org}", 2),
    ] {
        assert_eq!(spans(named), count, "{named}");
    }
    written.push(lines);
    for (name, secret) in [
        ("the code", CODE),
        ("the code, as a form writes it", FORMED),
        ("the client secret", SECRET),
        ("the token", TOKEN),
        ("what renews the token", RENEWAL),
        ("the forge's sentence", FORGES),
    ] {
        let found = written.iter().any(|text| text.contains(secret));
        assert!(!found, "{name} was written");
    }
}

/// What renews the person's token is not read, so that no form of it is a failure.
///
/// Scenario: a code is exchanged for an installation on a person's account, and GitHub gives beside the token a list in place of the text that renews it.
///
/// Expected behavior:
/// - the installation is the person's all the same.
#[tokio::test]
async fn what_renews_a_token_is_not_read() {
    let mut given = given();
    given["refresh_token"] = json!([RENEWAL]);
    let does = [
        given,
        list(&[installed_on(&persons(PERSON))]),
        persons(PERSON),
    ];

    let (whose, _) = of_answers(does.iter().map(says).collect()).await;

    assert_eq!(whose, Ok(owned_by_the_person()));
}

/// A client secret is a text of visible characters of ASCII alone, and its `Debug` writes nothing of it.
///
/// Scenario: a client secret is read of a made-up text, and then of the empty one, and of one with a space, a line's end, a control character or a letter that is not of ASCII in it.
///
/// Expected behavior:
/// - the first is one, whose `Debug` is `ClientSecret(…)`;
/// - none of the others is.
#[test]
fn a_client_secret_is_visible_ascii_alone_and_no_debug_writes_it() {
    let secret = ClientSecret::read(SECRET).unwrap();
    assert!(format!("{secret:?}") == "ClientSecret(…)", "it is written");

    for text in ["", "made up", "made-up\n", "made\u{7f}up", "madé-up"] {
        assert!(ClientSecret::read(text).is_none(), "{text:?}");
    }
}
