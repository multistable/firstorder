// SPDX-License-Identifier: Apache-2.0
//! What each of the four endpoints does with a text that is no token of ours: which such text it has judged, before anything of a body is read, and what it answers for each thing that the judgement comes to, on the stand-in for the calls.

use flow_application::Failure;
use serde_json::{Value, json};

use super::standing::{BY_ANOTHER, SIGNED, WHILE_AWAY};
use super::{Does, calls, refusal, refusing, stood};
use crate::asking::{address, before_its_body, post};

/// What a signed token proves is answered, and why it proves nothing never is: the pool's own opens the call, one that proves nothing is refused as a text that is none of ours, and one whose issuer is away may be shown again.
///
/// Scenario: each of the four calls is made of `local`'s pool `main` by the token that its issuer signed; by one that proves nothing; with no token at all; and by one whose issuer is away. Then each is made of the pool `other`, which `local` has not, and at the address of `beta`, by the first of these.
///
/// Expected behavior:
/// - the first is 200 and is handed on, once the token is judged for that pool;
/// - the second, the third and the last two are 401 `not_signed_in`, in one sentence with one fix, byte for byte;
/// - the fourth is 503 `away`, for the reason `no_issuer`, which may be made again, and says that whoever runs the program finds the case in its log;
/// - no other call is handed on.
#[tokio::test]
async fn what_a_signed_token_proves_is_answered_and_never_why_it_proves_nothing() {
    let asks = [
        ("local", "main", Some(SIGNED)),
        ("local", "main", Some(BY_ANOTHER)),
        ("local", "main", None),
        ("local", "main", Some(WHILE_AWAY)),
        ("local", "other", Some(SIGNED)),
        ("beta", "main", Some(SIGNED)),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, body)| {
            asks.map(|(org, pool, shown)| {
                post(listen, &address(org, pool, name), shown, &body.to_string())
            })
        });
        (answers, said.try_iter().collect::<Vec<_>>())
    })
    .await;

    let error = json!({
        "code": "away",
        "class": "transient",
        "message": "The issuer that vouches for the pool's runner cannot be asked now, so nothing that the request asks was done.",
        "reason": "no_issuer",
        "retryable": true,
    });
    let fix = "Make the same call again later; while it stays so, whoever runs the program finds in its log which case it is.";
    for ((name, _), [own, another, none, away, other, beta]) in calls().iter().zip(answers) {
        assert_eq!((own.0, &own.1["ok"]), (200, &json!(true)), "{name}");
        assert_eq!(away, (503, refusing(name, &error, fix)));
        let refused = (401, json!("not_signed_in"), json!(false));
        assert_eq!(refusal(&none), refused, "{name}");
        assert_eq!([another, other, beta], [(); 3].map(|()| none.clone()));
    }
    let judged = |org: &str, pool: &str| json!([org, pool, "proven"]);
    let expected = calls().map(|(name, body)| {
        [
            judged("local", "main"),
            json!(["local", "main", name, body]),
            judged("local", "main"),
            judged("local", "main"),
            judged("local", "other"),
            judged("beta", "main"),
        ]
    });
    assert_eq!(asked, expected.concat());
}

/// A pool whose proof could not be read is a failure of the program's, never a refusal of its caller.
///
/// Scenario: each of the four calls is made by a signed token, over a stand-in whose store is busy as it reads the pool, and over one whose store keeps what does not read.
///
/// Expected behavior:
/// - the first is 503 `busy`, which may be made again, and says that the store did not say whose the token is;
/// - the second is 500 `bug`.
#[tokio::test]
async fn a_pool_whose_proof_is_not_read_refuses_nobody() {
    let corrupt = flow_ports::Failure::Corrupt("Tapirwords".to_owned());
    let mut answers = Vec::new();
    for failure in [flow_ports::Failure::Busy, corrupt] {
        let does = Does::KnowsNobody(Failure::Flow(failure));
        let answer = stood(does, |listen, _| {
            calls().map(|(name, body)| {
                let path = address("local", "main", name);
                post(listen, &path, Some(SIGNED), &body.to_string())
            })
        });
        answers.push(answer.await);
    }

    let message = "The store did not answer in time, or the connection to it went, before it said whose the request's token is, so nothing that the request asks was done.";
    let [busy, bug] = answers.try_into().unwrap();
    for (status, answer) in &busy {
        assert_eq!((*status, &answer["error"]["code"]), (503, &json!("busy")));
        assert_eq!(answer["error"]["message"], message);
    }
    for answer in &bug {
        assert_eq!(refusal(answer), (500, json!("bug"), json!(false)));
        assert!(!answer.1.to_string().contains("Tapirwords"), "{answer:?}");
    }
}

/// Nothing of a body is asked for before a signed token is judged, so that nobody else has the program read one.
///
/// Scenario: the head alone of each of the four calls is sent, which says that its body comes once the server asks for it: of `local`'s pool `main` by a signed token that proves nothing, by one whose issuer is away, and by the pool's own.
///
/// Expected behavior:
/// - the first is answered 401 and the second 503, with no body asked for;
/// - the last is asked for its body.
#[tokio::test]
async fn nothing_of_a_body_is_read_before_a_signed_token_is_judged() {
    let answers = stood(Does::Answers, |listen, _| {
        calls().map(|(name, _)| {
            let asks = format!("POST {}", address("local", "main", name));
            [BY_ANOTHER, WHILE_AWAY, SIGNED]
                .map(|shown| before_its_body(listen, &asks, Some(shown)))
        })
    })
    .await;

    assert_eq!(answers, [[401, 503, 100]; 4]);
}

/// A text that no issuer could have signed is judged for no pool, so that whoever shows one has the program ask no store; and nor is a signed one at an address that names no organisation or no pool by an id.
///
/// Scenario: each of the four calls is made of `local`'s pool `main` by a text of two parts that a `.` parts, by one of four, and by an attempt token, which is of three and opens as each token of ours does; and by a signed token at addresses whose organisation is no id, `No-Id` and a space, and at one whose pool is none, a space.
///
/// Expected behavior:
/// - each is 401 `not_signed_in`;
/// - nothing was judged, and no call was handed on.
#[tokio::test]
async fn a_text_that_no_issuer_could_have_signed_is_never_judged() {
    let attempts = "fo_attempt_local_key.Ym9keQ.c2lnbmF0dXJl";
    let asks = [
        ("local", "main", "two.parts"),
        ("local", "main", "of.four.parts.now"),
        ("local", "main", attempts),
        ("No-Id", "main", SIGNED),
        ("%20", "main", SIGNED),
        ("local", "%20", SIGNED),
    ];
    let (answers, asked) = stood(Does::Answers, move |listen, said| {
        let answers = calls().map(|(name, body)| {
            asks.map(|(org, pool, shown)| {
                let path = address(org, pool, name);
                refusal(&post(listen, &path, Some(shown), &body.to_string()))
            })
        });
        (answers, said.try_iter().collect::<Vec<Value>>())
    })
    .await;

    let refused = || (401, json!("not_signed_in"), json!(false));
    assert_eq!(answers, [(); 4].map(|()| [(); 6].map(|()| refused())));
    assert_eq!(asked, Vec::<Value>::new());
}
