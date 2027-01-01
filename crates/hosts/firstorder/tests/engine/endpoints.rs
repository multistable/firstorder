// SPDX-License-Identifier: Apache-2.0
//! What each of the four endpoints of a pool's calls reads, hands on and answers, asked over HTTP, on a stand-in for the calls that they hand on: held here since a test of the endpoints' own crate may not reach the network. The same endpoints over the program's own stores are in `engine`, in `claims/answered/served.rs`; what the endpoint that makes a pool answers where it makes none is in `making`, what those of a turn host read and answer in `turns`, and what the four answer to a text that is no token of ours, and that an issuer may have signed, in `workloads`.

mod making;
mod standing;
mod turns;
mod workloads;

use std::net::SocketAddr;

use access_domain::TokenType;
use flow_application::Failure;
use serde_json::{Value, json};
use wire::Sample as _;
use wire::flow::{ClaimCall, RegisterCall, RetireCall, ReturnCall};

use crate::asking::{WAIT, address, before_its_body, post, sent, stating, token};
use crate::captured::Captured;
use standing::{Does, WORDS, ended, shown, stood};

/// The most bytes of a body that an endpoint reads.
const LIMIT: usize = 262_144;

/// Returns each of the four calls by its name, with a body that it takes.
fn calls() -> [(&'static str, Value); 4] {
    [
        ("register", json!(RegisterCall::samples()[0])),
        ("claim", json!(ClaimCall::samples()[0])),
        ("return", json!(ReturnCall::samples()[0])),
        ("retire", json!(RetireCall::samples()[0])),
    ]
}

/// Makes the call `name` of `local`'s pool `main` at `listen`, by that pool's own token, with `body`, and returns the status and the JSON that it answers.
fn main_pool(listen: SocketAddr, name: &str, body: &str) -> (u16, Value) {
    let path = address("local", "main", name);
    post(listen, &path, Some(&shown("main")), body)
}

/// Returns what the call `name` answers where it is refused by `error`, with `fix`.
fn refusing(name: &str, error: &Value, fix: &str) -> Value {
    json!({ "ok": false, "command": name, "error": error, "fix": fix, "next_actions": [] })
}

/// Returns the status of a refusal, its code, and whether the call may be made again, of `answered`.
fn refusal((status, answer): &(u16, Value)) -> (u16, Value, Value) {
    let error = &answer["error"];
    (*status, error["code"].clone(), error["retryable"].clone())
}

/// Each endpoint hands its call on whole, for the organisation and the pool that its address names, and answers what the call is answered, in the envelope that every command answers.
///
/// Scenario: each of the four calls is made of `local`'s pool `main`, over a stand-in that answers each.
///
/// Expected behavior:
/// - each is 200, with the call's name and its answer as the result: that it was taken, the attempts to remove, or to retire;
/// - the stand-in was asked each once, with the body as it was sent.
#[tokio::test]
async fn each_call_is_handed_on_whole_and_answered_in_the_envelope() {
    let (answers, asked) = stood(Does::Answers, |listen, said| {
        let answers = calls().map(|(name, body)| main_pool(listen, name, &body.to_string()));
        (answers, said.try_iter().collect::<Vec<_>>())
    })
    .await;

    let named = &calls()[1].1["attempts"];
    let results = [
        ("register", json!({})),
        (
            "claim",
            json!({ "claims": [], "stopped": named, "lapsed": [] }),
        ),
        ("return", json!({ "retire": true })),
        ("retire", json!({})),
    ];
    let expected = results.map(|(name, result)| {
        let answer = json!({ "ok": true, "command": name, "result": result, "next_actions": [] });
        (200, answer)
    });
    assert_eq!(answers, expected);
    let handed = calls().map(|(name, body)| json!(["local", "main", name, body]));
    assert_eq!(asked, handed);
}

/// A pool that is not the token's own is refused in the same words, whether the organisation has it, has it not, has it no longer, or the address's text is no id, so that no answer tells a pool's runner (of a pool) which other pools there are.
///
/// Scenario: each of the four calls is made of `local`'s pool `main` by the token of the pool `other`; by the token of `main`, of a pool `other`, which `local` has not, and at addresses whose pool is no id: a space, and a NUL character; and of the pool `gone`, which `local` has no longer, by that pool's own token.
///
/// Expected behavior:
/// - each is 404 `no_pool`, with one sentence and one fix;
/// - the last alone is handed on, since the call finds that the pool is gone.
#[tokio::test]
async fn a_pool_that_the_organisation_has_not_is_refused_in_the_same_words() {
    let asks = [
        ("other", "main"),
        ("main", "other"),
        ("main", "%20"),
        ("main", "%00"),
        ("gone", "gone"),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, body)| {
            asks.map(|(own, pool)| {
                let path = address("local", pool, name);
                post(listen, &path, Some(&shown(own)), &body.to_string())
            })
        });
        (answers, said.try_iter().collect::<Vec<_>>())
    })
    .await;

    let error = json!({
        "code": "no_pool",
        "class": "not_found",
        "message": "The address names no pool that its organisation has.",
        "retryable": false,
    });
    let fix = "Call with the id of the pool whose token the call shows.";
    let expected = calls().map(|(name, _)| {
        let answer = refusing(name, &error, fix);
        [(); 5].map(|()| (404, answer.clone()))
    });
    assert_eq!(answers, expected);
    let handed = calls().map(|(name, body)| json!(["local", "gone", name, body]));
    assert_eq!(asked, handed);
}

/// A call whose request signs no pool in is refused by one answer for each reason, and is handed on by none: it shows no token of ours, or a laptop's, which no pool's endpoint takes; its token has ended; or its token is of another organisation than the address's, whatever text that is.
///
/// Scenario: each of the four calls is made of `local`'s pool `main` with no token, with a text that is none of ours, with a laptop's token of `local`, and with a pool's that is not kept; with `main`'s token that has ended; and by `main`'s live token at the address of `beta`, and at addresses whose organisation is no id: `No-Id`, and a space.
///
/// Expected behavior:
/// - each of the first four is 401 `not_signed_in`, the fifth 401 `token_ended`, and each of the last three 404 `no_organisation`, with one sentence and one fix for each code;
/// - none is handed on.
#[tokio::test]
async fn a_call_that_signs_no_pool_in_is_refused_by_one_answer_for_each_reason() {
    let laptop = token(TokenType::Laptop, "local", 1).written().to_owned();
    let unkept = token(TokenType::Pool, "local", 9).written().to_owned();
    let main = shown("main");
    let asks = [
        ("local", None),
        ("local", Some("fo_pool_not-a-token".to_owned())),
        ("local", Some(laptop)),
        ("local", Some(unkept)),
        ("local", Some(ended())),
        ("beta", Some(main.clone())),
        ("No-Id", Some(main.clone())),
        ("%20", Some(main)),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, body)| {
            asks.each_ref().map(|(org, shown)| {
                let path = address(org, "main", name);
                post(listen, &path, shown.as_deref(), &body.to_string())
            })
        });
        (answers, said.try_iter().count())
    })
    .await;

    let error = |code: &str, class: &str, message: &str| json!({ "code": code, "class": class, "message": message, "retryable": false });
    let expected = calls().map(|(name, _)| {
        let unknown = refusing(
            name,
            &error(
                "not_signed_in",
                "unauthenticated",
                "The request shows no token of ours that this endpoint takes and the program keeps.",
            ),
            "Make the call with what proves the pool that the address names: its token, whose text begins with `fo_pool_`; or, where the pool is kept with an issuer and a subject, a token that the issuer signs for that subject and for the audience `firstorder:<organisation>/pool/<pool>`.",
        );
        let ended = refusing(
            name,
            &error(
                "token_ended",
                "unauthenticated",
                "The request's token was ended at 2027-01-01T00:30:00Z, before its time.",
            ),
            "Ask whoever runs the server for a new token of the pool's, since no request gives one yet, and make the call with it.",
        );
        let elsewhere = refusing(
            name,
            &error(
                "no_organisation",
                "not_found",
                "The address names no organisation of the caller's.",
            ),
            "Name the organisation that the token is of, which the token's own text names after its type.",
        );
        let mut each = vec![(401, unknown); 4];
        each.push((401, ended));
        each.extend(vec![(404, elsewhere); 3]);
        each
    });
    assert_eq!(answers.map(Vec::from), expected);
    assert_eq!(asked, 0);
}

/// A `claim` whose pool's token was ended as it waited is refused as one that shows an ended token as it comes, so that its runner (of a pool) is told of one end in one way.
///
/// Scenario: a `claim` of `local`'s pool `main` shows a token that has ended as it comes; and another shows one that is live then, over calls that find it ended meanwhile.
///
/// Expected behavior:
/// - both are 401 `token_ended`, in the same words.
#[tokio::test]
async fn a_claim_whose_token_was_ended_as_it_waited_is_refused_as_at_the_door() {
    let answers = stood(Does::Ends, |listen, _| {
        let claim = json!(ClaimCall::samples()[0]).to_string();
        [ended(), shown("main")].map(|token| {
            let path = address("local", "main", "claim");
            post(listen, &path, Some(&token), &claim)
        })
    })
    .await;

    let refused = (401, json!("token_ended"), json!(false));
    assert_eq!(refusal(&answers[0]), refused);
    assert_eq!(answers[1], answers[0]);
}

/// Nothing of a body is asked for before the caller is known to be the pool's own, so that nobody else has the program read one.
///
/// Scenario: the head alone of each of the four calls is sent, which says that its body comes once the server asks for it: of `local`'s pool `main` with no token, with a pool's token that is not kept, with `main`'s that has ended and with the token of the pool `other`; at the address of `beta` by `main`'s; and of `main` by its own.
///
/// Expected behavior:
/// - the first five are answered with no body asked for: 401 thrice, 404 twice;
/// - the last is asked for its body.
#[tokio::test]
async fn nothing_of_a_body_is_read_before_its_token_is_judged() {
    let unkept = token(TokenType::Pool, "local", 9).written().to_owned();
    let asks = [
        ("local", None),
        ("local", Some(unkept)),
        ("local", Some(ended())),
        ("local", Some(shown("other"))),
        ("beta", Some(shown("main"))),
        ("local", Some(shown("main"))),
    ];
    let answers = stood(Does::Answers, move |listen, _| {
        calls().map(|(name, _)| {
            asks.each_ref().map(|(org, shown)| {
                let asks = format!("POST {}", address(org, "main", name));
                before_its_body(listen, &asks, shown.as_deref())
            })
        })
    })
    .await;

    assert_eq!(answers, [[401, 401, 401, 404, 404, 100]; 4]);
}

/// The id that a runner (of a pool) gives itself is 255 characters at most, of any script, and a longer one is refused as its caller's fault before the call is handed on, since the store would refuse it as its own failure.
///
/// Scenario: each of the four calls is made with a runner's id of 255 letters of two bytes each, and with one letter more.
///
/// Expected behavior:
/// - the first is answered and handed on;
/// - the second is 422 `bad_request`, with a fix that says the most.
#[tokio::test]
async fn a_runners_id_is_255_characters_at_most() {
    let (answers, asked) = stood(Does::Answers, |listen, said| {
        let answers = calls().map(|(name, body)| {
            [255, 256].map(|letters| {
                let mut body = body.clone();
                body["runner"] = json!("\u{e9}".repeat(letters));
                let answer = main_pool(listen, name, &body.to_string());
                (refusal(&answer), answer.1["fix"].clone())
            })
        });
        (answers, said.try_iter().count())
    })
    .await;

    let fix = "Give the runner an id of 255 characters at most, and make the call with it.";
    let each = [
        ((200, Value::Null, Value::Null), Value::Null),
        ((422, json!("bad_request"), json!(false)), json!(fix)),
    ];
    assert_eq!(answers, [(); 4].map(|()| each.clone()));
    assert_eq!(asked, 4);
}

/// A body that holds a NUL character in any text is refused with a code of its own before the call is handed on, since the store would refuse the text as its own failure.
///
/// Scenario: each of the four calls is made with a NUL character in its runner's id; in a text of a list, in a field that the call does not know; and in the name of such a field.
///
/// Expected behavior:
/// - each is 422 `holds_nul`, which is not to be made again as it is;
/// - none is handed on.
#[tokio::test]
async fn a_body_that_holds_a_nul_is_refused_before_the_call_is_handed_on() {
    let spoilt = [
        ("runner", json!("runner\0one")),
        ("newer", json!([{ "deep": ["a\0b"] }])),
        ("ne\0wer", json!(1)),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, body)| {
            spoilt.clone().map(|(field, value)| {
                let mut body = body.clone();
                body[field] = value;
                refusal(&main_pool(listen, name, &body.to_string()))
            })
        });
        (answers, said.try_iter().count())
    })
    .await;

    let refused = || (422, json!("holds_nul"), json!(false));
    assert_eq!(answers, [(); 4].map(|()| [(); 3].map(|()| refused())));
    assert_eq!(asked, 0);
}

/// A body that is not the call's is refused before the call is handed on: one that is no JSON, one that lacks what the call takes, and one that states a length past the most that an endpoint reads, which is refused before any of it comes.
///
/// Scenario: each of the four calls is made with the words `no JSON`; with an empty object; with a body that it takes and spaces after it up to the limit; and with a stated length of one byte past the limit, and nothing of the body.
///
/// Expected behavior:
/// - the third alone is answered and handed on;
/// - each other is 422 `bad_request`, which is not to be made again as it is;
/// - the fix of the first two says to send the call's fields, and that of the last to send no more than the limit, since its fields are the call's.
#[tokio::test]
async fn a_body_that_is_not_the_calls_is_refused_before_the_call_is_handed_on() {
    let (answers, asked) = stood(Does::Answers, |listen, said| {
        let answers = calls().map(|(name, body)| {
            let body = body.to_string();
            let filled = body.clone() + &" ".repeat(LIMIT - body.len());
            let asks = format!("POST {}", address("local", "main", name));
            [
                main_pool(listen, name, "no JSON"),
                main_pool(listen, name, "{}"),
                main_pool(listen, name, &filled),
                stating(listen, &asks, Some(&shown("main")), LIMIT + 1),
            ]
            .map(|answer| (refusal(&answer), answer.1["fix"].clone()))
        });
        (answers, said.try_iter().count())
    })
    .await;

    let refused = |fix: &str| ((422, json!("bad_request"), json!(false)), json!(fix));
    let fields = "Send the call's fields as JSON, as the contract of a pool's calls states them.";
    let each = [
        refused(fields),
        refused(fields),
        ((200, Value::Null, Value::Null), Value::Null),
        refused("Send a body of 262144 bytes at most."),
    ];
    assert_eq!(answers, [(); 4].map(|()| each.clone()));
    assert_eq!(asked, 4);
}

/// A call that breaks two steps at once is refused by the step that comes first, in the order in which an endpoint reads a request: its token, held to the address's organisation; the address's pool, that it is an id; the token's pool, that it is that one; its body; and then the call, which alone finds whether the organisation has the pool still. A body that breaks its own step in two ways is refused for its NUL character first.
///
/// Scenario: each of the four calls is made by the token of `local`'s pool `main` at an address of `beta` whose pool is no id, a space; by a token that has ended, of a pool of `local` that is no id; by the token of `main`, of the pool `other`, with the words `no JSON`; by the token of the pool `gone`, which `local` has no longer, of that pool, with the same words; and of `main` by its own, with a body that holds a NUL character in a field that the call does not know, and none of the fields that the call takes, which breaks the one step in two ways.
///
/// Expected behavior:
/// - the first is 404 `no_organisation`, before its pool is read;
/// - the second is 404 `no_pool`, before its token is looked up;
/// - the third is 404 `no_pool`, before its body is read;
/// - the fourth is 422 `bad_request`, which says nothing of whether the pool is there;
/// - the fifth is 422 `holds_nul`, before its fields are looked for;
/// - none is handed on.
#[tokio::test]
async fn a_call_that_breaks_two_steps_is_refused_by_the_first() {
    let spoilt = json!({ "newer": "a\0b" }).to_string();
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, _)| {
            [
                ("beta", "%20", shown("main"), "no JSON"),
                ("local", "%20", ended(), "no JSON"),
                ("local", "other", shown("main"), "no JSON"),
                ("local", "gone", shown("gone"), "no JSON"),
                ("local", "main", shown("main"), spoilt.as_str()),
            ]
            .map(|(org, pool, shown, body)| {
                let path = address(org, pool, name);
                refusal(&post(listen, &path, Some(&shown), body))
            })
        });
        (answers, said.try_iter().count())
    })
    .await;

    let each = [
        (404, "no_organisation"),
        (404, "no_pool"),
        (404, "no_pool"),
        (422, "bad_request"),
        (422, "holds_nul"),
    ]
    .map(|(status, code)| (status, json!(code), json!(false)));
    assert_eq!(answers, [(); 4].map(|()| each.clone()));
    assert_eq!(asked, 0);
}

/// A call that fails is answered so that its runner (of a pool) makes it again where the failure may pass, and as the program's own failure otherwise, which says its code and nothing more; and that one alone is a log line, one for each call.
///
/// Scenario: each of the four calls is made over a stand-in whose store is busy; then over one that could sign no attempt token; then over one whose store is busy as it looks the call's token up.
///
/// Expected behavior:
/// - over the first and the third, each is 503 `busy`, which may be made again;
/// - over the second, each is 500 `bug`, which may not, for the reason `no_token`, which its sentence says;
/// - the sentence of the third says that nothing was done, since no call was made yet;
/// - the log holds one line for each of the second's, at `error`, with the organisation `local`, the call's address and the code, and none for any other.
#[tokio::test]
async fn a_busy_store_is_answered_so_that_the_call_is_made_again() {
    let logged = Captured::by(|kept| {
        tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .without_time()
            .with_target(false)
            .with_writer(kept)
            .finish()
    });
    let mut answers = Vec::new();
    for does in [
        Does::Fails(Failure::HeadBusy),
        Does::Fails(Failure::NoToken),
        Does::KnowsNobody(Failure::Access(access_ports::Failure::Busy)),
    ] {
        let answered = stood(does, |listen, _| {
            calls().map(|(name, body)| main_pool(listen, name, &body.to_string()))
        });
        answers.push(answered.await);
    }

    let expected = [
        ("busy", 503, true),
        ("bug", 500, false),
        ("busy", 503, true),
    ]
    .map(|(code, status, again)| [(); 4].map(|()| (status, json!(code), json!(again))));
    for (answers, expected) in answers.iter().zip(expected) {
        assert_eq!(answers.each_ref().map(refusal), expected);
    }
    for (_, answer) in &answers[1] {
        let said = "The request was not answered: it failed as `no_token`.";
        assert_eq!(answer["error"]["message"], said);
        assert_eq!(answer["error"]["reason"], "no_token");
    }
    for (_, answer) in &answers[2] {
        let said = "The store did not answer in time, or the connection to it went, before it said whose the request's token is, so nothing that the request asks was done.";
        assert_eq!(answer["error"]["message"], said);
    }
    let lines = logged.lines();
    let lines: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    let failed = calls().map(|(name, _)| {
        let endpoint = format!("POST {}", address("{org}", "{pool}", name));
        json!({"level": "ERROR", "event": "http.request", "outcome": "failed", "org": "local", "endpoint": endpoint, "code": "no_token"})
    });
    assert_eq!(lines, failed);
}

/// A call whose work panics is answered as the program's own failure, and nothing of the panic's words, which may hold a value from outside, reaches its caller.
///
/// Scenario: each of the four calls is made over a stand-in that panics with marked words.
///
/// Expected behavior:
/// - each is 500 `bug`, whose sentence says that the request's work panicked, and the marked words are nowhere in it.
#[tokio::test]
async fn a_call_whose_work_panics_is_answered_a_bug_with_none_of_its_words() {
    let answers = stood(Does::Panics, |listen, _| {
        calls().map(|(name, body)| main_pool(listen, name, &body.to_string()))
    })
    .await;

    for answer in answers {
        assert_eq!(refusal(&answer), (500, json!("bug"), json!(false)));
        let message = &answer.1["error"]["message"];
        assert_eq!(message, "The request's work did not end: it panicked.");
        assert!(!answer.1.to_string().contains(WORDS), "{}", answer.1);
    }
}

/// A call ends with its caller: a `claim` that waits is given up once its runner (of a pool) is gone, since the attempts that it named may be its pool's no longer.
///
/// Scenario: a `claim` is made over a stand-in that never ends it, and its connection is closed once the stand-in was asked.
///
/// Expected behavior:
/// - the stand-in's work on the call is given up.
#[tokio::test]
async fn a_claim_that_waits_is_given_up_once_its_caller_is_gone() {
    let after = stood(Does::Waits, |listen, said| {
        let (name, body) = &calls()[1];
        let path = address("local", "main", name);
        let waiting = sent(listen, &path, Some(&shown("main")), &body.to_string());
        said.recv_timeout(WAIT).unwrap();
        drop(waiting);
        said.recv_timeout(WAIT)
    })
    .await;

    assert_eq!(
        after,
        Ok(json!("given up")),
        "the stand-in's work on the call goes on, though its caller is gone"
    );
}
