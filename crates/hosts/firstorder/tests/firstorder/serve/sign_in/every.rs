// SPDX-License-Identifier: Apache-2.0
//! Every endpoint of the table, asked by a person who signed in from a browser: a census of `wire::endpoints`, so that an endpoint is held to what its row says of a browser's sign-in from the change that declares it. The same walk by live tokens is in `endpoints/every.rs`.

use access_api::LOGOUT;
use serde_json::{Value, json};
use wire::endpoints::{Credential, Endpoint, Takes, declared};

use super::acts;
use super::browsers::{Answered, Browser, Cell, SIGN_IN};
use crate::calls::table::{Asked, asked_of, making, token_held};
use crate::calls::{BETA, CARD, cards_of, made_up};
use crate::endpoints::every::unread;
use crate::organisations::files;
use crate::policy::with_repositories;

/// Has `browser` send each of `requests` to `cell`, as a page of the program's own does, showing `token` beside its cookies where there is one, and returns what each is answered.
fn sends<'a>(
    browser: &mut Browser,
    cell: &Cell,
    requests: impl IntoIterator<Item = &'a Asked>,
    token: Option<&str>,
) -> Vec<Answered> {
    let bearer = token.map(|token| format!("Bearer {token}"));
    requests
        .into_iter()
        .map(|request| {
            let makes = making(request.takes);
            let mut headers = vec![("Sec-Fetch-Site", "same-origin")];
            headers.extend(bearer.as_deref().map(|bearer| ("Authorization", bearer)));
            headers.extend(request.key.as_deref().map(|key| ("Idempotency-Key", key)));
            headers.extend(makes.iter().map(|(name, value)| (*name, value.as_str())));
            let (method, path) = (&request.method, &request.path);
            browser.sends(cell, method, path, &headers, &request.body)
        })
        .collect()
}

/// Returns those of `rows` whose path names an organisation, which alone can be asked at another's address.
fn naming<'a>(rows: &[&'a Endpoint]) -> Vec<&'a Endpoint> {
    let each = rows.iter().copied();
    each.filter(|row| row.names_its_organisation()).collect()
}

/// Returns the status of `answered`, a refusal, with its code, its sentence and its fix.
fn told(answered: &Answered) -> Value {
    let (status, answer) = answered.json();
    let error = &answer["error"];
    json!([status, error["code"], error["message"], answer["fix"]])
}

/// What a refusal says: its status, its code, its sentence and its fix.
type Said = (u16, &'static str, &'static str, &'static str);

/// What a browser is told whose sign-in, which it shows, has ended.
const ENDED: Said = (
    401,
    "not_signed_in",
    "The browser is signed in as nobody: the sign-in that it shows has ended, or never was one.",
    "Sign in again, at the program's own page of signing in, with the organisation.",
);

/// What a browser is told that is signed in to another organisation than the one of the address.
const ELSEWHERE: Said = (
    404,
    "no_organisation",
    "The address names no organisation of the caller's.",
    "Name the organisation that the browser is signed in to, which is one at a time, or sign in to the other, at the program's own page of signing in.",
);

/// What a request is told that shows a token and a sign-in.
const BOTH: Said = (
    422,
    "bad_request",
    "The request shows a token and a browser's sign-in, and each says who calls, so neither is taken.",
    "Send one of the two: a page of the program's own sends the cookie alone, and any other program its token alone.",
);

/// What the endpoint of the forge's deliveries tells whoever signs nothing.
const UNSIGNED: Said = (
    401,
    "not_signed_in",
    "The delivery carries no signature of the forge's of its body.",
    "Give the forge's app and the program the same secret, and have the forge send the delivery again.",
);

/// What a request that shows nothing is told by the making of a pool.
const NOTHING_MADE: Said = (
    401,
    "not_signed_in",
    "The request shows no token of ours that this endpoint takes and the program keeps.",
    "Send the request with a live laptop's token of the organisation, whose text begins with `fo_laptop_`: a pool's token makes no pool, and nor does an automation's; or, at a page, sign in, at the program's own page of signing in, with the organisation.",
);

/// What it is told by each of the board's endpoints, and by the one that tells a caller who they are.
const NOTHING: Said = (
    401,
    "not_signed_in",
    "The request shows no token of ours that this endpoint takes and the program keeps.",
    "Call with a live token of a type that this endpoint takes, a laptop's or an automation's: on this machine's own server, for the organisation `local`, the laptop's that `up` writes to the credentials file of whoever runs it, with the server's address; for an organisation that was made with a first token, that one, its first admin's, in the file that it was written to as the organisation was made; an automation's is given once, as the automation is made, and one whose token has ended is made anew, under another id, by whoever runs the program on its database; any other is a person's to give: ask whoever runs the server for a token; or, at a page, sign in, at the program's own page of signing in, with the organisation.",
);

/// Returns whether a request that takes `takes`, of the first admin of its organisation, was read and judged, as `code` says, the code of its refusal, or null where it was not refused: it was refused neither for its form, nor for a permission, nor by a failure of the program's. It may be refused `not_yours`: what the board gives to an agent or to a connector alone is judged after all of these, and is not a person's to do.
fn judged(takes: Takes, code: &Value) -> bool {
    let unjudged = ["person_only", "not_permitted", "busy", "bug"];
    !unread(takes, code) && !unjudged.iter().any(|refused| code == refused)
}

/// Each endpoint whose row says that a sign-in opens it takes whoever signed in from a browser, held to their organisation and to a sign-in that is still there, and says to whoever shows nothing how a person at a page signs in; and each other, those of a pool's runner and of a turn host, reads a sign-in as nothing, so that no page acts as a machine. A request that shows a sign-in and a token is refused at each of them all, whoever the two are of. One endpoint is opened by no credential, that of the forge's deliveries, and is named here, so that another is seen: it reads neither.
///
/// Scenario: Grace, the first admin of `acme`, which is under the tests' policy, is signed in from a browser, and creates the card 1 from a page; and a token of a pool is kept. One request that its endpoint reads is made from each row of the table. Her browser sends each at `acme`, and then those that a sign-in opens at `beta`, but the one whose path names no organisation; and one that shows no cookie sends those of a pool's runner and of a turn host, as hers did. Each of the two sends a delivery that nobody signed, and hers sends it beside a token too. She signs out, and her browser sends each that a sign-in opens with the cookies that it has then, and once more with the one that it had. Then the database is removed; and her browser shows that one with each of those at `beta`, and beside a token, which nothing keeps, with every one at `acme` that a credential opens.
///
/// Expected behavior:
/// - each endpoint that a sign-in opens reads her request, and refuses none for its form, for a permission, or by a failure; what the board gives to an agent or to a connector alone it refuses her then, `not_yours`;
/// - each other is 401 `not_signed_in`, in the words that it has for a request that shows nothing;
/// - each at `beta` is 404 `no_organisation`, by the sign-in that is live as by the one that is not, the second with no database to ask;
/// - once she is signed out, her browser has no cookie of a sign-in, and each is 401 `not_signed_in`, with a fix that ends with how a person at a page signs in; so is each by the cookie that it had, whose fix says to sign in again;
/// - each that shows both is 422 `bad_request`, with no database to ask;
/// - `deliveries.receive` alone is opened by no credential, and is 401 `not_signed_in`, for want of a signature, whatever a request shows: nothing, her sign-in, or that and a token;
/// - each of these says what the constants above write out; and no answer to a request that shows a cookie gives one or takes one back, and each but of the forge's endpoint says that it is never stored.
#[tokio::test]
async fn a_signed_in_person_opens_each_endpoint_that_says_so_and_no_other() {
    let mut cell = Cell::logging("every endpoint", "error").await;
    let (mut browser, mut nobody) = (Browser::default(), Browser::default());
    let held = browser.signs_grace_in(&cell).await;
    let policy = files(&with_repositories("every endpoint"));
    cell.is_under(&policy).await;
    let card = acts::card(CARD, "fo", &[]);
    let created = acts::sends(&mut browser, &cell, "create-1", &cards_of("acme"), &card);
    token_held(cell.test.as_ref().unwrap()).await;
    let (opened, closed): (Vec<&Endpoint>, Vec<&Endpoint>) =
        declared().partition(|row| row.opened_by.contains(&Credential::SignIn));
    let made = |rows: &[&Endpoint], org: &str| -> Vec<Asked> {
        rows.iter().map(|row| asked_of(org, row).unwrap()).collect()
    };
    let own = made(&opened, "acme");
    let abroad = made(&naming(&opened), BETA);
    let (forges, machines): (Vec<Asked>, Vec<Asked>) = made(&closed, "acme")
        .into_iter()
        .partition(|request| request.opened_by.is_empty());
    let token = made_up("acme");

    let read = sends(&mut browser, &cell, &own, None);
    let live = sends(&mut browser, &cell, &abroad, None);
    let refused = sends(&mut browser, &cell, &machines, None);
    let unshown = sends(&mut nobody, &cell, &machines, None);
    let unsigned = [
        sends(&mut nobody, &cell, &forges, None),
        sends(&mut browser, &cell, &forges, None),
        sends(&mut browser, &cell, &forges, Some(&token)),
    ];
    browser.calls(&cell, LOGOUT, "");
    assert_eq!(browser.cookie(SIGN_IN), None);
    let signed_out = sends(&mut browser, &cell, &own, None);
    browser.keeps(SIGN_IN, &held);
    let ended = sends(&mut browser, &cell, &own, None);
    cell.is_without_its_store().await;
    let elsewhere = sends(&mut browser, &cell, &abroad, None);
    let every = own.iter().chain(&machines);
    let both = sends(&mut browser, &cell, every, Some(&token));
    cell.told().await;

    assert_eq!(created.status(), 200, "{}", created.0);
    assert!(!own.is_empty() && !machines.is_empty());
    for (request, answered) in own.iter().zip(&read) {
        let (_, answer) = answered.json();
        let code = &answer["error"]["code"];
        assert!(judged(request.takes, code), "{}: {answer}", request.name);
    }
    for (request, (answered, unshown)) in machines.iter().zip(refused.iter().zip(&unshown)) {
        let answer = told(answered);
        assert_eq!(answer, told(unshown), "{}", request.name);
        assert_eq!(answer[1], "not_signed_in", "{}", request.name);
        assert_eq!(answered.status(), 401, "{}", request.name);
    }
    let [forges] = &forges[..] else {
        panic!("one endpoint that no credential opens: {forges:?}");
    };
    assert_eq!(forges.name, "deliveries.receive");
    for answered in unsigned.iter().flatten() {
        assert_eq!(told(answered), json!(UNSIGNED), "{}", answered.0);
        assert!(answered.header("set-cookie").is_empty(), "{}", answered.0);
    }
    for (request, answered) in own.iter().zip(&signed_out) {
        let expected = making(request.takes).map_or(NOTHING, |_| NOTHING_MADE);
        assert_eq!(told(answered), json!(expected), "{}", request.name);
    }
    let shown = [read, refused, live, ended, elsewhere, both];
    for answered in shown.iter().flatten() {
        assert_eq!(answered.header("cache-control"), ["no-store"]);
        assert!(answered.header("set-cookie").is_empty(), "{}", answered.0);
    }
    let [_, _, live, ended, elsewhere, both] = shown;
    let of_both = [
        (live, ELSEWHERE),
        (ended, ENDED),
        (elsewhere, ELSEWHERE),
        (both, BOTH),
    ];
    for (answers, expected) in of_both {
        for answered in &answers {
            assert_eq!(told(answered), json!(expected), "{}", answered.0);
        }
    }
}
