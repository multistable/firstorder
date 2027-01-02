// SPDX-License-Identifier: Apache-2.0
//! The one order in which every endpoint of the table reads a request, held at each by requests that break a step of it and every later one: each is refused for the first that it breaks. The whole answer to a request that breaks one alone is the golden file's. The endpoint that a forge calls has another order, since its caller's signature is of the body: it is left out here, and its order is held in the test target `engine`, in `engine/arrivals/received.rs`.

use wire::endpoints::{Asks, Endpoint, LIMIT, Takes, declared};

use super::{filled, shown};
use crate::calls::table::{asked, making};
use crate::calls::{ASKED_FOR, BETA, Length, answer_once_asked, by, pairs, parsed, served};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// A step in which an endpoint reads a request.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// The text of its path.
    Path,
    /// The text of the token that it shows, and its type.
    Token,
    /// The organisation that its path names, which is the token's.
    Organisation,
    /// The id of the pool that its path names.
    Pool,
    /// The turn that its path names, which is the token's attempt's.
    Turn,
    /// Whose the token is, which the program keeps, or whether it has ended, where the token says whose it is.
    Bearer,
    /// The name of the command that its path sends.
    Command,
    /// The command's key.
    Key,
    /// That it makes an object.
    Makes,
    /// Its query.
    Query,
    /// The length that it states of its body.
    Length,
    /// Its body.
    Body,
}

/// What a request sends, which each step that it breaks changes.
struct Sent<'a> {
    /// The organisation that its path names.
    org: &'a str,
    /// The pool that its path names, where it names one.
    pool: &'a str,
    /// The turn that its path names, where it names one.
    turn: &'a str,
    /// The command that its path sends, where it sends one.
    command: &'a str,
    /// Its query, with its `?`.
    query: &'a str,
    /// The token that it shows.
    token: Option<&'a str>,
    /// The key of its command.
    key: Option<&'a str>,
    /// The header by which it says that it makes an object.
    makes: Option<(&'static str, String)>,
    /// Its body.
    body: String,
}

impl Step {
    /// Every step, in the one order.
    const ORDER: [Self; 12] = [
        Self::Path,
        Self::Token,
        Self::Organisation,
        Self::Pool,
        Self::Turn,
        Self::Bearer,
        Self::Command,
        Self::Key,
        Self::Makes,
        Self::Query,
        Self::Length,
        Self::Body,
    ];

    /// Returns how the answer of `endpoint` to a request that breaks this step first opens, its code with it, and what its sentence says; none where the endpoint has no such step.
    fn refusal(self, endpoint: &Endpoint) -> Option<(&'static str, &'static str)> {
        let names = |part: &str| endpoint.address.path.contains(part);
        let (says, has) = match self {
            Self::Path => (
                ("422 bad_request", "is no text of UTF-8"),
                endpoint.names_its_organisation(),
            ),
            Self::Token => (("401 not_signed_in", "shows no token of ours"), true),
            Self::Organisation => (
                ("404 no_organisation", "names no organisation"),
                endpoint.names_its_organisation(),
            ),
            Self::Pool => match endpoint.takes {
                Takes::Make(_) => (("422 bad_ref", "is no object's id"), names("{pool}")),
                Takes::Nothing | Takes::Command(_) | Takes::Call(_) | Takes::Delivery => {
                    (("404 no_pool", "names no pool"), names("{pool}"))
                }
            },
            Self::Turn => (("404 no_turn", "is of another turn"), names("{turn}")),
            Self::Bearer => (("401 token_ended", "ran out at"), true),
            Self::Command => (("422 bad_request", "knows no command"), names("{command}")),
            Self::Key => (
                ("422 bad_key", "holds no key"),
                match endpoint.takes {
                    Takes::Command(_) => true,
                    Takes::Nothing | Takes::Call(_) | Takes::Make(_) | Takes::Delivery => false,
                },
            ),
            Self::Makes => (
                ("422 bad_request", "does not say that it makes an object"),
                making(endpoint.takes).is_some(),
            ),
            Self::Query => (
                ("422 bad_request", "holds a name that the endpoint does not"),
                !endpoint.query.is_empty() || making(endpoint.takes).is_some(),
            ),
            Self::Length => (
                ("422 bad_request", "The body holds more than 262144 bytes"),
                endpoint.takes != Takes::Nothing,
            ),
            Self::Body => (
                ("100 Continue, 422 bad_request", "is no JSON"),
                endpoint.takes != Takes::Nothing,
            ),
        };
        has.then_some(says)
    }

    /// Breaks this step in `sent`, whose endpoint takes a token of the type of `ended`, which has ended.
    fn broken<'a>(self, sent: &mut Sent<'a>, ended: &'a str) {
        match self {
            Self::Path => sent.org = "%FF",
            Self::Token => sent.token = None,
            Self::Organisation => sent.org = BETA,
            Self::Pool => sent.pool = "No_Id",
            Self::Turn => sent.turn = "2",
            Self::Bearer => sent.token = Some(ended),
            Self::Command => sent.command = "frobnicate",
            Self::Key => sent.key = None,
            Self::Makes => sent.makes = None,
            Self::Query => sent.query = "?newer=1",
            Self::Length => sent.body = " ".repeat(LIMIT + 1),
            Self::Body => "no JSON".clone_into(&mut sent.body),
        }
    }
}

/// Returns `answer`, the whole text that an endpoint answered, as its opening, its code with it, and its sentence: `100 Continue, ` where the program asked for the body before it answered, the status and the code.
fn read(answer: &str) -> (String, String) {
    let (opening, last) = match answer.strip_prefix(ASKED_FOR) {
        Some(last) => ("100 Continue, ", last),
        None => ("", answer),
    };
    let (status, refusal) = parsed(last);
    let error = |name: &str| refusal["error"][name].as_str().unwrap().to_owned();
    (
        format!("{opening}{status} {}", error("code")),
        error("message"),
    )
}

/// Every endpoint that takes a token reads a request in one order, and refuses it for the first step that it breaks: the text of its path, its token's text, the organisation that its path names, the id of the pool or the turn that it names, whose the token is and whether it has ended, the command's name, its key, that it makes an object, its query, the length that it states of its body, and its body.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, and a pool `main` is made there; the laptop, the pool and an attempt each have a live token and one that has ended; for each row of the table of the endpoints but those that take no token, and for each step that it has, one request is sent that breaks that step and every later one that the row has, of these: its body is no JSON; the body is a byte longer than the limit, and states so; its query holds a name that none does; it does not say that it makes an object; it has no key; its command is none; its token has ended; its turn is another than its token's; its pool's id is none; its path names the organisation `beta`, which there is none of; it shows no token; its `{org}` is no text of UTF-8. A body is sent once the program asks for it.
///
/// Expected behavior:
/// - `deliveries.receive` alone is left out, since it takes no token;
/// - each is refused for the step that comes first, by that step's status, code and sentence;
/// - the program asks for the body of the one that breaks the last step alone, and of no other;
/// - the endpoint by which a turn sends a command takes ten of the twelve steps, the one that sends a command to a card and the one that makes a pool take nine, each that a pool's runner (of a pool) calls takes seven, and so do a turn host's report and its end, the read of a turn's card takes five, the read of the settings and the end of a token take four, and the read of who calls takes two, the text of its token and whose that is, since its path names nothing.
#[tokio::test]
async fn every_endpoint_refuses_a_request_for_the_first_step_that_it_breaks() {
    let test = fresh().await;
    let policy = folder("endpoints steps", "OPS", "grace@example.com");
    let server = served(&test, &policy, "steps", &[]);
    let (live, ended) = shown(&test, &server.token).await;

    let (mut wrong, mut taken) = (Vec::new(), Vec::new());
    let (left_out, rows): (Vec<_>, Vec<_>) =
        declared().partition(|row| row.asks == Asks::Signature);
    for endpoint in rows {
        let request = asked(endpoint).unwrap();
        let [live, ended] = [&live, &ended].map(|shown| shown.to(request.asks).unwrap());
        let steps: Vec<_> = Step::ORDER
            .into_iter()
            .filter_map(|step| Some((step, step.refusal(endpoint)?)))
            .collect();
        for (at, (first, (opens, says))) in steps.iter().enumerate() {
            let mut sent = Sent {
                org: LOCAL,
                pool: "main",
                turn: "1",
                command: endpoint.act,
                query: "",
                token: Some(live),
                key: request.key.as_deref(),
                makes: making(request.takes),
                body: request.body.clone(),
            };
            for (step, _) in steps[at..].iter().rev() {
                step.broken(&mut sent, ended);
            }
            let path = filled(
                endpoint,
                &[
                    ("{org}", sent.org),
                    ("{pool}", sent.pool),
                    ("{turn}", sent.turn),
                    ("{command}", sent.command),
                ],
            );
            let mut headers = sent.token.map_or_else(Vec::new, |token| by(token, None));
            headers.extend(sent.key.map(|key| ("Idempotency-Key", key.to_owned())));
            headers.extend(sent.makes);
            let answer = answer_once_asked(
                server.listen,
                (&request.method, &(path + sent.query)),
                &pairs(&headers),
                (Length::Stated, &sent.body),
            );
            let (opened, said) = read(&answer);
            if opened != *opens || !said.contains(says) {
                wrong.push(format!("`{}`, {first:?}: {answer}", request.name));
            }
        }
        taken.push((request.name, steps.len()));
    }
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(wrong, Vec::<String>::new());
    let left_out: Vec<String> = left_out.iter().map(|row| row.name()).collect();
    assert_eq!(left_out, ["deliveries.receive"]);
    for held in [
        ("turns.comment", 10),
        ("cards.comment", 9),
        ("pools.make", 9),
        ("pools.runner-claim", 7),
        ("turns.report", 7),
        ("turns.end", 7),
        ("turns.card", 5),
        ("settings.read", 4),
        ("tokens.end", 4),
        ("caller.read", 2),
    ] {
        assert!(taken.contains(&(held.0.to_owned(), held.1)), "{taken:?}");
    }
}
