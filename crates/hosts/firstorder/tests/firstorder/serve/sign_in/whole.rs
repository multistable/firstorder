// SPDX-License-Identifier: Apache-2.0
//! A person signed in from a browser over HTTP, from where their browser begins to where it signs out, by the built program and a stand-in for their issuer; and what no address tells of which organisations there are, or lets another site's page do.

use access_api::{LOGIN, LOGOUT};
use access_infrastructure::testing::issuer::EXCHANGE;
use serde_json::json;
use wire::board::ActorId;

use super::browsers::{Browser, Cell, PUBLIC, REQUEST, SIGN_IN, SUBJECT, Sent};

/// What stands after the value of each cookie that the program gives, but for how long it lasts.
const ATTRIBUTES: &str = "Secure; HttpOnly; SameSite=Lax; Path=/; Max-Age";

/// A person signs in from a browser, the first time by the code of their invitation and from then on by their issuer alone, and signs out of one browser and no other; and no line that the program writes, and no address that it sends them to but the issuer's, holds what any of it was done by.
///
/// Scenario: Grace, the first admin of `acme`, was invited; the program is told of her issuer, and logs all that it can. A page of the program's sends her code, and a second browser of hers goes to begin by itself. The first comes back from the issuer with the issuer's code, which holds a `/`, and with names of the issuer's own; and then the second does. Then the first, which another program of the same site has given a cookie that is no ASCII, signs out, and does so again.
///
/// Expected behavior:
/// - the page is answered an address at the issuer, which names the program's own address to come back to, and not her code; and each request's cookie is, word for word, what this test writes out, of 43 characters and for 10 minutes;
/// - the issuer is sent its code as it gave it;
/// - each browser is then sent to `/`, given the cookie of its sign-in for 30 days, which names `acme`, and its request's is taken back; and each is known as her;
/// - signing out answers 200 both times, takes the cookie back, and ends the first browser's sign-in, and the second's stands;
/// - no log line says that somebody was not signed in, and nothing that the program wrote holds her code, the issuer's, a state, a nonce, a secret, a token, her subject or her address.
#[tokio::test]
async fn a_person_signs_in_from_a_browser_and_out() {
    let cell = Cell::of("signs in from a browser").await;
    let (mut first, mut second) = (Browser::default(), Browser::default());
    let code = json!({"organisation": "acme", "code": cell.code}).to_string();

    let begun = first.calls(&cell, LOGIN, &code);
    begun.is_unshared();
    let (status, answer) = begun.json();
    assert_eq!(status, 200, "{answer}");
    let address = answer["result"]["address"].as_str().unwrap();
    assert!(address.starts_with(&format!("{}/sign-in?", cell.stand_in.address())));
    let there = "redirect_uri=https%3A%2F%2Fcards.example%2Fv1%2Flogin%2Fcallback&";
    assert!(address.contains(there), "{address}");
    assert!(!address.contains(&cell.code), "{address}");
    let gone = second.goes(&cell, &format!("{LOGIN}?org=acme"));

    let mut secrets = vec![cell.code.clone(), SUBJECT.to_owned()];
    secrets.extend(["grace@example.com", "issuers-code"].map(str::to_owned));
    let mut held = Vec::new();
    for (browser, begun, address) in [
        (&mut first, &begun, address),
        (&mut second, &gone, gone.location()),
    ] {
        let request = browser.cookie(REQUEST).unwrap().to_owned();
        let given = [format!("{REQUEST}={request}; {ATTRIBUTES}=600")];
        assert_eq!(begun.header("set-cookie"), given);
        assert_eq!(request.len(), 43);
        let sent = Sent::read(address);
        let token = cell.gives(&cell.says_of_grace(&sent).await);

        let back = browser.goes(&cell, &sent.back("4%2Fissuers-code"));

        assert_eq!(back.location(), "/");
        let sign_in = browser.cookie(SIGN_IN).unwrap().to_owned();
        let given = [
            format!("{SIGN_IN}={sign_in}; {ATTRIBUTES}=2592000"),
            format!("{REQUEST}=; {ATTRIBUTES}=0"),
        ];
        assert_eq!(back.header("set-cookie"), given);
        assert_eq!(cell.whom(&sign_in).await, Some(cell.admin));
        let secret = sign_in.strip_prefix("acme_").unwrap().to_owned();
        secrets.extend([request, sent.state, sent.nonce, token, secret]);
        held.push(sign_in);
    }
    let sent = cell.stand_in.sent(EXCHANGE).await;
    let sent = String::from_utf8(sent[0].body.clone()).unwrap();
    assert!(sent.contains("code=4%2Fissuers-code&"), "{sent}");

    first.keeps("theme", "é");
    let out = first.calls(&cell, LOGOUT, "");
    let again = first.calls(&cell, LOGOUT, "");
    let whom = [cell.whom(&held[0]).await, cell.whom(&held[1]).await];
    let admin = cell.admin;
    let (printed, refused) = cell.told().await;

    for out in [out, again] {
        out.is_unshared();
        assert_eq!(out.json().0, 200, "{}", out.0);
        let gone = [format!("{SIGN_IN}=; {ATTRIBUTES}=0")];
        assert_eq!(out.header("set-cookie"), gone);
    }
    assert_eq!(first.cookie(SIGN_IN), None);
    assert_eq!(whom, [None, Some(admin)]);
    assert!(refused.is_empty(), "{refused:?}");
    for secret in secrets {
        assert!(!printed.contains(&secret), "{secret} is in: {printed}");
    }
}

/// Returns `text` with each value that was drawn at random, 43 characters of the URL-safe alphabet, as one mark, and the organisation `zeta` as `acme`, so that two answers are compared by all that says anything.
fn unmarked(text: &str) -> String {
    let drawn = |byte: char| byte.is_ascii_alphanumeric() || byte == '-' || byte == '_';
    let parts = text.split_inclusive(|byte| !drawn(byte)).map(|part| {
        let value = part.trim_end_matches(|byte| !drawn(byte));
        let before = value.len().checked_sub(43);
        match before.and_then(|before| value.get(before..)) {
            Some(value) => part.replacen(value, "(drawn)", 1),
            None => part.to_owned(),
        }
    });
    parts.collect::<String>().replace("zeta", "acme")
}

/// Whoever begins to sign in is answered alike, whether there is such an organisation or none, by both ways to begin, so that no address tells which there are; and where there is none, the browser's return is refused as that of any request that is not there.
///
/// Scenario: a browser goes to begin at `acme`, which there is, and another at `zeta`, which there is not; then a page begins at each, by one code; and the browser of `zeta` comes back from the issuer.
///
/// Expected behavior:
/// - each two answers are the same in status, in headers, in their order, and in body, but for the values drawn at random and the id that was given;
/// - the return is told to start again, as at an organisation that there is.
#[tokio::test]
async fn an_organisation_that_is_not_there_is_answered_as_one_that_is() {
    let cell = Cell::of("begins alike").await;
    let mut nowhere = Browser::default();

    let gone = ["acme", "zeta"].map(|org| {
        let begun = nowhere.goes(&cell, &format!("{LOGIN}?org={org}"));
        assert_eq!(begun.status(), 303, "{}", begun.0);
        begun.0
    });
    let sent = ["acme", "zeta"].map(|org| {
        let body = json!({"organisation": org, "code": "c".repeat(43)}).to_string();
        let begun = nowhere.calls(&cell, LOGIN, &body);
        assert_eq!(begun.status(), 200, "{}", begun.0);
        begun
    });
    let (_, last) = sent[1].json();
    let request = Sent::read(last["result"]["address"].as_str().unwrap());
    let back = nowhere.goes(&cell, &request.back("one"));
    let (_, refused) = cell.told().await;

    assert_eq!(unmarked(&gone[1]), unmarked(&gone[0]));
    assert_eq!(unmarked(&sent[1].0), unmarked(&sent[0].0));
    assert_eq!(back.location(), "/sign-in?org=zeta&refused=not_signed_in");
    assert_eq!(
        refused,
        [["INFO", "zeta", "return_state"].map(|word| json!(word))]
    );
}

/// A page of another site signs nobody out and begins nothing, though the browser that it runs in is signed in: a write is taken from the program's own pages alone.
///
/// Scenario: Grace is signed in from a browser; a page of another site has that browser send a sign-out, what begins to sign in, and the same with a body that is no JSON; then a sign-out comes that says nothing of where it is from; and then one that names the program's own address as its `Origin`.
///
/// Expected behavior:
/// - each of the first four is refused `bad_request`, in the same words, so that nothing of a body is read before, and gives and takes back no cookie, and she is signed in still;
/// - the last signs her out.
#[tokio::test]
async fn a_page_of_another_site_signs_nobody_out_and_begins_nothing() {
    let cell = Cell::of("another site").await;
    let mut browser = Browser::default();
    let held = browser.signs_grace_in(&cell).await;
    let code = json!({"organisation": "acme", "code": cell.code}).to_string();

    let elsewhere = [("Sec-Fetch-Site", "cross-site"), ("Origin", PUBLIC)];
    let refused = [
        browser.sends(&cell, "POST", LOGOUT, &elsewhere, ""),
        browser.sends(&cell, "POST", LOGIN, &elsewhere, &code),
        browser.sends(&cell, "POST", LOGIN, &elsewhere, "no JSON"),
        browser.sends(&cell, "POST", LOGOUT, &[], ""),
    ];
    let still = cell.whom(&held).await;
    let out = browser.sends(&cell, "POST", LOGOUT, &[("Origin", PUBLIC)], "");
    let after = cell.whom(&held).await;
    let admin = cell.admin;
    cell.told().await;

    let (_, first) = refused[0].json();
    for refused in refused {
        let (status, answer) = refused.json();
        assert_eq!(status, 422, "{answer}");
        assert_eq!(answer["error"]["code"], "bad_request", "{answer}");
        for said in ["error", "fix"] {
            assert_eq!(answer[said], first[said]);
        }
        assert!(refused.header("set-cookie").is_empty(), "{}", refused.0);
    }
    assert_eq!(still, Some(admin));
    assert_eq!((out.json().0, after), (200, None));
}

/// Keeps Alan as a second member of `acme`, whom Grace's issuer knows too, and who signed in before.
pub(super) const ALAN: &str = "INSERT INTO actors (org, id, kind, email) VALUES
        ('acme', '00000000-0000-0000-0000-000000000001', 'person', 'alan@example.com');
    INSERT INTO members (org, actor) VALUES ('acme', '00000000-0000-0000-0000-000000000001');
    INSERT INTO member_bindings (org, member, issuer, subject, since)
        SELECT org, '00000000-0000-0000-0000-000000000001', issuer, 'alan', since
        FROM member_bindings";

/// A browser that is signed in, and that a page of another site has begin again, is signed in as whoever is signed in at the issuer in it by then, who may be another member.
///
/// Scenario: Grace is signed in from a browser that Alan, another member, shares; a link of another site has it begin to sign in again, and the issuer says that Alan is there.
///
/// Expected behavior:
/// - the browser holds a sign-in of Alan's, in the place of Grace's, which stands still.
#[tokio::test]
async fn a_browser_is_signed_in_as_whoever_is_at_the_issuer_in_it() {
    let cell = Cell::of("shared browser").await;
    let mut browser = Browser::default();
    let hers = browser.signs_grace_in(&cell).await;
    cell.test.as_ref().unwrap().kept(ALAN).await.unwrap();

    let sent = browser.asks(&cell);
    let mut claims = cell.says_of_grace(&sent).await;
    claims["sub"] = json!("alan");
    claims["email"] = json!("alan@example.com");
    cell.gives(&claims);
    browser.goes(&cell, &sent.back("two"));
    let his = browser.cookie(SIGN_IN).unwrap();
    let whom = [cell.whom(his).await, cell.whom(&hers).await];
    let grace = cell.admin;
    cell.told().await;

    assert_eq!(whom, [Some(ActorId::numbered(1)), Some(grace)]);
}
