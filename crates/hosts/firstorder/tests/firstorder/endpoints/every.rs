// SPDX-License-Identifier: Apache-2.0
//! Every endpoint of the table, asked by a live token of another organisation than the one that its address names: a census of `wire::endpoints`, so that an endpoint is held from the change that declares it. What the refusal is for a token that has ended or was made up, and for an organisation that never was, is in `organisations`.

use serde_json::Value;
use wire::Sample as _;
use wire::board::Command;
use wire::endpoints::{Endpoint, Shape, Takes, declared};

use crate::calls::{
    BETA, CARD, answer_text, beta, by, create, pairs, parsed, read, served, settings_of,
};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// What a request puts for each part of a path that stands in braces: `local`, and the id of a thing that `local` holds as the test asks.
const HELD: [(&str, &str); 2] = [("{org}", LOCAL), ("{card}", CARD)];

/// The body of the one refusal that a token of another organisation gets, with `WORD` for the word by which its endpoint names itself.
const REFUSED: &str = r#"{"ok":false,"command":"WORD","error":{"code":"no_organisation","class":"not_found","message":"The address names no organisation of the caller's.","retryable":false},"fix":"Name the organisation that the token is of, which the token's own text names after its type.","next_actions":[]}"#;

/// The codes that refuse a request for its own form or its token, before what it asks is judged.
const UNREAD: [&str; 5] = [
    "bad_key",
    "bad_request",
    "no_organisation",
    "not_signed_in",
    "token_ended",
];

/// A request that an endpoint reads, at an address of `local`.
#[derive(Debug, PartialEq, Eq)]
struct Asked {
    /// The endpoint's name.
    name: String,
    /// The method.
    method: String,
    /// The path, with nothing left to fill.
    path: String,
    /// The key, where the endpoint takes one.
    key: Option<String>,
    /// The body, empty where the endpoint takes none.
    body: String,
}

/// Returns a request that `endpoint` reads, made from its row alone. It gives no query, since a row's names are each what a query may hold.
///
/// # Errors
///
/// A sentence that names the endpoint and says what to add here, where its row asks for what this test cannot make.
fn asked(endpoint: &Endpoint) -> Result<Asked, String> {
    let name = endpoint.name();
    let path = HELD.iter().fold(endpoint.path(), |path, (part, held)| {
        path.replace(part, held)
    });
    if path.contains(['{', '}']) {
        return Err(format!(
            "`{name}`: `HELD` fills no more of its path than `{path}`: make in `local` what the part in braces names, and add its id there."
        ));
    }
    let (key, body) = match endpoint.takes {
        Takes::Nothing => (None, String::new()),
        Takes::Command(shape) => {
            let args = sample(shape).ok_or_else(|| {
                format!(
                    "`{name}`: no sample is a body of `{}` in `{}`: add to `sample` where one is found.",
                    shape.definition, shape.contract
                )
            })?;
            (Some(name.clone()), args.to_string())
        }
        Takes::Call(shape) => {
            return Err(format!(
                "`{name}`: no sample is a body of `{}` in `{}`: add to `sample` where one is found.",
                shape.definition, shape.contract
            ));
        }
    };
    let address = endpoint.address.to_string();
    let (method, _) = address.split_once(' ').unwrap();
    Ok(Asked {
        name,
        method: method.to_owned(),
        path,
        key,
        body,
    })
}

/// Returns a body of `shape`, from the samples of the published shapes; none where they hold none.
fn sample(shape: Shape) -> Option<Value> {
    if shape.contract != "commands.json" {
        return None;
    }
    Command::samples()
        .iter()
        .map(|command| serde_json::to_value(command).unwrap())
        .find(|command| command["command"] == shape.definition)
        .map(|command| command["args"].clone())
}

/// What an endpoint answered one request, each time the whole text but the time at which it was sent.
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

/// Returns what is wrong with `answers`, those of the endpoint `name`, each fault as a sentence. The two answers to the other organisation's token are held to every byte of [`REFUSED`] and of its head, whatever the order of the head's lines; the word in them is the one by which the endpoint refuses its own organisation, since a result may be lines, which hold none.
fn faults(name: &str, answers: &Answers) -> Vec<String> {
    let (_, own) = parsed(&answers.own);
    let (_, own_gone) = parsed(&answers.own_gone);
    let body = REFUSED.replace("WORD", own_gone["command"].as_str().unwrap_or_default());
    let refused = format!(
        "HTTP/1.1 404 Not Found\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    let mut faults = Vec::new();
    if UNREAD.iter().any(|code| own["error"]["code"] == *code) {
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

/// Returns the lines of `answer`, its body the one among them that holds the envelope, in one order whatever theirs was.
fn lines(answer: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = answer.split("\r\n").collect();
    lines.sort_unstable();
    lines
}

/// A live token of another organisation is refused at every endpoint that the table declares, in the same bytes at each, before the database is asked anything.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, and the card 1 is created there; the organisation `beta` is made, with a live token of its own, which reads `beta`'s settings; for each row of the table of the endpoints, one request that the endpoint reads is made from the row, at the address of `local` and of what it holds; `beta`'s token sends each, and the card 1 is read; then `local`'s first token sends each; last, the test database is removed, and `beta`'s token sends each again, and then `local`'s.
///
/// Expected behavior:
/// - a request is made for every row of the table, and there is one row at least;
/// - `beta`'s token is live: it reads `beta`'s settings, 200;
/// - it is answered at each endpoint of `local`, with the database and without it, by one refusal, 404 `no_organisation`, in every byte but the time and the word by which the endpoint names itself;
/// - no request of `beta`'s token changed the card 1, which is at its revision 1;
/// - `local`'s own token is refused by no endpoint for the form of the request, so each was refused to `beta`'s for its token alone.
#[tokio::test]
async fn a_live_token_of_another_organisation_is_refused_alike_at_every_endpoint() {
    let test = fresh().await;
    let policy = folder("endpoints every", "OPS", "grace@example.com");
    let server = served(&test, &policy, "every", &[]);
    let (listen, ours) = (server.listen, server.token.clone());
    create(listen, &ours, "create-1", CARD, "fo", "Export the log");
    let theirs = beta(&test, &policy).await;
    let live = settings_of(BETA, listen, &theirs);
    let (mut requests, mut found) = (Vec::new(), Vec::new());
    for endpoint in declared() {
        match asked(endpoint) {
            Ok(request) => requests.push(request),
            Err(missing) => found.push(missing),
        }
    }
    let sent = |token: &str| -> Vec<String> {
        requests
            .iter()
            .map(|request| {
                let headers = by(token, request.key.as_deref());
                answer_text(
                    listen,
                    &request.method,
                    &request.path,
                    &pairs(&headers),
                    &request.body,
                )
            })
            .collect()
    };

    let refused = sent(&theirs);
    let (_, card) = read(listen, &ours, CARD);
    let own = sent(&ours);
    test.remove().await.unwrap();
    let gone = sent(&theirs);
    let own_gone = sent(&ours);
    drop(server);

    let to_theirs = refused.into_iter().zip(gone);
    let to_ours = own.into_iter().zip(own_gone);
    for (request, ((theirs, gone), (own, own_gone))) in requests.iter().zip(to_theirs.zip(to_ours))
    {
        let answers = Answers {
            theirs,
            gone,
            own,
            own_gone,
        };
        found.extend(faults(&request.name, &answers));
    }
    assert_ne!(requests, Vec::<Asked>::new());
    assert_eq!(live.0, 200, "{}", live.1);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(card["result"]["revision"], 1, "{card}");
}

/// A row of the table that asks for what the test cannot make is said, with what to add, and never passed over.
///
/// Scenario: a request is made from the row that reopens a card; then from that row planted with one fault at a time: a path with a part that nothing is held for, a body of a command that has no sample, and a body of another contract under a command's name.
///
/// Expected behavior:
/// - the row as it stands gives a request with its method, its path filled, a key and the sample's arguments;
/// - each planted row gives the sentence of its own fault, which names the endpoint and what to add.
#[test]
fn a_row_that_no_request_is_made_from_is_said() {
    let row = *declared().find(|row| row.act == "reopen").unwrap();
    let mut pooled = row;
    pooled.address.path = "/v1/orgs/{org}/pools/{pool}/{command}";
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
            method: "POST".to_owned(),
            path: "/v1/orgs/local/cards/00000000-0000-4000-8000-000000000001/reopen".to_owned(),
            key: Some("cards.reopen".to_owned()),
            body: r#"{"reason":"The export drops the last line."}"#.to_owned(),
        })
    );
    for (planted, said) in [
        (
            pooled,
            "`cards.reopen`: `HELD` fills no more of its path than `/v1/orgs/local/pools/{pool}/reopen`: make in `local` what the part in braces names, and add its id there.",
        ),
        (
            taking("commands.json", "unheard"),
            "`cards.reopen`: no sample is a body of `unheard` in `commands.json`: add to `sample` where one is found.",
        ),
        (
            taking("pools.json", "reopen"),
            "`cards.reopen`: no sample is a body of `reopen` in `pools.json`: add to `sample` where one is found.",
        ),
    ] {
        assert_eq!(asked(&planted), Err(said.to_owned()));
    }
}

/// An endpoint that answers another organisation's token by anything but the one refusal is found, and so is one whose request was never read.
///
/// Scenario: the answers of an endpoint that names itself `edit` are written out: the one refusal, twice, and for its own organisation a result, as an envelope and as lines, and the refusal of a store that is gone; then each is planted with one fault at a time: the refusal with another status, with a header more, with another sentence and with another endpoint's word; the refusal of a store that is gone, once it is; and, for its own organisation, each refusal of a request for its form or its token.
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
    let (right, own) = (
        of(head, &body),
        of("200 OK", r#"{"ok":true,"command":"edit"}"#),
    );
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
        faults("cards.edit", &answers)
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
        "no_organisation",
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
