// SPDX-License-Identifier: Apache-2.0
//! The endpoint that makes a pool, asked over HTTP, on a stand-in for the making: in what order it reads a request, of a laptop's and of a page's alike, how much of a body it takes, and what each of its refusals says to do, among them what no test has the program's stores do. The endpoint over those stores is in the test target `firstorder`, in `endpoints/pools.rs`.

use std::future::ready;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use access_domain::{TokenEnding, TokenType};
use axum::http::Uri;
use board_application::SignedIn;
use firstorder_http::PublicAddress;
use flow_api::making;
use flow_application::{
    Failure, MakingAsked, NoBearer, NoSignIn, PoolMaker, SignInSecret, Token, Unmade,
};
use serde_json::{Value, json};
use wire::board::ActorId;
use wire::object::{Id, PoolSpec};
use wire::{Code, Refusal};

use super::{LIMIT, refusal};
use crate::asking::{MAKES, before_its_body, put, put_saying, served, stating, time, token};

/// The byte that the live laptop's token of `local` is made of.
const LIVE: u8 = 1;

/// The byte that the laptop's token of `local` that has ended is made of.
const ENDED: u8 = 2;

/// What the browser of a person of `local` holds, that is signed in.
const SIGNED_IN: &str = "local_sssssssssssssssssssssssssssssssssssssssssss";

/// What a browser of `local` holds whose sign-in is there no more.
const GONE: &str = "local_ggggggggggggggggggggggggggggggggggggggggggg";

/// What the stand-in does with a pool that it is asked for.
#[derive(Clone)]
enum Does {
    /// It says that the pool is there already.
    Keeps,
    /// It says that its caller may not make one.
    Refuses,
    /// It makes none, or does not know that it made one, for this reason.
    Fails(Unmade),
    /// It fails so before any pool is asked for, as it looks the token or the sign-in up.
    KnowsNobody(Failure),
}

/// The making of `local`'s pools, which keeps the sign-in of one browser, a live laptop's token and one that has ended; and it would take a pool's token, or an automation's, made of the same bytes as one of those for that one, so that an endpoint that handed one on would be seen. It counts the pools that it was asked for.
#[derive(Clone)]
struct Standing {
    /// What it does.
    does: Does,
    /// How many pools it was asked for.
    asked: Arc<AtomicUsize>,
}

impl PoolMaker for Standing {
    fn maker_of(
        &self,
        shown: &Token,
    ) -> impl Future<Output = Result<Result<SignedIn, NoBearer>, Failure>> + Send {
        let is = |byte| {
            [TokenType::Laptop, TokenType::Pool, TokenType::Automation]
                .into_iter()
                .any(|r#type| shown.hash() == token(r#type, "local", byte).hash())
        };
        let bearer = if is(LIVE) {
            Ok(SignedIn::Laptop(ActorId::numbered(1)))
        } else if is(ENDED) {
            let end = time("2027-01-31T00:00:00Z");
            Err(NoBearer::Ended(TokenEnding::RanOut(end)))
        } else {
            Err(NoBearer::Unknown)
        };
        ready(match &self.does {
            Does::KnowsNobody(failure) => Err(failure.clone()),
            Does::Keeps | Does::Refuses | Does::Fails(_) => Ok(bearer),
        })
    }

    fn maker_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> impl Future<Output = Result<Result<SignedIn, NoSignIn>, Failure>> + Send {
        let kept = secret.written() == SIGNED_IN.trim_start_matches("local_");
        let person = SignedIn::Page(ActorId::numbered(1));
        ready(match &self.does {
            Does::KnowsNobody(failure) => Err(failure.clone()),
            Does::Keeps | Does::Refuses | Does::Fails(_) => {
                Ok(kept.then_some(person).ok_or(NoSignIn::Gone))
            }
        })
    }

    fn make(
        &self,
        _: SignedIn,
        _: &Id,
        _: PoolSpec,
    ) -> impl Future<Output = Result<MakingAsked, Unmade>> + Send {
        self.asked.fetch_add(1, Ordering::Relaxed);
        ready(match &self.does {
            Does::Keeps => Ok(MakingAsked::Kept),
            Does::Refuses => {
                let refusal = Refusal::new(Code::NotPermitted, "This caller may not do this.");
                Ok(MakingAsked::NotPermitted(Box::new(refusal)))
            }
            Does::Fails(why) => Err(why.clone()),
            Does::KnowsNobody(failure) => Err(Unmade::Failed(failure.clone())),
        })
    }
}

/// Serves the endpoint, whose pages people open at `https://cards.example`, over a stand-in that does `does`, while `asking` asks it at the address that it is handed; and returns what `asking` returns, and how many pools the stand-in was asked for.
async fn stood<T: Send + 'static>(
    does: Does,
    asking: impl FnOnce(SocketAddr) -> T + Send + 'static,
) -> (T, usize) {
    let asked = Arc::new(AtomicUsize::new(0));
    let standing = Standing {
        does,
        asked: Arc::clone(&asked),
    };
    let public = PublicAddress::read(&Uri::from_static("https://cards.example"));
    let answers = served(making(move |_| standing.clone(), public), asking).await;
    (answers, asked.load(Ordering::Relaxed))
}

/// Returns the text of the laptop's token of `local` made of `byte`.
fn laptop(byte: u8) -> String {
    token(TokenType::Laptop, "local", byte).written().to_owned()
}

/// Returns the address of the pool `pool` of the organisation `org`, each as the address writes it.
fn at(org: &str, pool: &str) -> String {
    format!("/v1/orgs/{org}/pools/{pool}")
}

/// Nothing of a body is asked for before the caller is known to be a person of the organisation's, and the pool's id to be one, so that nobody else has the program read one.
///
/// Scenario: the head alone of a making is sent, which says that its body comes once the server asks for it: of `local`'s pool `main` with no token, with a laptop's that is not kept, with one that has ended, with a pool's and with an automation's; at the address of `beta` by the live laptop's; and by it of a pool `No_Id`, and of `main`.
///
/// Expected behavior:
/// - the first seven are answered with no body asked for: 401 five times, 404 and 422;
/// - the last is asked for its body;
/// - no pool is asked for.
#[tokio::test]
async fn nothing_of_a_makings_body_is_read_before_its_token_is_judged() {
    let [pools, automations] = [TokenType::Pool, TokenType::Automation]
        .map(|r#type| token(r#type, "local", LIVE).written().to_owned());
    let asks = [
        ("local", "main", None),
        ("local", "main", Some(laptop(9))),
        ("local", "main", Some(laptop(ENDED))),
        ("local", "main", Some(pools)),
        ("local", "main", Some(automations)),
        ("beta", "main", Some(laptop(LIVE))),
        ("local", "No_Id", Some(laptop(LIVE))),
        ("local", "main", Some(laptop(LIVE))),
    ];
    let (answers, asked) = stood(Does::Keeps, move |listen| {
        asks.each_ref().map(|(org, pool, shown)| {
            let asks = format!("PUT {}", at(org, pool));
            before_its_body(listen, &asks, shown.as_deref())
        })
    })
    .await;

    assert_eq!(answers, [401, 401, 401, 401, 401, 404, 422, 100]);
    assert_eq!(asked, 0);
}

/// A making that breaks two steps at once is refused by the step that comes first, in the order in which the endpoint reads a request: its token, held to the address's organisation; the pool's id; whose the token is; its body, whose NUL character comes before its fields; and then the making, which alone finds what the organisation has.
///
/// Scenario: over a stand-in that has every pool already, a pool `No_Id` is asked for at the address of `beta`, by the live laptop's token of `local`; the same of `local`, by its token that has ended; `main` by that token, with the words `no JSON`; and `main` by the live one, with a field that no making has and a NUL character in it, and then with that field alone.
///
/// Expected behavior:
/// - the first is 404 `no_organisation`, before its pool's id is read;
/// - the second is 422 `bad_ref`, before its token is looked up;
/// - the third is 401 `token_ended`, before its body is read;
/// - the fourth is 422 `holds_nul`, before its fields are judged;
/// - the fifth is 422 `invalid`, which says nothing of whether the pool is there;
/// - no pool is asked for.
#[tokio::test]
async fn a_making_that_breaks_two_steps_is_refused_by_the_first() {
    let spoilt = json!({ "newer": "a\0b" }).to_string();
    let (answers, asked) = stood(Does::Keeps, move |listen| {
        [
            ("beta", "No_Id", LIVE, "no JSON"),
            ("local", "No_Id", ENDED, "no JSON"),
            ("local", "main", ENDED, "no JSON"),
            ("local", "main", LIVE, spoilt.as_str()),
            ("local", "main", LIVE, r#"{"newer":"a"}"#),
        ]
        .map(|(org, pool, byte, body)| {
            let shown = laptop(byte);
            refusal(&put(listen, &at(org, pool), Some(&shown), body))
        })
    })
    .await;

    let each = [
        (404, "no_organisation"),
        (422, "bad_ref"),
        (401, "token_ended"),
        (422, "holds_nul"),
        (422, "invalid"),
    ]
    .map(|(status, code)| (status, json!(code), json!(false)));
    assert_eq!(answers, each);
    assert_eq!(asked, 0);
}

/// A making from a page is read in the same order as a laptop's, and is refused before all else where it does not come from a page of the program's own; and each refusal of the browser says what its person does, and of no token.
///
/// Scenario: over a stand-in that has every pool already, a browser that is signed in to `local` asks for `main` with the words `no JSON`, from a page elsewhere; for a pool `No_Id` at the address of `beta`; and then for that pool of `local`; one whose sign-in is gone asks for `main`, with those words; the first asks for `main`, with an empty object; and then for the same over a stand-in whose store is busy as it looks the sign-in up.
///
/// Expected behavior:
/// - they are 422 `bad_request`, 404 `no_organisation`, 422 `bad_ref`, 401 `not_signed_in`, 409 `already_exists` and 503 `busy`, in the sentences and with the fixes that this test writes out;
/// - the fifth alone is asked for as a pool.
#[tokio::test]
async fn a_making_from_a_page_is_refused_in_the_words_of_a_browser() {
    let by = |held: &str, site: &str| {
        format!("{MAKES}Cookie: __Host-firstorder={held}\r\nSec-Fetch-Site: {site}\r\n")
    };
    let ours = by(SIGNED_IN, "same-origin");
    let asks = [
        ("local", "main", by(SIGNED_IN, "same-site"), "no JSON"),
        ("beta", "No_Id", ours.clone(), "no JSON"),
        ("local", "No_Id", ours.clone(), "no JSON"),
        ("local", "main", by(GONE, "same-origin"), "no JSON"),
        ("local", "main", ours.clone(), "{}"),
    ];
    let (mut answers, asked) = stood(Does::Keeps, move |listen| {
        let each = asks.iter();
        each.map(|(org, pool, says, body)| put_saying(listen, &at(org, pool), None, says, body))
            .collect::<Vec<_>>()
    })
    .await;
    let busy = Does::KnowsNobody(Failure::Access(access_ports::Failure::Busy));
    let (answer, unasked) = stood(busy, move |listen| {
        put_saying(listen, &at("local", "main"), None, &ours, "{}")
    })
    .await;
    answers.push(answer);

    let expected = [
        (
            (422, "bad_request"),
            "The request does not say that it comes from a page of the program's own, and a browser may send its person's cookie with what another page asks for.",
            "Make the request from a page that the program serves, opened at its public address, so that the browser says `Sec-Fetch-Site: same-origin`, or names that address as the `Origin`.",
        ),
        (
            (404, "no_organisation"),
            "The address names no organisation of the caller's.",
            "Name the organisation that the browser is signed in to, which is one at a time, or sign in to the other, at the program's own page of signing in.",
        ),
        (
            (422, "bad_ref"),
            "`No_Id` is no object's id: an id is a lower-case letter, then lower-case letters, digits and hyphens, the last a letter or a digit, 63 characters at most.",
            "Name the pool in the address by an id of its own, of lower-case letters, digits and hyphens.",
        ),
        (
            (401, "not_signed_in"),
            "The browser is signed in as nobody: the sign-in that it shows has ended, or never was one.",
            "Sign in again, at the program's own page of signing in, with the organisation.",
        ),
        (
            (409, "already_exists"),
            "The organisation has a pool of this id already, which stays as it is, and its token with it.",
            "Make the pool under an id that no pool of the organisation has. The token of the one that is there was shown as it was made, and no endpoint shows it again.",
        ),
        (
            (503, "busy"),
            "The store did not answer in time, or the connection to it went, before it said whom the browser is signed in as, so nothing that the request asks was done.",
            "Make the same request again once the store answers.",
        ),
    ];
    let said = answers.iter().map(|(status, answer)| {
        let error = &answer["error"];
        json!([status, error["code"], error["message"], answer["fix"]])
    });
    let written =
        expected.map(|((status, code), message, fix)| json!([status, code, message, fix]));
    assert_eq!(said.collect::<Vec<_>>(), written);
    assert_eq!([asked, unasked], [1, 0]);
}

/// A making that does not say that it makes a pool, and replaces none, makes none, so that a request which means a pool that it read is never taken for one that makes another.
///
/// Scenario: over a stand-in that counts the pools that it is asked for, the live laptop asks for `main` with no word of what it expects; with an etag in its place; and with the word that there is none beside an etag that it read.
///
/// Expected behavior:
/// - each is 422 `bad_request`, with the fix that this test writes out;
/// - no pool is asked for.
#[tokio::test]
async fn a_making_that_does_not_say_that_it_makes_asks_for_no_pool() {
    let etag = "If-None-Match: \"7d41c8\"\r\n";
    let both = format!("{MAKES}If-Match: \"7d41c8\"\r\n");
    let (answers, asked) = stood(Does::Keeps, move |listen| {
        ["", etag, &both].map(|says| {
            let live = laptop(LIVE);
            put_saying(listen, &at("local", "main"), Some(&live), says, "{}")
        })
    })
    .await;

    for answer in &answers {
        assert_eq!(refusal(answer), (422, json!("bad_request"), json!(false)));
        assert_eq!(
            answer.1["fix"],
            "Send the request with the header `If-None-Match: *` and with no `If-Match`: this endpoint makes an object of an id that none has, and replaces none."
        );
    }
    assert_eq!(asked, 0);
}

/// The body of a making is 262144 bytes at most, and one that states a byte more is refused before any of it comes, and before any pool is asked for.
///
/// Scenario: over a stand-in that has every pool already, `main` is asked for with an empty object and spaces after it up to the limit, and with a stated length of one byte past the limit, and nothing of the body.
///
/// Expected behavior:
/// - the first is read and handed on: 409 `already_exists`;
/// - the second is 422 `bad_request`, with a fix that says the most, and is not handed on.
#[tokio::test]
async fn a_makings_body_is_262144_bytes_at_most() {
    let (answers, asked) = stood(Does::Keeps, |listen| {
        let (path, live) = (at("local", "main"), laptop(LIVE));
        let body = "{}".to_owned() + &" ".repeat(LIMIT - 2);
        [
            put(listen, &path, Some(&live), &body),
            stating(listen, &format!("PUT {path}"), Some(&live), LIMIT + 1),
        ]
    })
    .await;

    assert_eq!(
        answers.each_ref().map(refusal),
        [
            (409, json!("already_exists"), json!(false)),
            (422, json!("bad_request"), json!(false)),
        ]
    );
    let fix = "Send a body of 262144 bytes at most.";
    assert_eq!(answers[1].1["fix"], fix);
    assert_eq!(asked, 1);
}

/// Each refusal of a request that is no making of a pool says what to do about it to whoever makes one, in words that they can follow.
///
/// Scenario: a pool is asked for with nothing shown, by a laptop's token that is not kept, and by one that has ended; by the live one at the address of `beta`, and under the id `No_Id`; and by it with the words `no JSON`, with a NUL character, and with a field that no making has.
///
/// Expected behavior:
/// - each is refused by the code, and with the fix, that this test writes out, the first alone saying what a person at a page does;
/// - no pool is asked for.
#[tokio::test]
async fn each_refusal_of_what_is_no_making_says_what_to_do() {
    let asks = [
        ("local", "main", None, "{}"),
        ("local", "main", Some(9), "{}"),
        ("local", "main", Some(ENDED), "{}"),
        ("beta", "main", Some(LIVE), "{}"),
        ("local", "No_Id", Some(LIVE), "{}"),
        ("local", "main", Some(LIVE), "no JSON"),
        ("local", "main", Some(LIVE), r#"{"newer":"a\u0000b"}"#),
        ("local", "main", Some(LIVE), r#"{"newer":"a"}"#),
    ];
    let (answers, asked) = stood(Does::Keeps, move |listen| {
        asks.map(|(org, pool, byte, body)| {
            let shown = byte.map(laptop);
            put(listen, &at(org, pool), shown.as_deref(), body).1
        })
    })
    .await;

    let expected = [
        (
            "not_signed_in",
            "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's; or, at a page, sign in, at the program's own page of signing in, with the organisation.",
        ),
        (
            "not_signed_in",
            "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's.",
        ),
        (
            "token_ended",
            "Send the request with a laptop's token that has not ended.",
        ),
        (
            "no_organisation",
            "Name the organisation that the token is of, which the token's own text names after its type.",
        ),
        (
            "bad_ref",
            "Name the pool in the address by an id of its own, of lower-case letters, digits and hyphens.",
        ),
        (
            "bad_request",
            "Send the pool's `spec` as JSON, `{}` for a pool of one slot of each kind, as the contract `contracts/pools.json` states it.",
        ),
        (
            "holds_nul",
            "Send the request with no NUL character in any text of its body.",
        ),
        (
            "invalid",
            "Mend each place that `details` names, as the contract `contracts/pools.json` states it, and send the whole again.",
        ),
    ];
    let said = answers.map(|answer| json!([answer["error"]["code"], answer["fix"]]));
    assert_eq!(said, expected.map(|(code, fix)| json!([code, fix])));
    assert_eq!(asked, 0);
}

/// A making that made no pool is answered by why, and says what to do: where the pool is there already, where its caller may not make one, and where it failed, so that whoever lost the answer to one that was made learns what they then meet, and whom to tell, since its token was shown to nobody.
///
/// Scenario: the pool `main` is asked for over a stand-in that has it already; over one that refuses its caller; over one whose answer was lost as the pool was being kept; over one whose connection was lost before that, and one where a lock was not given; over one that could draw no token; and over one whose store is busy as it looks the caller's token up.
///
/// Expected behavior:
/// - they are 409 `already_exists`, 403 `not_permitted`, 409 `answer_lost`, 503 `busy` twice, 500 `bug` and 503 `busy`, and the three that are busy alone may be sent again;
/// - each has the fix that this test writes out, and the third to the sixth the sentence, which says of the third that the pool may have been kept, of the two after it that nothing was, and of the bug `no_token`.
#[tokio::test]
async fn a_pool_that_was_not_made_is_answered_by_why() {
    let lost = Failure::Board(board_application::Failure::Lost);
    let mut answers: Vec<(u16, Value)> = Vec::new();
    for does in [
        Does::Keeps,
        Does::Refuses,
        Does::Fails(Unmade::Unknown),
        Does::Fails(Unmade::Failed(lost)),
        Does::Fails(Unmade::Failed(Failure::HeadBusy)),
        Does::Fails(Unmade::Failed(Failure::NoToken)),
        Does::KnowsNobody(Failure::Access(access_ports::Failure::Busy)),
    ] {
        let answered = stood(does, |listen| {
            put(listen, &at("local", "main"), Some(&laptop(LIVE)), "{}")
        });
        answers.push(answered.await.0);
    }

    let expected = [
        (
            (409, "already_exists", false),
            "Make the pool under an id that no pool of the organisation has. The token of the one that is there was shown as it was made, and no endpoint shows it again.",
        ),
        (
            (403, "not_permitted", false),
            "Leave it to whoever holds `admin` at the organisation: their laptop's token makes its first pool, and no later one. A person makes each later pool signed in from a browser: at a program that is told of an issuer, or at `up`, by the address that it says at their terminal.",
        ),
        (
            (409, "answer_lost", false),
            "Send the same request again once the store answers. A refusal `already_exists`, or `not_permitted` with `missing` as `ceiling` in its `details`, then says that the organisation has a pool. Where nobody else made one, this request did, and its token was shown to nobody: tell whoever runs the server, since no request gives a pool another token yet.",
        ),
        (
            (503, "busy", true),
            "Make the same request again once the store answers.",
        ),
        (
            (503, "busy", true),
            "Make the same request again once the store answers.",
        ),
        (
            (500, "bug", false),
            "Report the refusal, with the request that met it.",
        ),
        (
            (503, "busy", true),
            "Make the same request again once the store answers.",
        ),
    ];
    for (answer, ((status, code, again), fix)) in answers.iter().zip(expected) {
        assert_eq!(refusal(answer), (status, json!(code), json!(again)));
        assert_eq!(answer.1["fix"], fix);
    }
    let said = [2, 3, 4, 5].map(|n| answers[n].1["error"]["message"].as_str().unwrap());
    let busy = "The store did not answer in time, or the connection to it went, before the pool was kept, so nothing was kept.";
    assert_eq!(
        said,
        [
            "The making of the pool was sent to the store, and its answer was lost: the pool and its token may both have been kept, or neither, and which it was is not known.",
            busy,
            busy,
            "The request was not answered: it failed as `no_token`.",
        ]
    );
}
