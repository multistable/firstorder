// SPDX-License-Identifier: Apache-2.0
//! Every endpoint of the table, asked by requests that each break one thing of what every endpoint reads alike: its token, or the signature of the one that a forge calls, the text of its path, that it makes an object, its query and its body. What each answers, in every byte, is the golden file's to say, `form.txt`, so that an endpoint is held from the change that declares it, and a change of one byte of an answer is a change of that file. A token of another organisation is `every`'s own, and what an endpoint answers a request that breaks more than one of these is in `order`.

mod order;

use std::collections::BTreeSet;

use access_ports::suite::LONG_AGO;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::endpoints::{
    AFTER, Asks, DELIVERY_LIMIT, EXPECT, Endpoint, LIMIT, OF_BOARD, OF_CARD, OF_HOLDER, OF_OWNER,
    OF_ROLE, OF_TAG, OF_TYPE, PAGE_LIMIT, Query, Takes, declared,
};

use super::{lines, runners};
use crate::calls::attempts::{FAR, PAST, signed};
use crate::calls::table::{Asked, HELD, asked, making};
use crate::calls::{
    ASKED_FOR, CARD, Length, OTHER, answer_once_asked, by, create, ended_token, pairs, parsed,
    read, served,
};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};
use crate::signed::{Header, SHARED, named, signature};

/// The sorts of token of `local` that the endpoints take between them.
struct Shown {
    /// A laptop's.
    laptop: String,
    /// Its pool `main`'s.
    pool: String,
    /// That of the attempt 1 of the turn 1 of the card [`CARD`].
    attempt: String,
}

impl Shown {
    /// Returns the one that an endpoint takes that asks `asks` of its caller, and none for the one that a forge calls.
    fn to(&self, asks: Asks) -> Option<&str> {
        match asks {
            Asks::Permissions { first: _, also: _ }
            | Asks::OwnOr(_)
            | Asks::Connector
            | Asks::Themselves => Some(&self.laptop),
            Asks::Pool => Some(&self.pool),
            Asks::Attempt => Some(&self.attempt),
            Asks::Signature => None,
        }
    }
}

/// Makes the pool `main` in `local` on `test`, and returns the live tokens of `local`, of which `laptop` is one, and then as many that have ended. The attempt's are written by hand, of an attempt that there is none of, since each request here is refused before its attempt is asked for.
async fn shown(test: &TestDatabase, laptop: &str) -> (Shown, Shown) {
    let bound = local(test);
    runners::pool(&bound, "main").await;
    let live = Shown {
        laptop: laptop.to_owned(),
        pool: runners::token(&bound, LOCAL, "main", 1).await,
        attempt: signed(LOCAL, CARD, FAR),
    };
    let ended = Shown {
        laptop: ended_token(test).await,
        pool: runners::token(&bound.fixed(LONG_AGO), LOCAL, "main", 3).await,
        attempt: signed(LOCAL, CARD, PAST),
    };
    (live, ended)
}

/// What a request sends that one that breaks a thing may change.
#[derive(Clone)]
struct Sent {
    /// The path, with its query.
    path: String,
    /// What it shows of its caller.
    shows: Shows,
    /// The header by which it says that it makes an object, where it does.
    makes: Option<(&'static str, String)>,
    /// How it says the length of its body.
    length: Length,
    /// The body.
    body: String,
}

/// What a request shows of its caller.
#[derive(Clone)]
enum Shows {
    /// Nothing.
    Nothing,
    /// This token.
    Token(String),
    /// A forge's signature of its body, by this secret.
    Signature(&'static str),
}

impl Shows {
    /// Returns the headers that show it, of a request whose body is `body`.
    fn headers(&self, body: &str) -> Vec<Header> {
        match self {
            Self::Nothing => Vec::new(),
            Self::Token(token) => by(token, None),
            Self::Signature(secret) => vec![signature(secret, body)],
        }
    }
}

/// Returns the requests to `endpoint` that each break one thing, each with what it breaks as the golden file says it, made from `request`, which the endpoint reads: it shows the endpoint `live`, or `ended` where its token has ended; or, to the one that a forge calls, the signature of its body by the secret that the front was given.
fn broken(
    endpoint: &Endpoint,
    request: &Asked,
    live: &Shown,
    ended: &Shown,
) -> Vec<(String, Sent)> {
    let sound = Sent {
        path: request.path.clone(),
        shows: match live.to(request.asks) {
            Some(token) => Shows::Token(token.to_owned()),
            None => Shows::Signature(SHARED),
        },
        makes: making(request.takes),
        length: Length::Stated,
        body: request.body.clone(),
    };
    let showing = |shows: Shows| Sent {
        shows,
        ..sound.clone()
    };
    let at = |path: String| Sent {
        path,
        ..sound.clone()
    };
    let callers = match ended.to(request.asks) {
        Some(ended) => vec![
            ("no token", Shows::Nothing),
            (
                "a text that is no token",
                Shows::Token("fo_laptop_not-a-token".to_owned()),
            ),
            ("a token that has ended", Shows::Token(ended.to_owned())),
        ],
        None => vec![
            ("no signature", Shows::Nothing),
            (
                "a signature by another secret",
                Shows::Signature("told to others"),
            ),
        ],
    };
    let mut each: Vec<_> = callers
        .into_iter()
        .map(|(what, shows)| (what.to_owned(), showing(shows)))
        .collect();
    let parts = endpoint.address.path.split('/');
    for part in parts.filter(|part| part.starts_with('{')) {
        each.push((
            format!("a path whose `{part}` is no text"),
            at(filled(endpoint, &[(part, "%FF")])),
        ));
    }
    if sound.makes.is_some() {
        let sent = Sent {
            makes: None,
            ..sound.clone()
        };
        each.push(("a making that does not say that it makes".to_owned(), sent));
    }
    for (what, query) in queries(endpoint) {
        each.push((what, at(format!("{}?{query}", request.path))));
    }
    for (what, length, body) in bodies(request) {
        let sent = Sent {
            length,
            body,
            ..sound.clone()
        };
        each.push((what.to_owned(), sent));
    }
    each
}

/// Returns the path of `endpoint`, each part of it that stands in braces filled as `parts` says, and each other as a request's is.
fn filled(endpoint: &Endpoint, parts: &[(&str, &str)]) -> String {
    let act = [("{command}", endpoint.act)];
    let each = parts.iter().chain(&act).chain(&HELD);
    each.fold(endpoint.address.path.to_owned(), |path, (part, text)| {
        path.replace(part, text)
    })
}

/// Returns the queries that `endpoint` refuses, each with what is wrong with it: one of another name than its row gives, where the row gives any or takes a making, since any other endpoint that takes no query reads none; and, of each name, one that gives it twice, and one that gives it no value.
fn queries(endpoint: &Endpoint) -> Vec<(String, String)> {
    let names = endpoint.query;
    let mut each = Vec::new();
    if !names.is_empty() || making(endpoint.takes).is_some() {
        each.push(("a query of another name".to_owned(), "newer=1".to_owned()));
    }
    for name in names {
        let (name, value) = match name {
            Query::Expect => (EXPECT, "1"),
            Query::After | Query::AfterCard | Query::AfterAsk => (AFTER, "1"),
            Query::OfCard | Query::AsksOfCard => (OF_CARD, CARD),
            Query::Limit => (PAGE_LIMIT, "1"),
            // A slug and a UUID both, since a list names by the one or by the other what it lists.
            Query::AfterId => (AFTER, "a0000000-0000-4000-8000-000000000001"),
            Query::OfBoard => (OF_BOARD, "fo"),
            Query::OfRole => (OF_ROLE, "intake"),
            Query::OfOwner => (OF_OWNER, OTHER),
            Query::OfHolder => (OF_HOLDER, "program"),
            Query::OfTag => (OF_TAG, "paused"),
            Query::OfType => (OF_TYPE, "feature"),
        };
        each.push((
            format!("a query that gives `{name}` twice"),
            format!("{name}={value}&{name}={value}"),
        ));
        each.push((
            format!("a query that gives `{name}` no value"),
            format!("{name}="),
        ));
    }
    each
}

/// Returns the bodies that the endpoint of `request` refuses, where it takes one, each with what is wrong with it. One that holds a NUL character is refused by a pool's endpoints and a turn host's alone, since the board keeps such a text, so none is a command's. And of a delivery that its forge signed, one that is too long alone is refused: any other is answered as taken, whatever it holds.
fn bodies(request: &Asked) -> Vec<(&'static str, Length, String)> {
    let limit = match request.takes {
        Takes::Nothing => return Vec::new(),
        Takes::Command(_) | Takes::Call(_) | Takes::Make(_) => LIMIT,
        Takes::Delivery => DELIVERY_LIMIT,
    };
    let past = " ".repeat(limit + 1);
    let mut each = vec![
        (
            "a body whose stated length is past the limit",
            Length::Stated,
            past.clone(),
        ),
        (
            "a body past the limit that states no length",
            Length::InChunks,
            past,
        ),
    ];
    if request.takes == Takes::Delivery {
        return each;
    }
    each.push(("no body", Length::Stated, String::new()));
    each.push((
        "a body that is no JSON",
        Length::Stated,
        "no JSON".to_owned(),
    ));
    match request.takes {
        Takes::Nothing | Takes::Command(_) | Takes::Delivery => {}
        Takes::Call(_) | Takes::Make(_) => {
            let mut spoilt: Value = serde_json::from_str(&request.body).unwrap();
            spoilt["newer"] = json!("a\0b");
            each.push((
                "a body that holds a NUL character",
                Length::Stated,
                spoilt.to_string(),
            ));
        }
    }
    each
}

/// Returns `answer`, the whole text that an endpoint answered, as the golden file writes one: `100 Continue, ` where the program asked for the body first, the status, and the body, with `WORD` for the word by which the endpoint names itself, there and in a sentence. An answer whose head holds anything else than the media type of JSON, the body's length and that the connection closes is returned whole.
fn written(answer: &str) -> String {
    let (opening, last) = match answer.strip_prefix(ASKED_FOR) {
        Some(last) => ("100 Continue, ", last),
        None => ("", answer),
    };
    let (head, body) = last.split_once("\r\n\r\n").unwrap();
    let status = head.lines().next().unwrap();
    let whole = format!(
        "{status}\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    if lines(last) != lines(&whole) {
        return answer.to_owned();
    }
    let (_, refusal) = parsed(last);
    let word = refusal["command"].as_str().unwrap();
    let body = body
        .replace(&format!(r#""command":"{word}""#), r#""command":"WORD""#)
        .replace(&format!("`{word}`"), "`WORD`");
    format!("{opening}{} {body}", status.trim_start_matches("HTTP/1.1 "))
}

/// Returns each line of the golden file's answers as a sentence of its own: what the request breaks, the address, and the answer.
fn golden() -> BTreeSet<String> {
    let (mut breaks, mut answer) = ("", "");
    let mut each = BTreeSet::new();
    let golden = include_str!("form.txt").lines();
    for line in golden.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        if line.starts_with('[') {
            breaks = line;
        } else if line.starts_with(|first: char| first.is_ascii_digit()) {
            answer = line;
        } else {
            each.insert(format!("{breaks} {line}: {answer}"));
        }
    }
    each
}

/// Each endpoint answers a request that breaks one thing of what every endpoint reads alike as the golden file says: the token, or the signature of the one that a forge calls, the text of the path, that it makes an object, the query and the body.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, and a pool `main` is made there with a live token and one that has ended, beside a laptop's that has ended and an attempt's two, written by hand; for each row of the table of the endpoints, one request that the endpoint reads is made from the row, and is then sent once for each thing that it may break, with that one thing broken: it shows no token, a text that is none, or one of the endpoint's type that has ended, or, at the one that a forge calls, no signature, or one by another secret than the front's; a part of its path is a byte that is no text; it does not say that it makes an object, where the row takes a making; its query, where the row names one or takes a making, holds another name, or gives a name twice or no value; and its body, where the row takes one, is missing, states a length one byte past the limit, runs as far past it in chunks, is no JSON, or, where it is not a command's, holds a NUL character, but that a delivery's is only too long, by its own limit. A body is sent once the program asks for it.
///
/// Expected behavior:
/// - each answer is the golden file's for what is broken and for the endpoint's address: whether the program asked for the body before it answered, the status, the head, and every byte of the body but the word by which the endpoint names itself;
/// - the golden file holds no other answer.
#[tokio::test]
async fn each_endpoint_refuses_a_request_for_its_form_as_the_golden_file_says() {
    let test = fresh().await;
    let policy = folder("endpoints form", "OPS", "grace@example.com");
    let server = served(&test, &policy, "form", &[]);
    let listen = server.listen;
    let (live, ended) = shown(&test, &server.token).await;

    let mut found = BTreeSet::new();
    for endpoint in declared() {
        let request = asked(endpoint).unwrap();
        for (breaks, sent) in broken(endpoint, &request, &live, &ended) {
            let mut headers = sent.shows.headers(&sent.body);
            headers.extend(request.key.clone().map(|key| ("Idempotency-Key", key)));
            headers.extend(sent.makes);
            if request.asks == Asks::Signature {
                headers.extend(named("form", "ping"));
            }
            let answer = answer_once_asked(
                listen,
                (&request.method, &sent.path),
                &pairs(&headers),
                (sent.length, &sent.body),
            );
            let address = endpoint.address;
            found.insert(format!("[{breaks}] {address}: {}", written(&answer)));
        }
    }
    drop(server);
    test.remove().await.unwrap();

    let golden = golden();
    let unwritten: Vec<_> = found.difference(&golden).collect();
    let unfound: Vec<_> = golden.difference(&found).collect();
    assert_eq!((unwritten, unfound), (Vec::new(), Vec::new()));
}

/// A NUL character in a card's title is no fault of the command's form: the board keeps the title as it was sent.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the card 1 is created there with a NUL character in its title, and is then read.
///
/// Expected behavior:
/// - the create is answered 200, and the read gives the title as it was sent.
#[tokio::test]
async fn a_title_that_holds_a_nul_is_kept_as_it_was_sent() {
    let test = fresh().await;
    let policy = folder("endpoints nul", "OPS", "grace@example.com");
    let server = served(&test, &policy, "nul", &[]);
    let (listen, token) = (server.listen, &server.token);

    let created = create(listen, token, "create-1", CARD, "fo", "a\0b");
    let (status, card) = read(listen, token, CARD);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(created.0, 200, "{}", created.1);
    assert_eq!((status, &card["result"]["title"]), (200, &json!("a\0b")));
}
