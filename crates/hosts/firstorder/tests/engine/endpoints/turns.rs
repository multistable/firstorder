// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a turn host, asked over HTTP, on a stand-in for what they hand on: here the read of a turn's card, in what order it reads a request, which turn it takes an address for, and what each of its refusals says to do, and in `told` what a report and an end add to that. The endpoints over the program's own stores are in `engine`, in `turn_endpoints.rs`.

mod told;

use std::future::ready;
use std::net::SocketAddr;
use std::sync::mpsc::{Receiver, Sender, channel};

use access_domain::TokenType;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use flow_api::turn_endpoints;
use flow_application::{
    AttemptBearer, Failure, NoAttempt, NotLive, SignedAttempt, TurnCalls, Untold,
};
use serde_json::{Value, json};
use wire::access::OrganisationId;
use wire::board::TurnCard;
use wire::flow::{Acknowledged, EndCall, HandedOrder, ReportAnswer, ReportCall};
use wire::{Code, Refusal, Sample as _, Time};

use super::refusal;
use crate::asking::{KEY, Known, before_its_body, get, served, token};
use crate::captured::Captured;

/// The card of the attempt that every token here is of, by its id.
const CARD: &str = "00000000-0000-0000-0000-000000000001";

/// A card whose id holds letters, so that it has another text in upper case, by that id.
const LETTERED: &str = "0194f0c2-7a1b-7c3d-8e4f-5a6b7c8d9e0f";

/// The store's time, as the stand-in says it.
const NOW: &str = "2027-01-01T00:30:00Z";

/// The end of a token that lasts a second more.
const LASTS: &str = "2027-01-01T00:30:01Z";

/// What the stand-in does.
#[derive(Clone)]
enum Does {
    /// It answers the card of [`TurnCard::samples`], and a report so that the attempt goes on, by a token anew.
    Answers,
    /// It says that the attempt is not live, for this reason, and answers a report so that the attempt stops.
    IsNotLive(NotLive),
    /// It says that the attempt is live, and refuses the card so.
    Refuses(Box<Refusal>),
    /// It fails so before any attempt is asked for, as it reads the store's time.
    TellsNoTime(Failure),
    /// It fails so as the attempt is asked for.
    Fails(Failure),
}

/// What the turn hosts of one organisation ask, which says each thing that it was asked.
struct Standing {
    /// The organisation.
    organisation: OrganisationId,
    /// What it does.
    does: Does,
    /// Where it says what it was asked.
    asked: Sender<Value>,
}

impl TurnCalls for Standing {
    fn lasting(
        &self,
        signed: SignedAttempt,
    ) -> impl Future<Output = Result<Result<AttemptBearer, NoAttempt>, Failure>> + Send {
        let (org, attempt) = (&self.organisation, signed.attempt_ref());
        self.asked.send(json!([org, "lasting", attempt])).unwrap();
        ready(match &self.does {
            Does::TellsNoTime(failure) => Err(failure.clone()),
            Does::Answers | Does::IsNotLive(_) | Does::Refuses(_) | Does::Fails(_) => {
                Ok(signed.lasting(time(NOW)))
            }
        })
    }

    fn card(
        &self,
        bearer: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<TurnCard, Untold>, Failure>> + Send {
        let org = &self.organisation;
        self.asked.send(json!([org, "card", bearer])).unwrap();
        ready(match &self.does {
            Does::Answers => Ok(Ok(TurnCard::samples().remove(0))),
            Does::IsNotLive(why) => Ok(Err(Untold::NotLive(*why))),
            Does::Refuses(refusal) => Ok(Err(Untold::Refused(refusal.clone()))),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }

    fn order(
        &self,
        _: &AttemptBearer,
    ) -> impl Future<Output = Result<Result<HandedOrder, NotLive>, Failure>> + Send {
        ready(Err(Failure::NoToken))
    }

    fn report(
        &self,
        bearer: &AttemptBearer,
        call: ReportCall,
    ) -> impl Future<Output = Result<ReportAnswer, Failure>> + Send {
        let says = json!([self.organisation, "report", bearer, call]);
        self.asked.send(says).unwrap();
        let [_, anew, stop] = <[ReportAnswer; 3]>::try_from(ReportAnswer::samples()).unwrap();
        ready(match &self.does {
            Does::Answers | Does::Refuses(_) => Ok(anew),
            Does::IsNotLive(_) => Ok(stop),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }

    fn end(
        &self,
        bearer: &AttemptBearer,
        call: &EndCall,
    ) -> impl Future<Output = Result<Acknowledged, Failure>> + Send {
        let says = json!([self.organisation, "end", bearer, call]);
        self.asked.send(says).unwrap();
        ready(match &self.does {
            Does::Answers | Does::IsNotLive(_) | Does::Refuses(_) => Ok(Acknowledged::default()),
            Does::TellsNoTime(failure) | Does::Fails(failure) => Err(failure.clone()),
        })
    }
}

/// Returns the instant that `text` writes.
fn time(text: &str) -> Time {
    serde_json::from_value(json!(text)).unwrap()
}

/// Returns the text of a token of the attempt 1 of the turn 1 of the card [`CARD`], of the organisation `org`, which ends at `ends` and which the key `key` signed, as a claim writes one.
fn shown(org: &str, key: &str, ends: &str) -> String {
    shown_of(CARD, org, key, ends)
}

/// Returns the text of a token of the attempt 1 of the turn 1 of the card `card`, of the organisation `org`, which ends at `ends` and which the key `key` signed, as [`shown`] returns that of [`CARD`]'s.
fn shown_of(card: &str, org: &str, key: &str, ends: &str) -> String {
    let says = json!({ "card": card, "turn": 1, "attempt": 1, "kind": "build", "ends": ends });
    let says = URL_SAFE_NO_PAD.encode(says.to_string());
    let signature = URL_SAFE_NO_PAD.encode([1; 64]);
    format!("fo_attempt_{org}_{key}.{says}.{signature}")
}

/// Returns the token of the attempt that lasts, of the organisation `local`.
fn own() -> String {
    shown("local", KEY, LASTS)
}

/// Returns the token of the attempt that ends as the stand-in is asked, of the organisation `local`.
fn ended() -> String {
    shown("local", KEY, NOW)
}

/// Returns the path of what the turn `turn` is told of its card, the card `card` of the organisation `org`, each as the address writes it.
fn path(org: &str, card: &str, turn: &str) -> String {
    format!("/v1/orgs/{org}/turns/{card}/{turn}/card")
}

/// Serves the endpoints over a stand-in that does `does`, while `asking` asks it at the address that it is handed; and returns what `asking` returns, beside all that the stand-in was asked.
async fn stood<T: Send + 'static>(
    does: Does,
    asking: impl FnOnce(SocketAddr) -> T + Send + 'static,
) -> (T, Vec<Value>) {
    let (asked, said): (_, Receiver<Value>) = channel();
    let endpoints = turn_endpoints(Known::new(), move |organisation: &OrganisationId| {
        Standing {
            organisation: organisation.clone(),
            does: does.clone(),
            asked: asked.clone(),
        }
    });
    let answered = served(endpoints, asking).await;
    (answered, said.try_iter().collect())
}

/// Returns the answer to a request for a turn's card that is refused by an error of `code`, `class` and `message`, with `fix`.
fn refused(code: &str, class: &str, message: &str, fix: &str) -> Value {
    let error = json!({ "code": code, "class": class, "message": message, "retryable": false });
    json!({ "ok": false, "command": "card", "error": error, "fix": fix, "next_actions": [] })
}

/// A turn host is answered the card of the attempt that its token is of, whole but for the text that hides, and what the token says is handed on whole; and no body of its is asked for, since the endpoint takes none.
///
/// Scenario: the card is asked for by a token that lasts a second more, of an attempt of that turn; and again by the head alone of a request that says that a body comes once the server asks for it.
///
/// Expected behavior:
/// - the first is 200, with the card that the stand-in gave as the result, in every field, and none of the two sorts of hidden character that it holds;
/// - each time, the stand-in was asked, for the organisation `local`, whether the token of that attempt lasts, and then for the card of what the token says: its card, its turn, its number, its kind and the token's end;
/// - the second is answered 200, with no body asked for.
#[tokio::test]
async fn a_turn_host_is_answered_the_card_of_its_tokens_attempt() {
    let ((answer, first), asked) = stood(Does::Answers, |listen| {
        let path = path("local", CARD, "1");
        let asks = format!("GET {path}");
        (
            get(listen, &path, Some(&own())),
            before_its_body(listen, &asks, Some(&own())),
        )
    })
    .await;

    let card = json!(TurnCard::samples()[0]).to_string();
    let hidden = ['\u{e0041}', '\u{202e}'];
    assert!(hidden.iter().all(|letter| card.contains(*letter)));
    let card: Value = serde_json::from_str(&card.replace(hidden, "")).unwrap();
    let handed = json!({ "ok": true, "command": "card", "result": card, "next_actions": [] });
    assert_eq!(answer, (200, handed));
    assert_eq!(first, 200);
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    let mut bearer = attempt.clone();
    bearer["kind"] = json!("build");
    bearer["ends"] = json!(LASTS);
    let each = [
        json!(["local", "lasting", attempt]),
        json!(["local", "card", bearer]),
    ];
    assert_eq!(asked, [each.clone(), each].concat());
}

/// An address of another turn than the one whose attempt the token is of is refused in the same words, whatever there is of that turn, so that no answer tells a turn host of one: another card, another turn, a text that is no card's id, a card's key among them, or no turn's number, and the token's own card or turn in any other text than the claim writes.
///
/// Scenario: the card is asked for by the attempt's token at the addresses of the turn 1 of another card, of a card by its key, and of a space; of the turn 1 of the token's own card, whose id is written with no hyphen, in braces and as a URN, and, by a token of a card whose id holds letters, in upper case; and of the turns `2`, `01`, `+1`, `1` and a space, a number that no turn has, and `one`, of the token's own card.
///
/// Expected behavior:
/// - each is 404 `no_turn`, with one sentence and one fix;
/// - the stand-in is asked nothing.
#[tokio::test]
async fn an_address_of_another_turn_than_the_tokens_is_refused_in_the_same_words() {
    let other = "00000000-0000-0000-0000-000000000002";
    let at = |card: &str, turn| (CARD, card.to_owned(), turn);
    let asks = [
        at(other, "1"),
        at("FO-1", "1"),
        at("%20", "1"),
        at(&CARD.replace('-', ""), "1"),
        at(&format!("%7B{CARD}%7D"), "1"),
        at(&format!("urn:uuid:{CARD}"), "1"),
        (LETTERED, LETTERED.to_uppercase(), "1"),
        at(CARD, "2"),
        at(CARD, "01"),
        at(CARD, "+1"),
        at(CARD, "1%20"),
        at(CARD, "99999999999999999999"),
        at(CARD, "one"),
    ];
    let many = asks.len();
    let (answers, asked) = stood(Does::Answers, move |listen| {
        asks.map(|(of, card, turn)| {
            let shown = shown_of(of, "local", KEY, LASTS);
            get(listen, &path("local", &card, turn), Some(&shown))
        })
    })
    .await;

    let answer = refused(
        "no_turn",
        "not_found",
        "The address is of another turn than the one whose attempt the request's token is of, or writes that turn's card or its number in another text than the attempt's claim gave.",
        "Name in the address the turn whose attempt the token is of: its card by the card's id, and the turn by its number, both as the attempt's claim gave them.",
    );
    assert_eq!(answers.to_vec(), vec![(404, answer); many]);
    assert_eq!(asked, Vec::<Value>::new());
}

/// A request that shows no live token of an attempt is refused by one answer for each reason: it shows no token of an attempt that the program signed; its token is of another organisation than the address's, whatever text that is; or its token has ended.
///
/// Scenario: the card is asked for with no token, with a text that is none of ours, by the tokens of a laptop, a pool and an automation of `local`, and by a token of the attempt that another key signed; by the attempt's own at the address of `beta`, and at addresses whose organisation is no id, `No-Id` and a space; and by one that ends at the store's time.
///
/// Expected behavior:
/// - each of the first six is 401 `not_signed_in`, each of the next three 404 `no_organisation`, and the last 401 `token_ended`, with one sentence and one fix for each code;
/// - the stand-in is asked whether the last lasts, and nothing else.
#[tokio::test]
async fn a_request_that_shows_no_live_token_of_an_attempt_is_refused_by_one_answer_for_each_reason()
{
    let of = |r#type| Some(token(r#type, "local", 1).written().to_owned());
    let another = "another-key-of-the-tests-0123456789abcdefgh";
    let asks = [
        ("local", None),
        ("local", Some("fo_attempt_not-a-token".to_owned())),
        ("local", of(TokenType::Laptop)),
        ("local", of(TokenType::Pool)),
        ("local", of(TokenType::Automation)),
        ("local", Some(shown("local", another, LASTS))),
        ("beta", Some(own())),
        ("No-Id", Some(own())),
        ("%20", Some(own())),
        ("local", Some(ended())),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen| {
        asks.map(|(org, shown)| get(listen, &path(org, CARD, "1"), shown.as_deref()))
    })
    .await;

    let unknown = refused(
        "not_signed_in",
        "unauthenticated",
        "The request shows no token of ours that this endpoint takes and the program keeps.",
        "Send the request with the token that the attempt's claim handed, whose text begins with `fo_attempt_`.",
    );
    let elsewhere = refused(
        "no_organisation",
        "not_found",
        "The address names no organisation of the caller's.",
        "Name the organisation that the token is of, which the token's own text names after its type.",
    );
    let ended = refused(
        "token_ended",
        "unauthenticated",
        "The request's token has ended.",
        "End what runs the attempt: the answer to a report gives another token only before the one that it shows has ended.",
    );
    let mut expected = vec![(401, unknown); 6];
    expected.extend(vec![(404, elsewhere); 3]);
    expected.push((401, ended));
    assert_eq!(answers.to_vec(), expected);
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    assert_eq!(asked, [json!(["local", "lasting", attempt])]);
}

/// A request that breaks two steps at once is refused by the step that comes first: its token's organisation; its token's signature; the turn of its address; its token's end; and then its attempt, which alone is not live.
///
/// Scenario: a turn's card is asked for at the address of `beta`, by a token of `local` that another key signed; at the address of the turn 2, by the same; at the address of the turn 2, by the attempt's token that has ended; and at the address of the turn 1, by that token, over a stand-in that says that the attempt was stopped.
///
/// Expected behavior:
/// - the four are 404 `no_organisation`, 401 `not_signed_in`, 404 `no_turn` and 401 `token_ended`;
/// - the stand-in is asked whether the last one's token lasts, and nothing else.
#[tokio::test]
async fn a_request_of_a_turn_host_that_breaks_two_steps_is_refused_by_the_first() {
    let unsigned = shown(
        "local",
        "another-key-of-the-tests-0123456789abcdefgh",
        LASTS,
    );
    let asks = [
        ("beta", "1", unsigned.clone()),
        ("local", "2", unsigned),
        ("local", "2", ended()),
        ("local", "1", ended()),
    ];
    let (answers, asked) = stood(Does::IsNotLive(NotLive::Stopped), move |listen| {
        asks.map(|(org, turn, shown)| refusal(&get(listen, &path(org, CARD, turn), Some(&shown))))
    })
    .await;

    let expected = [
        (404, "no_organisation"),
        (401, "not_signed_in"),
        (404, "no_turn"),
        (401, "token_ended"),
    ];
    let expected = expected.map(|(status, code)| (status, json!(code), json!(false)));
    assert_eq!(answers, expected);
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    assert_eq!(asked, [json!(["local", "lasting", attempt])]);
}

/// An attempt that is not live is refused by one code, whose `reason` names why, and by a fix that has whoever runs the turn host end what runs the attempt.
///
/// Scenario: the card is asked for over a stand-in that says that the attempt is gone, then over one that says that it was stopped, and then over one that says that its claim lapsed.
///
/// Expected behavior:
/// - each is 409 `not_live`, which is not to be asked again, with the sentence and the `reason` of its own that this test writes out, and one fix.
#[tokio::test]
async fn each_reason_why_an_attempt_is_not_live_is_answered_by_its_name() {
    let mut answers = Vec::new();
    for why in [NotLive::Gone, NotLive::Stopped, NotLive::Lapsed] {
        let (answer, _) = stood(Does::IsNotLive(why), |listen| {
            get(listen, &path("local", CARD, "1"), Some(&own()))
        })
        .await;
        answers.push(answer);
    }

    let expected = [
        (
            "gone",
            "The attempt that the request's token is of is gone.",
        ),
        (
            "stopped",
            "The attempt that the request's token is of was stopped.",
        ),
        (
            "lapsed",
            "The claim of the attempt that the request's token is of lapsed.",
        ),
    ]
    .map(|(reason, message)| {
        let fix = "End what runs the attempt: an attempt that is no longer live never is again.";
        let mut answer = refused("not_live", "conflict", message, fix);
        answer["error"]["reason"] = json!(reason);
        (409, answer)
    });
    assert_eq!(answers, expected);
}

/// A request whose store does not answer in time is refused so that it is asked again, whether the store failed as the token's end was judged or as the attempt was asked for, since nothing is written either way; and any other failure is the program's own, which says its code and nothing more, and that one alone is a log line.
///
/// Scenario: the card is asked for over a stand-in whose store is busy as its time is read, then over one whose store is busy as the attempt is asked for, and then over one whose store holds what does not read.
///
/// Expected behavior:
/// - the first two are 503 `busy`, which may be asked again, in one sentence, true of both, which says what the store did not say in time and that nothing was done;
/// - the third is 500 `bug`, for the reason `flow_corrupt`, and says nothing of what does not read;
/// - the log holds one line, at `error`, of the third, with the organisation `local`, the endpoint and the code.
#[tokio::test]
async fn a_turn_hosts_request_whose_store_is_busy_is_answered_so_that_it_is_asked_again() {
    let logged = Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_target(false)
            .with_writer(kept)
            .finish()
    });
    let corrupt = flow_ports::Failure::Corrupt("Tapirwords".to_owned());
    let mut answers = Vec::new();
    for does in [
        Does::TellsNoTime(Failure::Board(board_application::Failure::Lost)),
        Does::Fails(Failure::Flow(flow_ports::Failure::Busy)),
        Does::Fails(Failure::Flow(corrupt)),
    ] {
        let (answer, _) = stood(does, |listen| {
            get(listen, &path("local", CARD, "1"), Some(&own()))
        })
        .await;
        answers.push(answer);
    }

    let refusals: Vec<_> = answers.iter().map(refusal).collect();
    let busy = (503, json!("busy"), json!(true));
    let bug = (500, json!("bug"), json!(false));
    assert_eq!(refusals, [busy.clone(), busy, bug]);
    let said = "The store did not answer in time, or the connection to it went, before it said that the token lasts and its attempt is live, so nothing that the request asks was done.";
    for (_, answer) in &answers[..2] {
        assert_eq!(answer["error"]["message"], said);
    }
    let (_, failed) = &answers[2];
    assert_eq!(failed["error"]["reason"], "flow_corrupt", "{failed}");
    assert!(!failed.to_string().contains("Tapirwords"), "{failed}");
    let lines = logged.lines();
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let line = json!({"level": "ERROR", "event": "http.request", "outcome": "failed", "org": "local", "endpoint": "GET /v1/orgs/{org}/turns/{card}/{turn}/card", "code": "flow_corrupt"});
    assert_eq!(lines, [line]);
}

/// A card that the board refuses is answered in the board's words, with a fix that whoever runs the turn host can follow; and a failure of a store's by its code alone.
///
/// Scenario: the card is asked for over a stand-in that refuses it as busy, as a card that holds what a newer program wrote, as one that is not there, and as one of whose lines a store read what does not read.
///
/// Expected behavior:
/// - the first is 503 `busy`, to be asked again, the second 409 `newer_card`, to be asked once the server is newer, and the third 404 `no_card`, to be reported, each in the refusal's own sentence;
/// - the last is 500 `bug`, for the reason `board_corrupt`, and says nothing of what does not read.
#[tokio::test]
async fn a_card_that_the_board_refuses_is_answered_in_its_words_with_a_fix() {
    let again = "Make the same request again once the store answers.";
    let newer = "Ask again once the server runs a program as new as the one that wrote what the refusal names.";
    let report = "Report the refusal, with the request that met it.";
    let refusals = [
        (Code::Busy, 503, again),
        (Code::NewerCard, 409, newer),
        (Code::NoCard, 404, report),
        (Code::Bug, 500, report),
    ];
    let mut answers = Vec::new();
    for (code, ..) in refusals {
        let mut refusal = Refusal::new(code, "Tapirwords.");
        if code == Code::Bug {
            refusal = refusal.with_reason("board_corrupt");
        }
        let (answer, _) = stood(Does::Refuses(Box::new(refusal)), |listen| {
            get(listen, &path("local", CARD, "1"), Some(&own()))
        })
        .await;
        answers.push(answer);
    }

    let (_, failed) = answers.last().unwrap();
    let failure = "The request was not answered: it failed as `board_corrupt`.";
    assert_eq!(failed["error"]["message"], failure);
    for ((status, answer), (code, expected, fix)) in answers.iter().zip(refusals) {
        assert_eq!(
            (*status, &answer["error"]["code"]),
            (expected, &json!(code))
        );
        assert_eq!(answer["fix"], fix);
        if code != Code::Bug {
            assert_eq!(answer["error"]["message"], "Tapirwords.");
        }
    }
}
