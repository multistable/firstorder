// SPDX-License-Identifier: Apache-2.0
//! How an endpoint is mounted, asked of the router that it makes, with no network: what its work is handed, what a path that is no text is answered, which answers are never stored, and how each of the two endings answers, and what becomes of its work once its caller goes.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::handler::Handler as _;
use axum::http::{HeaderValue, Method, StatusCode, Uri, header};
use axum::response::{IntoResponse as _, Response};
use axum::routing::any_service;
use firstorder_http::{Asked, Stop, address_as, answered, ended, endpoint, whole};
use serde_json::{Value, json};
use tokio::task::yield_now;
use wire::Code;
use wire::endpoints::{self, Address, COMMAND_AT, REGISTER_AT};

/// An address that no row of the table has.
const THINGS: Address = Address {
    method: endpoints::Method::Post,
    path: "/v1/orgs/{org}/things/{act}",
};

/// What a path that is no text is answered here, which no crate but this test's says.
fn unread(method: &Method, uri: &Uri) -> Response {
    let said = format!("the test's own answer to {method} {uri}");
    (StatusCode::IM_A_TEAPOT, said).into_response()
}

/// Sends a `POST` of `body` to `path` to `router`, and returns the status that it answers and the body, as text.
async fn posted(router: Router, path: &str, body: &'static str) -> (u16, String) {
    let request = Request::post(path).body(Body::from(body)).unwrap();
    let response = any_service(router).call(request, ()).await;
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, String::from_utf8(body.into()).unwrap())
}

/// Returns what a request to the thing `paint` of `acme` asks.
fn asked() -> Asked {
    let uri = Uri::from_static("/v1/orgs/acme/things/paint");
    Asked::new("paint", THINGS, &uri)
}

/// An endpoint hands its work what was asked, the parts of its path, each as the text that its percent-encoding writes, and the request as it came; and what the work answers is its answer.
///
/// Scenario: the endpoint that the commands to a card share is sent the body `red`, at an address whose first part and whose last each write a letter by its percent-encoding, with a query, for a command that the board has none of.
///
/// Expected behavior:
/// - the answer is 200, in the envelope of the command `paint`, which its path names, and its result holds the endpoint's address, the parts `acme`, `7` and `paint`, the query and the body.
#[tokio::test]
async fn an_endpoint_hands_its_work_what_was_asked_what_its_path_names_and_the_request() {
    let router = endpoint(
        COMMAND_AT,
        unread,
        |asked, (org, card, act): (String, String, String), request: Request| {
            whole(asked.clone(), async move {
                let (head, sent) = request.into_parts();
                let sent = to_bytes(sent, usize::MAX).await.unwrap();
                let sent = String::from_utf8(sent.into()).unwrap();
                let at = asked.at().to_string();
                let result = json!([at, org, card, act, head.uri.query(), sent]);
                answered(&asked, result)
            })
        },
    );

    let (status, body) = posted(router, "/v1/orgs/%61cme/cards/7/p%61int?twice=1", "red").await;

    let answer = json!({
        "ok": true,
        "command": "paint",
        "result": ["POST /v1/orgs/{org}/cards/{card}/{command}", "acme", "7", "paint", "twice=1", "red"],
        "next_actions": [],
    });
    assert_eq!(
        (status, serde_json::from_str::<Value>(&body).unwrap()),
        (200, answer)
    );
}

/// An endpoint names what was asked by the word of its row of the table, so that no mounting types it beside.
///
/// Scenario: the endpoint by which a pool's runner (of a pool) registers, whose row's word is not its act, is asked.
///
/// Expected behavior:
/// - its answer is in the envelope of `register`, and its work is told that a pool's token alone opens it.
#[tokio::test]
async fn an_endpoint_answers_by_the_word_of_its_row() {
    let router = endpoint(
        REGISTER_AT,
        unread,
        |asked, _: (String, String), _| async move {
            assert_eq!(asked.opened_by(), [endpoints::Credential::Pool]);
            whole(asked.clone(), async move { answered(&asked, json!({})) }).await
        },
    );

    let (status, body) = posted(router, "/v1/orgs/acme/pools/main/runner/register", "").await;

    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!((status, &answer["command"]), (200, &json!("register")));
}

/// An address that the table has no row of is mounted nowhere, so that no endpoint is answered that nothing publishes, and none by an empty word, or by one that was typed beside the table.
///
/// Scenario: an endpoint whose work panics is given an address that has no row, beside an answer to every path that no endpoint holds, and is asked there.
///
/// Expected behavior:
/// - the request is answered as one to any other path that no endpoint holds, by its method and its address as they were sent.
#[tokio::test]
async fn an_address_that_has_no_row_is_mounted_nowhere() {
    let router = endpoint(THINGS, unread, |_, _: (String, String), _| async {
        panic!("the work was begun")
    });
    let router = router.fallback(async |method: Method, uri: Uri| {
        let said = format!("no endpoint holds {method} {uri}");
        (StatusCode::NOT_FOUND, said)
    });

    let answer = posted(router, "/v1/orgs/acme/things/paint", "").await;

    let said = "no endpoint holds POST /v1/orgs/acme/things/paint";
    assert_eq!(answer, (404, said.to_owned()));
}

/// A path that has a part which is no text is answered by what the endpoint was given for it, and its work is never begun.
///
/// Scenario: an address whose work panics is asked where its last part is a byte that is no text.
///
/// Expected behavior:
/// - the answer is the test's own, its status and its words, of the method and the address as they were sent.
#[tokio::test]
async fn a_path_that_is_no_text_is_answered_as_the_endpoints_context_says() {
    let router = address_as(THINGS, "paint", unread, |_, _: (String, String), _| async {
        panic!("the work was begun")
    });

    let answer = posted(router, "/v1/orgs/acme/things/%FF?twice=1", "").await;

    let said = "the test's own answer to POST /v1/orgs/acme/things/%FF?twice=1";
    assert_eq!(answer, (418, said.to_owned()));
}

/// The answer to a request that shows a cookie is never stored, whatever it is and whichever cookie it was, so that nobody who opens the browser later is shown it; and an answer to any other says nothing of it, as before a browser called.
///
/// Scenario: an address is asked for `paint`, and at one whose last part is a byte that is no text, each with the cookie of a sign-in, with one that is none of the program's, and with none.
///
/// Expected behavior:
/// - each of the four that show a cookie is answered with `Cache-Control: no-store`, and with nothing else of it;
/// - neither of the two others is answered with that header.
#[tokio::test]
async fn an_answer_to_a_request_that_shows_a_cookie_is_never_stored() {
    let router = address_as(THINGS, "paint", unread, |asked, _: (String, String), _| {
        let answer = answered(&asked, json!({}));
        whole(asked, async move { answer })
    });
    let kept = async |act: &str, cookie: Option<&str>| -> (u16, Vec<HeaderValue>) {
        let mut request = Request::post(format!("/v1/orgs/acme/things/{act}"));
        if let Some(cookie) = cookie {
            request = request.header(header::COOKIE, cookie);
        }
        let request = request.body(Body::empty()).unwrap();
        let response = any_service(router.clone()).call(request, ()).await;
        let said = response.headers().get_all(header::CACHE_CONTROL).iter();
        (response.status().as_u16(), said.cloned().collect())
    };

    let unstored = HeaderValue::from_static("no-store");
    for (act, status) in [("paint", 200), ("%FF", 418)] {
        for (cookie, says) in [
            (Some("__Host-firstorder=acme_one"), vec![unstored.clone()]),
            (Some("last=1"), vec![unstored.clone()]),
            (None, vec![]),
        ] {
            assert_eq!(kept(act, cookie).await, (status, says), "{act} {cookie:?}");
        }
    }
}

/// Returns the status of `response` and the code of the refusal that it holds, none where it holds none.
async fn code((ending, response): (&'static str, Response)) -> (&'static str, u16, Value) {
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["command"], "paint", "{ending}: {body}");
    let error = &body["error"];
    (
        ending,
        status,
        json!([error["code"].clone(), error["reason"].clone()]),
    )
}

/// Work is answered alike under either ending: by its answer, by its refusal, or, where it panicked, as a fault of the program's own.
///
/// Scenario: under each of the two endings, work ends in an answer, in the refusal `stale`, and in a panic.
///
/// Expected behavior:
/// - the first is 200, with no refusal; the second is 409 `stale`; and the third is 500 `bug`, for the reason `panicked`;
/// - each names the command that was asked.
#[tokio::test]
async fn work_is_answered_alike_under_either_ending() {
    let answers = || async { answered(&asked(), json!({})) };
    let refuses = || async { Err(Stop::new(Code::Stale, "It moved.", "Read it again.")) };
    let panics = || async { panic!("the work broke") };

    let responses = [
        ("whole", whole(asked(), answers()).await),
        ("whole", whole(asked(), refuses()).await),
        ("whole", whole(asked(), panics()).await),
        ("ended", ended(asked(), answers()).await),
        ("ended", ended(asked(), refuses()).await),
        ("ended", ended(asked(), panics()).await),
    ];

    let mut found = Vec::new();
    for response in responses {
        found.push(code(response).await);
    }
    let each = [
        (200, json!([null, null])),
        (409, json!(["stale", null])),
        (500, json!(["bug", "panicked"])),
    ];
    let under = |ending| {
        each.clone()
            .map(|(status, refusal)| (ending, status, refusal))
    };
    assert_eq!(found, [under("whole"), under("ended")].concat());
}

/// Returns what is told on `told`, once something is or every teller is gone, letting the other tasks run in between.
async fn next(told: &Receiver<&'static str>) -> Option<&'static str> {
    loop {
        match told.try_recv() {
            Ok(said) => return Some(said),
            Err(TryRecvError::Disconnected) => return None,
            Err(TryRecvError::Empty) => yield_now().await,
        }
    }
}

/// Work that is run by an ending, whichever it is.
type Work = Pin<Box<dyn Future<Output = Result<Response, Stop>> + Send>>;

/// Runs, by `ending`, work that says that it began, and that it ended once its caller has gone. The caller goes as soon as the work has begun. Returns what the work says from then on, none where it was given up.
async fn said_once_its_caller_is_gone<F>(
    ending: impl FnOnce(Asked, Work) -> F,
) -> Option<&'static str>
where
    F: Future<Output = Response>,
{
    let (tell, told) = channel();
    let gone = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&gone);
    let work = async move {
        tell.send("began").unwrap();
        while !seen.load(Ordering::SeqCst) {
            yield_now().await;
        }
        tell.send("ended").unwrap();
        answered(&asked(), json!({}))
    };

    let began = tokio::select! {
        biased;
        _ = ending(asked(), Box::pin(work)) => panic!("the work ended before its caller went"),
        began = next(&told) => began,
    };
    assert_eq!(began, Some("began"));
    gone.store(true, Ordering::SeqCst);

    next(&told).await
}

/// Work under `whole` runs to its end, though its caller goes.
///
/// Scenario: under `whole`, work begins, and its caller goes before it has ended.
///
/// Expected behavior:
/// - the work says that it ended.
#[tokio::test]
async fn work_that_is_whole_runs_to_its_end_though_its_caller_goes() {
    assert_eq!(said_once_its_caller_is_gone(whole).await, Some("ended"));
}

/// Work under `ended` is given up once its caller goes.
///
/// Scenario: under `ended`, work begins, and its caller goes before it has ended.
///
/// Expected behavior:
/// - the work is dropped where it stands, and never says that it ended.
#[tokio::test]
async fn work_that_ends_with_its_caller_is_given_up_once_the_caller_goes() {
    assert_eq!(said_once_its_caller_is_gone(ended).await, None);
}
