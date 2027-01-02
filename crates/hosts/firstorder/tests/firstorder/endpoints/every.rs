// SPDX-License-Identifier: Apache-2.0
//! Every endpoint of the table, asked by the live tokens of another organisation than the one that its address names, one of each type: a census of `wire::endpoints`, so that an endpoint is held from the change that declares it. What the refusal is for a token that has ended or was made up, and for an organisation that never was, is in `organisations`; what each endpoint answers a request that it refuses for its form is in `form`; and what each answers a person who signed in from a browser is in `serve/sign_in/every.rs`.

mod form;

use std::net::SocketAddr;

use flow_application::LeaseNumber;
use pg::TestDatabase;
use serde_json::{Value, json};
use wire::access::Permission;
use wire::endpoints::{Asks, Credential, Endpoint, Shape, Takes, declared};

use super::runners;
use crate::calls::table::{Asked, asked, token_held};
use crate::calls::{
    BETA, CARD, attempts, automations_token, beta, by, cards_of, http, pairs, parsed, read, served,
    settings_of,
};
use crate::policy::with_repositories;
use crate::serve::{LOCAL, fresh};

/// The body of the one refusal that a token of another organisation gets, with `WORD` for the word by which its endpoint names itself.
const REFUSED: &str = r#"{"ok":false,"command":"WORD","error":{"code":"no_organisation","class":"not_found","message":"The address names no organisation of the caller's.","retryable":false},"fix":"Name the organisation that the token is of, which the token's own text names after its type.","next_actions":[]}"#;

/// The codes that refuse a request, whatever it takes, for its own form, its token, or the pool, the turn or the object of its address, before what it asks is judged. [`unread`] adds the one that does so for a write alone.
const UNREAD: [&str; 10] = [
    "bad_key",
    "bad_request",
    "holds_nul",
    "invalid",
    "no_object",
    "no_organisation",
    "no_pool",
    "no_turn",
    "not_signed_in",
    "token_ended",
];

/// The live tokens of one organisation, one of each type. A type that is added later is one field here: [`Self::made`] then keeps its token, and [`Self::apart`] says which endpoints take it, and neither compiles until it does.
struct Tokens {
    /// Its first admin's, a laptop's.
    laptop: String,
    /// Its pool `main`'s.
    pool: String,
    /// An automation's.
    automation: String,
    /// That of the attempt that its pool claimed.
    attempt: String,
}

/// Of an organisation's tokens, those that one endpoint takes and those that it does not.
struct Apart<'a> {
    /// Those that it takes.
    taken: Vec<&'a str>,
    /// Every other.
    untaken: Vec<&'a str>,
}

impl Tokens {
    /// Creates the card 1 by `laptop` in the organisation `org` on `test`, whose front listens at `listen`, and returns `laptop` beside the tokens that it makes there: that of a pool `main` and that of an automation, the random bytes of each of which are each `byte`; and that of an attempt, which is offered to the pool for the lease numbered `lease` and which the pool claims.
    async fn made(
        test: &TestDatabase,
        (listen, lease): (SocketAddr, LeaseNumber),
        org: &str,
        laptop: String,
        byte: u8,
    ) -> Self {
        let card = json!({ "id": CARD, "title": "Export the log", "board": "fo", "tags": [] });
        let headers = by(&laptop, Some("create-1"));
        let (path, headers) = (cards_of(org), pairs(&headers));
        http(listen, "POST", &path, &headers, &card.to_string());
        let bound = access_infrastructure::bound(test.database().clone(), &org.parse().unwrap());
        runners::pool(&bound, "main").await;
        let pool = runners::token(&bound, org, "main", byte).await;
        let automation = automations_token(test, org, byte).await;
        attempts::offered(test, lease, org).await;
        let claim = attempts::claimed(listen, org, &pool);
        let attempt = claim["attempt_token"].as_str().unwrap().to_owned();
        Self {
            laptop,
            pool,
            automation,
            attempt,
        }
    }

    /// Returns them as an endpoint tells them apart that `opened_by` opens, as its row says: none of them, where a signature opens it.
    fn apart(&self, opened_by: &[Credential]) -> Apart<'_> {
        let Self {
            laptop,
            pool,
            automation,
            attempt,
        } = self;
        let each = [
            (Credential::Laptop, laptop.as_str()),
            (Credential::Pool, pool),
            (Credential::Automation, automation),
            (Credential::Attempt, attempt),
        ];
        let of = |opens: bool| {
            let each = each.iter();
            each.filter(|(credential, _)| opened_by.contains(credential) == opens)
                .map(|(_, token)| *token)
                .collect()
        };
        Apart {
            taken: of(true),
            untaken: of(false),
        }
    }
}

/// What an endpoint answered one request, shown one type of token that it takes, each time the whole text but the time at which it was sent.
struct Answers {
    /// To a live token of another organisation.
    theirs: String,
    /// To that token, once the database is gone.
    gone: String,
    /// To a token of the organisation that the address names.
    own: String,
    /// To the token of `own`, once the database is gone: a refusal, and so an envelope, whatever the endpoint's result is.
    own_gone: String,
}

/// Returns whether a request that takes `takes` was refused unread, as `code` says, the code of its refusal, or null where it was not refused: by one of [`UNREAD`]; or, where it writes an object, by `bad_ref`, which says that the address's id is none, where a command is answered so for what its arguments name.
pub(crate) fn unread(takes: Takes, code: &Value) -> bool {
    let of_its_id = match takes {
        Takes::Make(_) => code == "bad_ref",
        Takes::Nothing | Takes::Command(_) | Takes::Call(_) | Takes::Delivery => false,
    };
    of_its_id || UNREAD.iter().any(|refused| code == refused)
}

/// Returns what is wrong with `answers`, those of the endpoint `name`, which takes `takes`, each fault as a sentence. The two answers to the other organisation's token are held to every byte of [`REFUSED`] and of its head, whatever the order of the head's lines; the word in them is the one by which the endpoint refuses its own organisation, since a result may be lines, which hold none.
fn faults(name: &str, takes: Takes, answers: &Answers) -> Vec<String> {
    let (_, own) = parsed(&answers.own);
    let (_, own_gone) = parsed(&answers.own_gone);
    let body = REFUSED.replace("WORD", own_gone["command"].as_str().unwrap_or_default());
    let refused = format!(
        "HTTP/1.1 404 Not Found\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut faults = Vec::new();
    if unread(takes, &own["error"]["code"]) {
        faults.push(format!(
            "`{name}`: a token of the address's own organisation is refused unread, so the request is not one that the endpoint reads: {own}"
        ));
    }
    if lines(&answers.theirs) != lines(&refused) {
        faults.push(format!(
            "`{name}`: a live token of another organisation is answered otherwise than by the one refusal: {}",
            answers.theirs
        ));
    }
    if lines(&answers.gone) != lines(&refused) {
        faults.push(format!(
            "`{name}`: a token of another organisation is not refused before the database is asked: {}",
            answers.gone
        ));
    }
    faults
}

/// Returns what is wrong with `answers`, those of the endpoint `name`, whose path names no organisation, so that no token is another organisation's there, each fault as a sentence: each token is answered for its own organisation, whatever the other shows, and `busy` once the database is gone.
fn unheld(name: &str, answers: &Answers) -> Vec<String> {
    let told = [
        &answers.theirs,
        &answers.own,
        &answers.gone,
        &answers.own_gone,
    ];
    let told = told.map(|answer| {
        let (status, answer) = parsed(answer);
        let (id, code) = (
            &answer["result"]["organisation"]["id"],
            &answer["error"]["code"],
        );
        json!([status, id, code])
    });
    let gone = json!([503, null, "busy"]);
    let expected = [
        json!([200, BETA, null]),
        json!([200, LOCAL, null]),
        gone.clone(),
        gone,
    ];
    let wrong = told != expected;
    let said = format!("`{name}`: a token is not answered for its own organisation: {told:?}");
    wrong.then_some(said).into_iter().collect()
}

/// Returns what is wrong with `answers`, each beside the request that got it by another organisation's live token of a type that its endpoint does not take, each fault as a sentence: each is to be `not_signed_in`, whatever the token's organisation is.
fn mistyped(answers: &[(&Asked, String)]) -> Vec<String> {
    let each = answers.iter();
    each.filter(|(_, answer)| {
        let (status, answer) = parsed(answer);
        status != 401 || answer["error"]["code"] != "not_signed_in"
    })
    .map(|(request, answer)| {
        format!(
            "`{}`: a live token of a type that the endpoint does not take is not refused as none is: {answer}",
            request.name
        )
    })
    .collect()
}

/// Returns the name of each of `requests` whose endpoint takes none of `tokens`.
fn tokenless<'a>(requests: &'a [Asked], tokens: &Tokens) -> Vec<&'a str> {
    let each = requests.iter();
    each.filter(|request| tokens.apart(request.opened_by).taken.is_empty())
        .map(|request| request.name.as_str())
        .collect()
}

/// Returns the lines of `answer`, its body the one among them that holds the envelope, in one order whatever theirs was.
fn lines(answer: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = answer.split("\r\n").collect();
    lines.sort_unstable();
    lines
}

/// A live token of another organisation is refused at every endpoint that the table declares, before the database is asked anything: one of each type that the endpoint takes in the same bytes at each, and one of any other type as no token is. At the one that takes a token and whose path names no organisation, no token is another organisation's, and each is answered for its own. One takes no token at all, the one that a forge sends its deliveries to, and is named here, so that another is seen.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token; the organisation `beta` is made, with a laptop's live token of its own, which reads `beta`'s settings; the card 1, a pool `main` and an automation are made in each of the two, each with a live token of its own, a token more of each pool is kept, and an attempt is offered to each pool, whose claim is handed the attempt's token; in `beta` the pool's registers a runner, the automation's reads the settings and the attempt's its card; for each row of the table of the endpoints, one request that the endpoint reads is made from the row, at the address of `local` and of what it holds; `beta`'s token of each type that the endpoint takes, a laptop's and an automation's, a laptop's alone, a pool's, an attempt's or none, sends each, and then its token of each other type does, and the card 1 is read; then `local`'s of each type that the endpoint takes sends each; last, the test database is removed, and `beta`'s send each again, and then `local`'s.
///
/// Expected behavior:
/// - a request is made for every row of the table, and there is one row at least;
/// - `beta`'s four tokens are live: the laptop's and the automation's read `beta`'s settings, the pool's registers its runner, and the attempt's reads its card, each 200;
/// - each endpoint of `local` answers each that it takes, with the database and without it, by one refusal, 404 `no_organisation`, in every byte but the time and the word by which the endpoint names itself, and each other by 401 `not_signed_in`;
/// - the one that takes a token and whose path names no organisation answers `beta`'s for `beta` and `local`'s for `local`, each 200, and 503 `busy` without the database, and each token that it does not take by 401 `not_signed_in` too;
/// - `deliveries.receive` alone takes no token of any type, and so answers each of the four by 401 `not_signed_in`;
/// - no request of `beta`'s tokens changed the card 1, which is at its revision 1;
/// - `local`'s own tokens are refused by no endpoint for the form of the request, so each was refused to `beta`'s for its token alone.
#[tokio::test]
async fn a_live_token_of_another_organisation_is_refused_alike_at_every_endpoint() {
    let test = fresh().await;
    let policy = with_repositories("endpoints every");
    let server = served(&test, &policy, "every", &[]);
    let listen = server.listen;
    let at = (listen, attempts::lease(&test).await);
    let ours = Tokens::made(&test, at, LOCAL, server.token.clone(), 1).await;
    let laptop = beta(&test, &policy).await;
    let theirs = Tokens::made(&test, at, BETA, laptop, 2).await;
    token_held(&test).await;
    let [(register, body), ..] = runners::calls();
    let live = [
        settings_of(BETA, listen, &theirs.laptop),
        settings_of(BETA, listen, &theirs.automation),
        http(
            listen,
            "POST",
            &format!("/v1/orgs/{BETA}/pools/main/runner/{register}"),
            &pairs(&by(&theirs.pool, None)),
            &body,
        ),
        http(
            listen,
            "GET",
            &format!("/v1/orgs/{BETA}/turns/{CARD}/1/card"),
            &pairs(&by(&theirs.attempt, None)),
            "",
        ),
    ];
    let (mut requests, mut found) = (Vec::new(), Vec::new());
    for endpoint in declared() {
        match asked(endpoint) {
            Ok(request) => requests.push(request),
            Err(missing) => found.push(missing),
        }
    }
    let sent = |tokens: &Tokens, shown: fn(Apart<'_>) -> Vec<&str>| {
        let mut answers = Vec::new();
        for request in &requests {
            for token in shown(tokens.apart(request.opened_by)) {
                answers.push((request, request.answered(listen, token)));
            }
        }
        answers
    };

    let refused = sent(&theirs, |apart| apart.taken);
    let mut others = sent(&theirs, |apart| apart.untaken);
    let (_, card) = read(listen, &ours.laptop, CARD);
    let own = sent(&ours, |apart| apart.taken);
    test.remove().await.unwrap();
    let gone = sent(&theirs, |apart| apart.taken);
    others.extend(sent(&theirs, |apart| apart.untaken));
    let own_gone = sent(&ours, |apart| apart.taken);
    drop(server);

    found.extend(mistyped(&others));
    let to_theirs = refused.into_iter().zip(gone);
    let to_ours = own.into_iter().zip(own_gone);
    for (((request, theirs), (_, gone)), ((_, own), (_, own_gone))) in to_theirs.zip(to_ours) {
        let answers = Answers {
            theirs,
            gone,
            own,
            own_gone,
        };
        found.extend(if request.names_its_organisation {
            faults(&request.name, request.takes, &answers)
        } else {
            unheld(&request.name, &answers)
        });
    }
    assert_ne!(requests, Vec::<Asked>::new());
    assert_eq!(tokenless(&requests, &theirs), ["deliveries.receive"]);
    assert_eq!(
        live.each_ref().map(|(status, _)| *status),
        [200; 4],
        "{live:?}"
    );
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(card["result"]["revision"], 1, "{card}");
}

/// A row of the table that asks for what the test cannot make is said, with what to add, and never passed over.
///
/// Scenario: a request is made from the row that reopens a card, and from the row by which a pool's runner (of a pool) returns an attempt; then from the first planted with one fault at a time: a path with a part that nothing is held for, a body of a command that has no sample, a body of a call that has none, and a body of another contract under a command's name.
///
/// Expected behavior:
/// - the first row as it stands gives a request with its method, its path filled, a key and the sample's arguments;
/// - the second gives one at the pool `main`, with no key and the call's sample;
/// - each planted row gives the sentence of its own fault, which names the endpoint and what to add.
#[test]
fn a_row_that_no_request_is_made_from_is_said() {
    let row = *declared().find(|row| row.act == "reopen").unwrap();
    let returning = declared().find(|row| row.act == "runner-return").unwrap();
    let [_, _, (_, returned), _] = runners::calls();
    let mut unheld = row;
    unheld.address.path = "/v1/orgs/{org}/plans/{plan}/{command}";
    let taking = |contract, definition| Endpoint {
        takes: Takes::Command(Shape {
            contract,
            definition,
        }),
        ..row
    };

    assert_eq!(
        asked(&row),
        Ok(Asked {
            name: "cards.reopen".to_owned(),
            asks: Asks::Permissions {
                first: Permission::CardReopen,
                also: &[],
            },
            opened_by: &[
                Credential::Laptop,
                Credential::Automation,
                Credential::SignIn,
            ],
            names_its_organisation: true,
            method: "POST".to_owned(),
            path: "/v1/orgs/local/cards/00000000-0000-4000-8000-000000000001/reopen".to_owned(),
            takes: row.takes,
            key: Some("cards.reopen".to_owned()),
            body: r#"{"reason":"The export drops the last line."}"#.to_owned(),
        })
    );
    assert_eq!(
        asked(returning),
        Ok(Asked {
            name: "pools.runner-return".to_owned(),
            asks: Asks::Pool,
            opened_by: &[Credential::Pool],
            names_its_organisation: true,
            method: "POST".to_owned(),
            path: "/v1/orgs/local/pools/main/runner/return".to_owned(),
            takes: returning.takes,
            key: None,
            body: returned,
        })
    );
    for (planted, said) in [
        (
            unheld,
            "`cards.reopen`: `HELD` fills no more of its path than `/v1/orgs/local/plans/{plan}/reopen`: make in `local` what the part in braces names, and add its id there.",
        ),
        (
            taking("commands.json", "unheard"),
            "`cards.reopen`: no sample is a body of `unheard` in `commands.json`: add to `sample` where one is found.",
        ),
        (
            taking("pool-runner.json", "UnheardCall"),
            "`cards.reopen`: no sample is a body of `UnheardCall` in `pool-runner.json`: add to `sample` where one is found.",
        ),
        (
            taking("pools.json", "reopen"),
            "`cards.reopen`: no sample is a body of `reopen` in `pools.json`: add to `sample` where one is found.",
        ),
    ] {
        assert_eq!(asked(&planted), Err(said.to_owned()));
    }
}

/// An id that is none, `bad_ref`, says that a write of an object was not read, since the object's id is its address's, and that a command was, since its arguments may name what is not there.
///
/// Scenario: the code is held against what each row of the table takes.
///
/// Expected behavior:
/// - it says so of the one row that takes a write, a pool's making, and of no other.
#[test]
fn an_id_that_is_none_says_that_a_write_alone_was_not_read() {
    let code = json!("bad_ref");

    let writes: Vec<String> = declared()
        .filter(|row| unread(row.takes, &code))
        .map(Endpoint::name)
        .collect();

    assert_eq!(writes, ["pools.make"]);
}

/// An endpoint that answers another organisation's token by anything but the one refusal is found, and so is one whose request was never read.
///
/// Scenario: the answers of an endpoint that names itself `edit` are written out: the one refusal, twice, and for its own organisation a result, as an envelope and as lines, and the refusal of a store that is gone; then each is planted with one fault at a time: the refusal with another status, with a header more, with another sentence and with another endpoint's word; the refusal of a store that is gone, once it is; and, for its own organisation, each refusal of a request for its form, its token, its pool, its turn or its object.
///
/// Expected behavior:
/// - the answers as they stand have no fault, whether the result is an envelope or lines;
/// - each planted one has one fault, which names the endpoint and says which answer is wrong, and quotes it.
#[test]
fn an_endpoint_that_answers_anothers_token_otherwise_is_found() {
    let of = |head: &str, body: &str| {
        format!(
            "HTTP/1.1 {head}\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        )
    };
    let head = "404 Not Found\r\ncontent-type: application/json\r\nconnection: close";
    let body = REFUSED.replace("WORD", "edit");
    let right = of(head, &body);
    let own = of("200 OK", r#"{"ok":true,"command":"edit"}"#);
    let lined = of(
        "200 OK\r\ncontent-type: application/x-ndjson",
        "{\"end\":{}}\n",
    );
    let busy = of(
        "503 Service Unavailable",
        r#"{"ok":false,"command":"edit","error":{"code":"busy"}}"#,
    );
    let said = |theirs: &str, gone: &str, own: &str| {
        let [theirs, gone, own, own_gone] = [theirs, gone, own, &busy].map(str::to_owned);
        let answers = Answers {
            theirs,
            gone,
            own,
            own_gone,
        };
        let edit = declared().find(|row| row.act == "edit").unwrap();
        faults("cards.edit", edit.takes, &answers)
    };

    for own in [&own, &lined] {
        assert_eq!(said(&right, &right, own), Vec::<String>::new());
    }
    for planted in [
        of(&head.replace("404 Not Found", "403 Forbidden"), &body),
        of(&format!("{head}\r\nx-organisation: local"), &body),
        of(head, &body.replace("names no", "names another")),
        of(head, &REFUSED.replace("WORD", "local")),
    ] {
        assert_eq!(
            said(&planted, &right, &own),
            [format!(
                "`cards.edit`: a live token of another organisation is answered otherwise than by the one refusal: {planted}"
            )]
        );
    }
    assert_eq!(
        said(&right, &busy, &own),
        [format!(
            "`cards.edit`: a token of another organisation is not refused before the database is asked: {busy}"
        )]
    );
    for code in [
        "bad_key",
        "bad_request",
        "holds_nul",
        "invalid",
        "no_object",
        "no_organisation",
        "no_pool",
        "no_turn",
        "not_signed_in",
        "token_ended",
    ] {
        let unread = format!(r#"{{"command":"edit","error":{{"code":"{code}"}},"ok":false}}"#);
        assert_eq!(
            said(&right, &right, &of("422 Unprocessable Entity", &unread)),
            [format!(
                "`cards.edit`: a token of the address's own organisation is refused unread, so the request is not one that the endpoint reads: {unread}"
            )]
        );
    }
}
