// SPDX-License-Identifier: Apache-2.0
//! A delivery (of the forge) sent over HTTP to landing's endpoint, over the program's own stores: whose inbox keeps it, what of it is kept, which of two broken steps answers it, and what a store that fails leaves. Each is signed as GitHub signs one. What the endpoint answers of each thing that may become of a delivery is held in its own crate's tests, and the engine's taking of a kept one in `delivered`.

use std::future::ready;

use access_application::{App, Failure, Installation, Routes};
use access_infrastructure::PostgresRoutes;
use axum::Router;
use board_infrastructure::PostgresStore as BoardStore;
use board_infrastructure::testing::bound_to;
use board_ports::{Arrival, ArrivalKind, Inbox as _, Store as _};
use landing_application::ReceivingParts;
use landing_infrastructure::deliveries::Secret;
use pg::Transaction;
use serde_json::{Value, json};
use wire::Open;
use wire::access::OrganisationId;
use wire::landing::DeliveryArrival;

use super::delivered::{body, github};
use super::taken;
use crate::asking::{posted, served, stating};
use crate::captured::Captured;
use crate::engine::claims::answered::inbox;
use crate::engine::{Both, at, card, micros};
use crate::policy::policy;
use crate::signed::{Header, SHARED, heading, named, signature};

/// The path at which the app at GitHub sends its deliveries.
const GITHUB: &str = "/v1/deliveries/github";

/// One byte past the most that a delivery's body may hold.
const PAST: usize = 2_097_153;

/// Keeps three organisations, each with a route of an installation of the app at GitHub: `acme` with 1, `beta` with 2, and `gamma`, which was removed, with 3.
const ROUTED: &str = "INSERT INTO organisations (id, made, removed)
        VALUES ('acme', now(), NULL), ('beta', now(), NULL), ('gamma', now(), now());
    INSERT INTO routes (app, installation, organisation)
        VALUES ('github', '1', 'acme'), ('github', '2', 'beta'), ('github', '3', 'gamma')";

/// A delivery as a test sends it: its headers and its body.
type Delivery = (Vec<Header>, String);

/// Routes that each fail so.
struct Failing(Failure);

impl Routes for Failing {
    fn route(
        &self,
        _: &Installation,
    ) -> impl Future<Output = Result<Option<OrganisationId>, Failure>> + Send {
        ready(Err(self.0.clone()))
    }
}

impl Both {
    /// Keeps an arrival in the organisation's inbox in a unit that is not finished, and returns the unit: until it is dropped, no other keeps one there.
    async fn keeping(&self) -> Transaction {
        let delivery = DeliveryArrival {
            event: "issue_comment".parse().unwrap(),
            body: "{}".to_owned(),
        };
        let arrival = Arrival::of_delivery("held", delivery, None).unwrap();
        let board = self.board(10);
        let unit = board.begin().await.unwrap();
        board.keep_arrivals(unit, &[arrival]).await.unwrap()
    }
}

/// Returns the endpoint over the stores of `both`, and `routes`.
fn endpoint(both: &Both, routes: impl Routes + 'static) -> Router {
    let database = both.empty.database().clone();
    landing_api::endpoint(Some(ReceivingParts {
        app: App::GitHub,
        deliveries: Secret::new(SHARED.to_owned()).unwrap(),
        routes,
        inbox: move |organisation: &OrganisationId| {
            let bound = bound_to(database.clone(), organisation);
            BoardStore::new(bound.fixed(micros(10)))
        },
    }))
}

/// Returns the endpoint over the stores of `both`, with its own routes.
fn own(both: &Both) -> Router {
    endpoint(both, PostgresRoutes::new(both.empty.database().clone()))
}

/// Sends each of `deliveries`, in order, to `endpoint`, and returns the status of each answer with what became of the delivery, or with the refusal's code.
async fn sent(endpoint: Router, deliveries: Vec<Delivery>) -> Vec<(u16, Value)> {
    served(endpoint, move |listen| {
        let send = |(headers, body): &Delivery| said(posted(listen, GITHUB, headers, body));
        deliveries.iter().map(send).collect()
    })
    .await
}

/// Returns the status of an answer with what it says became of the delivery, or with the refusal's code.
fn said((status, mut answer): (u16, Value)) -> (u16, Value) {
    let word = if status == 200 {
        "/result/outcome"
    } else {
        "/error/code"
    };
    (status, answer.pointer_mut(word).unwrap().take())
}

/// Begins to keep what this test's thread logs at `info` and above, each line with its level and its fields alone.
fn listening() -> Captured {
    Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_target(false)
            .with_writer(kept)
            .finish()
    })
}

/// Returns each line of `logged` that is of a delivery, in order.
fn lines(logged: &Captured) -> Vec<Value> {
    logged
        .lines()
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        // The driver writes a line of its own, with no event, where a statement is slow.
        .filter(|line: &Value| line["event"].is_string() && line["event"] != "pg.connection")
        .collect()
}

/// Returns the body that says that pull 1 was commented on, for the installation `installation`.
fn comment(installation: u64) -> Value {
    let mut said = body("created");
    said["installation"] = json!({ "id": installation });
    said
}

/// Returns the delivery `id` of a comment whose body is `body`, whole.
fn commented(id: &str, body: &str) -> Delivery {
    (heading(id, "issue_comment", body), body.to_owned())
}

/// Returns the arrival that keeps a comment whose body is `body`.
fn kept(body: &str) -> (Open<ArrivalKind>, Value) {
    let arrival = json!({ "event": "issue_comment", "body": body });
    (Open::Known(ArrivalKind::Delivery), arrival)
}

/// Returns what each of the inboxes of `acme`, `beta` and `gamma` holds.
async fn inboxes(both: &mut Both) -> [Vec<(Open<ArrivalKind>, Value)>; 3] {
    let mut held = Vec::new();
    for name in ["acme", "beta", "gamma"] {
        both.within(name);
        held.push(inbox(both).await);
    }
    held.try_into().unwrap()
}

/// A delivery is kept once, in the inbox of the organisation whose installation it names, with its event and its body character by character, and in no other; and nothing is kept of one whose installation is no active organisation's, which is refused so that it may be sent again.
///
/// Scenario: a delivery that names a pull is sent for the installation of `acme`, its body written with spaces and an escape that no writer of JSON here writes; again, under the same id; the same id for that of `beta`; the first body once more, under another id; and one for the installation of `gamma`, which was removed, and one for an installation that no organisation has.
///
/// Expected behavior:
/// - each of the first four is answered that it was kept, and each of the last two is 503 `no_route`;
/// - `acme`'s inbox holds the body twice, once for each id, as it was sent; `beta`'s holds its own once, and `gamma`'s nothing.
#[tokio::test]
async fn a_delivery_is_kept_once_for_the_organisation_of_its_installation_alone() {
    let mut both = Both::create().await;
    both.empty.kept(ROUTED).await.unwrap();
    let own_words = comment(1).to_string().replacen(
        r#"{"action":"created""#,
        "{ \"action\" :\t\"cre\\u0061ted\"",
        1,
    );
    let betas = comment(2).to_string();

    let answers = sent(
        own(&both),
        vec![
            commented("a", &own_words),
            commented("a", &own_words),
            commented("a", &betas),
            commented("b", &own_words),
            commented("c", &comment(3).to_string()),
            commented("d", &comment(9).to_string()),
        ],
    )
    .await;
    let held = inboxes(&mut both).await;
    both.remove().await;

    let kept_so = || (200, json!("kept"));
    let no_route = || (503, json!("no_route"));
    let expected = [
        kept_so(),
        kept_so(),
        kept_so(),
        kept_so(),
        no_route(),
        no_route(),
    ];
    assert_eq!(answers, expected);
    let acmes = vec![kept(&own_words), kept(&own_words)];
    assert_eq!(held, [acmes, vec![kept(&betas)], vec![]]);
}

/// Nothing is kept of a delivery that the engine would do nothing with, or that nobody proves is the forge's: one that names no pull or no installation, one whose body does not read, and one whose signature is missing or is not the forge's. Of one that does not read, the log says which field is at fault.
///
/// Scenario: nine deliveries are sent for the installation of `acme`: a commit's status; a push with no sender; one of an event that the program does not read, whose body names a pull; a comment that names no installation; a pull's opening whose body leaves out the pull; a comment whose installation has no number; one whose body is no JSON; and a comment with no signature, and one signed with another secret.
///
/// Expected behavior:
/// - each of the first four is answered that it names no pull, the next three that they do not read, and the last two are 401 `not_signed_in`;
/// - no inbox holds anything;
/// - at `info` and above the log holds nothing of the first four; of the next three a line each at `warn`: the first with `acme` and the path of the pull's number, the second with that of the installation's and no organisation, and the third with neither; and of the last two a line each at `info`, by the refusal's code.
#[tokio::test]
async fn nothing_is_kept_of_a_delivery_that_nothing_would_act_on() {
    let mut both = Both::create().await;
    both.empty.kept(ROUTED).await.unwrap();
    let whole = comment(1).to_string();
    let as_event = |event: &str, body: String| (heading("a", event, &body), body);
    let mut nobodys = comment(1);
    nobodys["installation"] = Value::Null;
    let mut pulls = comment(1);
    pulls["action"] = json!("opened");
    pulls["pull_request"] = Value::Null;
    let status = json!({
        "sha": "4b825dc642cb6eb9a060e54bf8d69288fbee4904", "context": "tests", "state": "success",
        "repository": pulls["repository"], "sender": pulls["sender"], "installation": {"id": 1},
    });
    let push = json!({
        "ref": "refs/heads/main", "before": status["sha"], "after": status["sha"],
        "repository": pulls["repository"], "installation": {"id": 1},
    });
    let mut numberless = comment(1);
    numberless["installation"] = json!({});
    let unsigned = named("a", "issue_comment");
    let mut elsewhere = unsigned.clone();
    elsewhere.push(signature("told to others", &whole));
    let logged = listening();

    let answers = sent(
        own(&both),
        vec![
            as_event("status", status.to_string()),
            as_event("push", push.to_string()),
            as_event("star", whole.clone()),
            commented("a", &nobodys.to_string()),
            as_event("pull_request", pulls.to_string()),
            commented("a", &numberless.to_string()),
            commented("a", "no JSON"),
            (unsigned, whole.clone()),
            (elsewhere, whole),
        ],
    )
    .await;
    let held = inboxes(&mut both).await;
    both.remove().await;

    let expected = [
        (200, "no_pull"),
        (200, "no_pull"),
        (200, "no_pull"),
        (200, "no_pull"),
        (200, "unreadable"),
        (200, "unreadable"),
        (200, "unreadable"),
        (401, "not_signed_in"),
        (401, "not_signed_in"),
    ];
    assert_eq!(
        answers,
        expected.map(|(status, word)| (status, json!(word)))
    );
    assert_eq!(held, [vec![], vec![], vec![]]);
    let line = |level: &str, outcome: &str| json!({ "level": level, "event": "landing.delivery", "outcome": outcome });
    let mut pullless = line("WARN", "unreadable");
    pullless["org"] = json!("acme");
    pullless["field"] = json!("pull_request.number");
    let mut nobodys = line("WARN", "unreadable");
    nobodys["field"] = json!("installation.id");
    let mut refused = line("INFO", "refused");
    refused["code"] = json!("not_signed_in");
    assert_eq!(
        lines(&logged),
        [
            pullless,
            nobodys,
            line("WARN", "unreadable"),
            refused.clone(),
            refused,
        ]
    );
}

/// A delivery that breaks two steps is answered by the step that comes first: the app that its path names; its length; its signature; its id and its event; its body's envelope; the organisation of its installation; whether it names a pull; and the length of its id, which the inbox keeps up to 246 characters of.
///
/// Scenario: each of these is sent, the two steps that it breaks in the order just given: to no such app, too long; too long, and unsigned; unsigned, and no JSON; unsigned, with no id; signed with no id, and no JSON; signed with no event, and no JSON; naming an installation without its number, and no pull; for an installation that no organisation has, naming no pull; for that of `acme`, naming no pull, with an id of 247 characters; and one that breaks the last step alone, and one that breaks none, with an id of 246.
///
/// Expected behavior:
/// - each is answered as its first broken step is, and the last is kept, alone.
#[tokio::test]
async fn a_delivery_that_breaks_two_steps_is_answered_by_the_first() {
    let mut both = Both::create().await;
    both.empty.kept(ROUTED).await.unwrap();
    let (whole, nobodys) = (comment(1).to_string(), comment(9).to_string());
    let mut numberless = comment(1);
    numberless["installation"] = json!({});
    let numberless = numberless.to_string();
    let star = |id: &str, body: &str| (heading(id, "star", body), body.to_owned());
    let signed = signature(SHARED, "no JSON");
    let [id, event] = named("a", "star").try_into().unwrap();
    let (longest, longer) = ("a".repeat(246), "a".repeat(247));
    let deliveries = vec![
        (vec![id.clone(), event.clone()], "no JSON".to_owned()),
        (vec![event.clone()], "{}".to_owned()),
        (vec![event, signed.clone()], "no JSON".to_owned()),
        (vec![id, signed], "no JSON".to_owned()),
        star("a", &numberless),
        star("a", &nobodys),
        star(&longer, &whole),
        commented(&longer, &whole),
        commented(&longest, &whole),
    ];

    let mut answers = served(own(&both), |listen| {
        ["/v1/deliveries/gitlab", GITHUB]
            .map(|path| said(stating(listen, &format!("POST {path}"), None, PAST)))
            .to_vec()
    })
    .await;
    answers.extend(sent(own(&both), deliveries).await);
    let held = inboxes(&mut both).await;
    both.remove().await;

    let expected = [
        (404, "no_object"),
        (422, "bad_request"),
        (401, "not_signed_in"),
        (401, "not_signed_in"),
        (422, "bad_request"),
        (422, "bad_request"),
        (200, "unreadable"),
        (503, "no_route"),
        (200, "no_pull"),
        (422, "bad_request"),
        (200, "kept"),
    ];
    assert_eq!(
        answers,
        expected.map(|(status, word)| (status, json!(word)))
    );
    assert_eq!(held, [vec![kept(&whole)], vec![], vec![]]);
}

/// A store that fails is answered so that the forge may be asked to send the delivery again where the failure may pass, and as the program's own failure otherwise, by its code alone; and the delivery is kept once the store stands.
///
/// Scenario: a delivery for `acme` is sent over routes that are busy; over routes that do not read; over the program's own while another unit keeps an arrival of `acme`'s and has not ended; over them while the database lacks the table of the arrivals; and over them as they are.
///
/// Expected behavior:
/// - the first and the third are 503 `busy`, the second and the fourth 500 `bug`, and the last is answered that it was kept;
/// - the log holds a line for each but the last: the two busy ones at `info`, by the store's code, and the two others at `error`, as every request that the program failed;
/// - `acme`'s inbox holds the delivery once.
#[tokio::test]
async fn a_store_that_fails_keeps_nothing_and_the_delivery_may_be_sent_again() {
    let mut both = Both::create().await;
    both.empty.kept(ROUTED).await.unwrap();
    both.within("acme");
    let whole = comment(1).to_string();
    let logged = listening();
    let delivery = || vec![commented("a", &whole)];
    let mut answers = Vec::new();

    for failure in [
        Failure::Busy,
        Failure::Corrupt("The route does not read.".to_owned()),
    ] {
        answers.extend(sent(endpoint(&both, Failing(failure)), delivery()).await);
    }
    let held = both.keeping().await;
    answers.extend(sent(own(&both), delivery()).await);
    drop(held);
    for (before, after) in [
        (
            "ALTER TABLE inbox RENAME TO hidden",
            "ALTER TABLE hidden RENAME TO inbox",
        ),
        ("SELECT", "SELECT"),
    ] {
        both.empty.kept(before).await.unwrap();
        answers.extend(sent(own(&both), delivery()).await);
        both.empty.kept(after).await.unwrap();
    }
    let kept_alone = inbox(&both).await;
    both.remove().await;

    let expected = [
        (503, "busy"),
        (500, "bug"),
        (503, "busy"),
        (500, "bug"),
        (200, "kept"),
    ];
    assert_eq!(
        answers,
        expected.map(|(status, word)| (status, json!(word)))
    );
    assert_eq!(kept_alone, [kept(&whole)]);
    let busy = |code| json!({ "level": "INFO", "event": "landing.delivery", "outcome": "refused", "code": code });
    let failed = |code| {
        let endpoint = "POST /v1/deliveries/{app}";
        json!({ "level": "ERROR", "event": "http.request", "outcome": "failed", "endpoint": endpoint, "code": code })
    };
    assert_eq!(
        lines(&logged),
        [
            busy("access_busy"),
            failed("access_corrupt"),
            busy("board_busy"),
            failed("board_corrupt"),
        ]
    );
}

/// A delivery that the endpoint kept brings due the reading of the cards of its installation's organisation, and of no other organisation's, though another's card is linked to the same pull.
///
/// Scenario: `acme` and `beta` each have a card linked to pull 1, which was read at 10 s, open. A delivery that says that pull 1 was commented on is sent for `acme`'s installation, and the engine takes at 20 s in `acme`, and then in `beta`.
///
/// Expected behavior:
/// - the engine takes the arrival 1 in `acme`, whose card's reading is due at 80 s;
/// - it finds nothing in `beta`, whose card's reading is due at 910 s, as it was.
#[tokio::test]
async fn a_delivery_brings_due_the_reading_of_its_installations_organisation_alone() {
    let mut both = Both::create().await;
    both.empty.kept(ROUTED).await.unwrap();
    let lease = both.hold(0, None).await.unwrap().number;
    for name in ["acme", "beta"] {
        both.within(name);
        both.keep(&policy()).await;
        both.reading(lease, &[1]).await;
    }

    let answers = sent(own(&both), vec![commented("a", &comment(1).to_string())]).await;
    let landing = github();
    let mut seen = Vec::new();
    for name in ["acme", "beta"] {
        both.within(name);
        let took = both.hears(20, lease, &landing).await;
        seen.push((took, both.readings().await));
    }
    both.remove().await;

    assert_eq!(answers, [(200, json!("kept"))]);
    let due = |seconds| vec![(card(1), at(seconds))];
    let nothing = flow_application::Taking::Nothing;
    assert_eq!(seen, [(Ok(taken(1)), due(80)), (Ok(nothing), due(910))]);
}
