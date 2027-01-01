// SPDX-License-Identifier: Apache-2.0
//! What a turn host tells, a report and an end, asked over HTTP on the stand-in of the read of a turn's card: what each hands on, when its body is read and what of it is refused, and what a store that fails is answered as.

use flow_application::{Failure, NotLive};
use serde_json::{Value, json};
use wire::Sample as _;
use wire::flow::{EndCall, ReportCall};

use super::super::{LIMIT, refusal};
use super::{CARD, Does, LASTS, ended, own, stood};
use crate::asking::{before_its_body, post, stating};

/// Returns what a turn host tells by each of the two endpoints, by its name, as a body that the endpoint takes.
fn told() -> [(&'static str, Value); 2] {
    [
        ("report", json!(ReportCall::samples()[1])),
        ("end", json!(EndCall::samples()[0])),
    ]
}

/// Returns the path by which `act` is told of the turn `turn` of the card [`CARD`], in the organisation `local`.
fn path(turn: u32, act: &str) -> String {
    format!("/v1/orgs/local/turns/{CARD}/{turn}/{act}")
}

/// Returns what the stand-in is asked as it judges whether the token of the attempt lasts.
fn lasting() -> Value {
    let attempt = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    json!(["local", "lasting", attempt])
}

/// A report and an end are each handed on whole, with what the token says, and answered in the envelope that every command answers, whether the attempt is live or not: neither is refused for that, since they are how the program hears that what it asked to go went.
///
/// Scenario: a report that says what the turn does, and an end that names a line (of the log), are each told of the attempt by its token, over a stand-in that answers as for a live attempt, whose report's answer gives a token anew, and then over one that says that the attempt was stopped.
///
/// Expected behavior:
/// - each is 200: a report's result says to go on and gives the token, and then says to stop and gives none, and an end's is empty both times;
/// - each time, the stand-in was asked whether the token lasts, and then handed the body as it was sent, for the attempt, the kind and the end that the token says.
#[tokio::test]
async fn what_a_turn_host_tells_is_handed_on_whole_whether_its_attempt_is_live_or_not() {
    let mut seen = Vec::new();
    for does in [Does::Answers, Does::IsNotLive(NotLive::Stopped)] {
        let asking = stood(does, |listen| {
            told().map(|(act, body)| post(listen, &path(1, act), Some(&own()), &body.to_string()))
        });
        seen.push(asking.await);
    }

    let mut bearer = json!({ "card": CARD, "turn": 1, "attempt": 1 });
    bearer["kind"] = json!("build");
    bearer["ends"] = json!(LASTS);
    let asked: Vec<Value> = told()
        .into_iter()
        .flat_map(|(act, body)| [lasting(), json!(["local", act, bearer, body])])
        .collect();
    let results = [
        [
            json!({ "stop": false, "attempt_token": "another-attempt-token" }),
            json!({}),
        ],
        [json!({ "stop": true }), json!({})],
    ];
    let expected = results.map(|[report, end]| {
        let answers = [("report", report), ("end", end)].map(|(name, result)| {
            let answer =
                json!({ "ok": true, "command": name, "result": result, "next_actions": [] });
            (200, answer)
        });
        (answers, asked.clone())
    });
    assert_eq!(seen, expected);
}

/// A report and an end are each refused by the first step that they break: the turn of the address; the token's end; and then the body, before the attempt is asked for. So nothing of a body is asked for before the token was seen to last.
///
/// Scenario: over a stand-in that says that the attempt was stopped, each is told with the words `no JSON`: of the turn 2 by a token that has ended, of the turn 1 by that token, and of the turn 1 by one that lasts. Then the head alone of each is sent, which says that its body comes once the server asks for it, of the same turns by the same tokens.
///
/// Expected behavior:
/// - the three are 404 `no_turn`, 401 `token_ended` and 422 `bad_request`;
/// - of the heads, the first two are answered so with no body asked for, and the third is asked for its body;
/// - the stand-in is asked whether each token but those of the turn 2 lasts, and nothing else.
#[tokio::test]
async fn what_a_turn_host_tells_is_refused_by_the_first_step_that_it_breaks() {
    let does = Does::IsNotLive(NotLive::Stopped);
    let (answers, asked) = stood(does, |listen| {
        told().map(|(act, _)| {
            [(2, ended()), (1, ended()), (1, own())].map(|(turn, shown)| {
                let path = path(turn, act);
                let refused = post(listen, &path, Some(&shown), "no JSON");
                let first = before_its_body(listen, &format!("POST {path}"), Some(&shown));
                (refusal(&refused), first)
            })
        })
    })
    .await;

    let each = [
        (404, "no_turn", 404),
        (401, "token_ended", 401),
        (422, "bad_request", 100),
    ]
    .map(|(status, code, first)| ((status, json!(code), json!(false)), first));
    assert_eq!(answers, [each.clone(), each]);
    assert_eq!(asked, vec![lasting(); 8]);
}

/// A body that is not what a report or an end takes is refused before it is handed on, with a fix that names the contract: one that is no JSON, one with none of its fields, a spend below zero, a text of what the turn does that is empty or longer than 200 characters, and an ending that is no turn host's to say, `lost` among them. One that holds a NUL character, and one past the limit, are each refused by a code or a fix of its own.
///
/// Scenario: each of these is told, of the attempt by its token: of a report, what the turn does as no character and as 201 letters of two bytes each; of an end, the endings `lost` and `vanished`; then a body with a NUL character in a field that neither knows; a stated length of one byte past the limit, and nothing of the body; and last a body that is taken, and spaces after it up to the limit.
///
/// Expected behavior:
/// - each but the last is 422, `holds_nul` for the NUL character and `bad_request` for the others, with its fix;
/// - the last alone is 200, and handed on.
#[tokio::test]
async fn a_body_that_is_not_what_a_turn_host_tells_is_refused_before_it_is_handed_on() {
    let (answers, asked) = stood(Does::Answers, |listen| {
        told().map(|(act, body)| {
            let with = |field: &str, value: Value| {
                let mut body = body.clone();
                body[field] = value;
                body.to_string()
            };
            let of_its_own = if act == "report" {
                ["", &"\u{e9}".repeat(201)].map(|doing| with("doing", json!(doing)))
            } else {
                ["lost", "vanished"].map(|how| with("how", json!(how)))
            };
            let [one, two] = of_its_own;
            let filled = body.to_string() + &" ".repeat(LIMIT - body.to_string().len());
            let path = path(1, act);
            let mut answers = [
                "no JSON".to_owned(),
                "{}".to_owned(),
                with("spend", json!({ "usd_micros": -1 })),
                one,
                two,
                with("newer", json!("a\0b")),
                filled,
            ]
            .map(|body| post(listen, &path, Some(&own()), &body))
            .to_vec();
            let asks = format!("POST {path}");
            answers.insert(6, stating(listen, &asks, Some(&own()), LIMIT + 1));
            answers
                .iter()
                .map(|answer| (refusal(answer), answer.1["fix"].clone()))
                .collect::<Vec<_>>()
        })
    })
    .await;

    let refused = |code: &str, fix: &str| ((422, json!(code), json!(false)), json!(fix));
    let fields = "Send the request's fields as JSON, as the contract of a turn host states them.";
    let nul = "Send the request with no NUL character in any text of its body.";
    let mut each = vec![refused("bad_request", fields); 5];
    each.push(refused("holds_nul", nul));
    each.push(refused(
        "bad_request",
        "Send a body of 262144 bytes at most.",
    ));
    each.push(((200, Value::Null, Value::Null), Value::Null));
    assert_eq!(answers, [each.clone(), each]);
    let handed: Vec<&Value> = asked.iter().filter(|said| said[1] != "lasting").collect();
    let names: Vec<&Value> = handed.iter().map(|said| &said[1]).collect();
    assert_eq!(names, ["report", "end"]);
}

/// A text that stands in the place of an object is not said back to a turn host: it may be words of the card that its turn works on.
///
/// Scenario: a report and an end are each told of the attempt by its token, with words of a card in the place of what was spent.
///
/// Expected behavior:
/// - each is 422 `bad_request`, whose sentence says that a text was there;
/// - neither answer holds the words, and nothing is handed on.
#[tokio::test]
async fn a_text_in_the_place_of_an_object_is_not_said_back_to_a_turn_host() {
    let (answers, asked) = stood(Does::Answers, |listen| {
        told().map(|(act, mut body)| {
            body["spend"] = json!("Grace said no");
            post(listen, &path(1, act), Some(&own()), &body.to_string())
        })
    })
    .await;

    for answer in &answers {
        assert_eq!(refusal(answer), (422, json!("bad_request"), json!(false)));
        let message = answer.1["error"]["message"].as_str().unwrap();
        assert!(
            message.contains("invalid type: string \"\u{2026}\""),
            "{message}"
        );
        assert!(!answer.1.to_string().contains("Grace"), "{}", answer.1);
    }
    assert_eq!(asked, [lasting(), lasting()]);
}

/// What a turn host is refused holds no hidden text either, though some refusals say back what was sent: they are written by the same place as what it is told.
///
/// Scenario: an end whose `how` is `completed` with a zero-width space inside it is told of the attempt by its token; and a report is told at an address whose turn is no text once its percent-encoding is read, and holds a zero-width space as it stands.
///
/// Expected behavior:
/// - each is 422 `bad_request`, whose sentence says back what was sent without that character, the second's as the answer's command too;
/// - no text of either answer holds the character, and nothing is handed on.
#[tokio::test]
async fn a_refusal_says_back_what_a_turn_host_sent_with_no_hidden_text() {
    let ((end, report), asked) = stood(Does::Answers, |listen| {
        let mut said = json!(EndCall::samples()[0]);
        said["how"] = json!("comp\u{200b}leted");
        let end = post(listen, &path(1, "end"), Some(&own()), &said.to_string());
        let unread = format!("/v1/orgs/local/turns/{CARD}/%FF\u{200b}/report");
        (end, post(listen, &unread, Some(&own()), "{}"))
    })
    .await;

    let invalid = (422, json!("bad_request"), json!(false));
    assert_eq!([&end, &report].map(refusal), [invalid.clone(), invalid]);
    let message = end.1["error"]["message"].as_str().unwrap();
    let (said_back, _) = message.split_once(", expected").unwrap();
    assert_eq!(
        said_back,
        "The body is not what `end` takes: unknown variant `completed`"
    );
    let command = format!("POST /v1/orgs/local/turns/{CARD}/%FF/report");
    assert_eq!(report.1["command"], command);
    let answers = [end, report].map(|(_, answer)| answer.to_string());
    assert!(!answers.concat().contains('\u{200b}'), "{answers:?}");
    assert_eq!(asked, [lasting()]);
}

/// A report or an end whose store does not answer is refused so that it is told again, in words that say whether it may have been kept: nothing was, where the store failed as the token's end was judged, and it may have been, where it failed after. A token that could not be signed anew is the program's own failure, by its code.
///
/// Scenario: a report and an end are each told over a stand-in whose store is lost as its time is read, then over one whose store is busy as the attempt is asked for, and then over one that could sign no token.
///
/// Expected behavior:
/// - over the first two, each is 503 `busy`, which may be told again: the first says that nothing was done, and the second that it may have been kept, and that nothing is kept of it twice;
/// - over the third, each is 500 `bug`, for the reason `no_token`.
#[tokio::test]
async fn what_a_turn_host_tells_a_store_that_is_busy_is_answered_so_that_it_is_told_again() {
    let mut answers = Vec::new();
    for does in [
        Does::TellsNoTime(Failure::Board(board_application::Failure::Lost)),
        Does::Fails(Failure::Flow(flow_ports::Failure::Busy)),
        Does::Fails(Failure::NoToken),
    ] {
        let (answered, _) = stood(does, |listen| {
            told().map(|(act, body)| post(listen, &path(1, act), Some(&own()), &body.to_string()))
        })
        .await;
        answers.push(answered.map(|answer| {
            let (error, fix) = (&answer.1["error"], &answer.1["fix"]);
            (refusal(&answer), error["message"].clone(), fix.clone())
        }));
    }

    let busy = |said: &str, fix: &str| ((503, json!("busy"), json!(true)), json!(said), json!(fix));
    let undone = busy(
        "The store did not answer in time, or the connection to it went, before it said that the token lasts and its attempt is live, so nothing that the request asks was done.",
        "Make the same request again once the store answers.",
    );
    let unknown = busy(
        "The store did not answer in time, or the connection to it went, so the call may have been kept, or not.",
        "Make the same call again once the store answers: nothing is kept of it twice.",
    );
    assert_eq!(answers[0], [undone.clone(), undone]);
    assert_eq!(answers[1], [unknown.clone(), unknown]);
    for (refusal, said, _) in &answers[2] {
        assert_eq!(*refusal, (500, json!("bug"), json!(false)));
        assert_eq!(
            said,
            "The request was not answered: it failed as `no_token`."
        );
    }
}
