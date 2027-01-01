// SPDX-License-Identifier: Apache-2.0
//! Who calls, as the built program tells it to the caller alone: a person at a page, a guest's laptop and an automation, each for the organisation of the credential that they show; and nobody, by one that is over, that the endpoint does not take, or that is shown beside another. That every endpoint of the table refuses in the same words, this one among them, is in `every`, and in `endpoints/every.rs`.

use std::fs;

use access_application::{Callers as _, SignInSecret};
use serde_json::{Value, json};
use wire::board::ActorId;
use wire::endpoints::CALLER_AT;

use super::acts::{OURS, eleven_hours_pass};
use super::browsers::{Browser, Cell};
use crate::calls::attempts::{FAR, signed};
use crate::calls::{
    BETA, CARD, automations_token, beta, by, http, kept_for_a_pool, kept_token, made_up, pairs,
};
use crate::organisations::files;
use crate::policy::folder;

/// Has `browser` ask `cell` who it is signed in as, as a page of the program's own does, at the endpoint's address with `rest` after it, and returns what it is answered.
fn asks(browser: &mut Browser, cell: &Cell, rest: &str) -> (u16, Value) {
    let path = format!("{}{rest}", CALLER_AT.path);
    browser.sends(cell, "GET", &path, &[OURS], "").json()
}

/// Asks `cell` whose `token` is, at the endpoint's address with `rest` after it, and returns what it answers.
fn shows(cell: &Cell, token: &str, rest: &str) -> (u16, Value) {
    let path = format!("{}{rest}", CALLER_AT.path);
    http(cell.listen, "GET", &path, &pairs(&by(token, None)), "")
}

/// Returns who `answered`, an answer that refuses nothing, says calls, and when it says that the credential ends.
fn told((status, mut answered): (u16, Value)) -> (Value, Value) {
    assert_eq!(status, 200, "{answered}");
    let mut caller = answered["result"].take();
    let ends = caller.as_object_mut().unwrap().remove("ends").unwrap();
    (caller, ends)
}

/// Puts in force in `acme` the tests' policy, for the test `name`: it lists Grace and Alan, and its settings are `settings`.
async fn is_under(cell: &Cell, name: &str, settings: &str) {
    let mut policy = files(&folder(name, "OPS", "grace@example.com"));
    policy.insert("settings.toml".to_owned(), settings.to_owned());
    cell.is_under(&policy).await;
}

/// Whoever calls is told of themselves in the organisation that their credential is of, whichever other the request names.
///
/// Scenario: `acme` goes by the name Acme Works, in the zone Europe/London, and `beta` by Beta Works, in the zone Asia/Tokyo; Grace is a member of both. She is signed in to `acme` from a browser, and asks who she is from a page, first with nothing beside her cookie, and then with `beta` named in the query; her laptop asks by a token of `beta`, and names `acme` there.
///
/// Expected behavior:
/// - each answer to her browser is `acme`'s: its id, its name and its zone, the sort `page`, her actor there, her name and her address;
/// - the answer to her laptop is `beta`'s, with the sort `laptop` and her actor of that organisation;
/// - her browser is told the end that the store keeps of her sign-in once it has answered.
#[tokio::test]
async fn whoever_calls_is_told_of_the_organisation_that_their_credential_is_of() {
    let cell = Cell::of("asked of two").await;
    let test = cell.test.as_ref().unwrap();
    let named = "name = \"Acme Works\"\nzone = \"Europe/London\"\n";
    is_under(&cell, "asked of acme", named).await;
    let policy = folder("asked of beta", "OPS", "grace@example.com");
    let named = "name = \"Beta Works\"\nzone = \"Asia/Tokyo\"\n";
    fs::write(policy.join("settings.toml"), named).unwrap();
    let laptop = beta(test, &policy).await;
    let mut browser = Browser::default();
    let held = browser.signs_grace_in(&cell).await;

    let alone = asks(&mut browser, &cell, "");
    let naming = asks(&mut browser, &cell, &format!("?org={BETA}"));
    let (_, secret) = SignInSecret::read_beside(&held).unwrap();
    let store = access_infrastructure::PostgresStore::new(cell.bound());
    let kept = store.of_sign_in(secret.digest()).await.unwrap().unwrap();
    let theirs = shows(&cell, &laptop, "?org=acme");
    let admin = cell.admin;
    cell.told().await;

    let expected = json!({
        "organisation": { "id": "acme", "name": "Acme Works", "zone": "Europe/London" },
        "sort": "page",
        "actor": admin,
        "name": "Grace",
        "address": "grace@example.com",
    });
    assert_eq!(told(alone).0, expected);
    assert_eq!(told(naming), (expected, json!(kept.ends)));
    let (theirs, _) = told(theirs);
    assert_eq!(
        theirs,
        json!({
            "organisation": { "id": "beta", "name": "Beta Works", "zone": "Asia/Tokyo" },
            "sort": "laptop",
            "actor": ActorId::numbered(0xb1),
            "name": "Grace",
            "address": "grace@example.com",
        })
    );
}

/// A guest is told their own address, and no name, since the policy gives them none; and an automation its actor alone: neither is told anything of anybody else.
///
/// Scenario: the policy of `acme` lists Grace and Alan, and its settings write nothing; a laptop's token is kept for zoe@example.com, whom it does not list, and one for an automation, and both are set by hand to end on 1 January 2100. Each asks who it is.
///
/// Expected behavior:
/// - each answer is what this test writes out, and holds no other field: the organisation's id and the program's zone, with no name; the sort; the actor; the guest's own address; and that end.
#[tokio::test]
async fn a_guest_is_told_their_own_address_and_an_automation_its_actor_alone() {
    let cell = Cell::of("asked by a guest").await;
    let test = cell.test.as_ref().unwrap();
    is_under(&cell, "asked by a guest", "").await;
    let guest = kept_token(&cell.bound(), "acme", "zoe@example.com").await;
    let automation = automations_token(test, "acme", 7).await;
    test.kept("UPDATE tokens SET ends = '2100-01-01T00:00:00Z'")
        .await
        .unwrap();

    let answers = [&guest, &automation].map(|token| shows(&cell, token, ""));
    cell.told().await;

    let organisation = json!({ "id": "acme", "zone": "UTC" });
    let expected = [
        json!({
            "organisation": organisation,
            "sort": "laptop",
            "actor": "00000000-0000-4000-8000-0000000000a1",
            "address": "zoe@example.com",
        }),
        json!({
            "organisation": organisation,
            "sort": "automation",
            "actor": ActorId::numbered(0xa7),
        }),
    ];
    assert_eq!(
        answers.map(told),
        expected.map(|caller| (caller, json!(FAR)))
    );
}

/// A browser whose sign-in has ended is told nothing of whom it was signed in as, nor what their organisation goes by.
///
/// Scenario: `acme` goes by the name Acme Works; Grace is signed in from a browser, which asks who she is; 22 hours pass, by the store's clock, in which it asks for nothing, and it asks again.
///
/// Expected behavior:
/// - the first answer is 200, and the second is 401 `not_signed_in`;
/// - the second holds neither the organisation's name, nor her name, her address or her actor.
#[tokio::test]
async fn a_browser_whose_sign_in_has_ended_is_told_of_nobody() {
    let cell = Cell::of("asked too late").await;
    is_under(&cell, "asked too late", "name = \"Acme Works\"\n").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;

    let live = asks(&mut browser, &cell, "");
    for _ in 0..2 {
        eleven_hours_pass(&cell).await;
    }
    let (status, ended) = asks(&mut browser, &cell, "");
    let admin = cell.admin.to_string();
    cell.told().await;

    assert_eq!(told(live).0["name"], "Grace");
    let code = &ended["error"]["code"];
    assert_eq!((status, code), (401, &json!("not_signed_in")), "{ended}");
    let answer = ended.to_string();
    for held in ["Acme Works", "Grace", "grace@example.com", &admin] {
        assert!(!answer.contains(held), "{answer}");
    }
}

/// The endpoint takes no token of a pool's and none of a turn's, whose bearers are nobody who asks who they are, and refuses each as it refuses a token that nothing keeps, so that no refusal tells which organisation is there; and it takes neither of two credentials.
///
/// Scenario: `acme` keeps a live token of its pool `main`, and one of Grace's laptop, and Grace is signed in from a browser. The endpoint is asked by a turn's token of `acme`, which has not ended; by the pool's; by a laptop's of `acme` that nothing keeps, and by one of `gamma`, an organisation that is not there; and by Grace's browser, which shows her laptop's token beside its cookie.
///
/// Expected behavior:
/// - each of the first four is 401 `not_signed_in`, and the four are the same;
/// - the last is 422 `bad_request`.
#[tokio::test]
async fn no_token_of_a_pool_or_of_a_turn_is_told_who_calls_and_nor_are_two_credentials() {
    let cell = Cell::of("asked by machines").await;
    let pools = kept_for_a_pool(&cell.bound(), "acme", "main", 10).await;
    let laptop = kept_token(&cell.bound(), "acme", "grace@example.com").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;

    let turns = signed("acme", CARD, FAR);
    let (unkept, nowhere) = (made_up("acme"), made_up("gamma"));
    let refused =
        [turns.as_str(), pools.written(), &unkept, &nowhere].map(|token| shows(&cell, token, ""));
    let bearer = format!("Bearer {laptop}");
    let shown = [OURS, ("Authorization", bearer.as_str())];
    let both = browser.sends(&cell, "GET", CALLER_AT.path, &shown, "");
    cell.told().await;

    let (_, unkept) = &refused[2];
    assert_eq!(unkept["error"]["code"], "not_signed_in", "{unkept}");
    for answered in &refused {
        assert_eq!(*answered, (401, unkept.clone()));
    }
    let (status, both) = both.json();
    assert_eq!(
        (status, &both["error"]["code"]),
        (422, &json!("bad_request"))
    );
}
