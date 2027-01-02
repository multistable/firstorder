// SPDX-License-Identifier: Apache-2.0
//! What a person who signed in from a browser does from a page: the acts that are their own, and stand in the log as theirs; from where their browser may be had to ask; what they are told of what cannot be done; and how long they stay signed in as they work.

use serde_json::{Value, json};
use wire::board::Via;

use super::browsers::{Answered, Browser, Cell, PUBLIC};
use crate::calls::{CARD, OTHER, by, cards_of, http, kept_token, kept_token_of, pairs};
use crate::organisations::{acme, files, log};
use crate::policy::folder;

/// What a browser says of a request that a page of the program's own makes.
pub(super) const OURS: (&str, &str) = ("Sec-Fetch-Site", "same-origin");

/// Returns the path of the command `command` on the card 1 of `acme`.
fn to(command: &str) -> String {
    format!("{}/{CARD}/{command}", cards_of("acme"))
}

/// Returns the path of the pool `pool` of `acme`.
fn pool(pool: &str) -> String {
    format!("/v1/orgs/acme/pools/{pool}")
}

/// Returns the arguments that create the card `id` on the board `board` with `tags`.
pub(super) fn card(id: &str, board: &str, tags: &[&str]) -> Value {
    json!({ "id": id, "title": "Export the log", "board": board, "tags": tags })
}

/// Sends a command of `args` to `path` of `cell` from `browser`, under the key `key`, as a page of the program's own does.
pub(super) fn sends(
    browser: &mut Browser,
    cell: &Cell,
    key: &str,
    path: &str,
    args: &Value,
) -> Answered {
    let headers = [OURS, ("Idempotency-Key", key)];
    browser.sends(cell, "POST", path, &headers, &args.to_string())
}

/// What is a person's own act is done from a page that its person signed in from, and stands in the log as theirs, through the page; and the same person's laptop is refused it, since an agent speaks through it.
///
/// Scenario: Grace, the first admin of `acme`, is signed in from a browser, and a laptop's token of hers is kept. From a page she creates the card 1, and by her laptop she comments on it; her laptop accepts the card, and then she does from the page. Her laptop makes the pool `main`, the organisation's first, and asks for the pool `spare`; and then she makes that one from the page.
///
/// Expected behavior:
/// - the laptop is 403 `person_only` at the acceptance, and 403 `not_permitted` at the second pool; and all else is 200;
/// - the log holds, after the two lines of the organisation's making, her binding, the card and its acceptance through the page, and the comment through the laptop, each by her actor.
#[tokio::test]
async fn a_persons_own_act_is_done_from_a_page_and_refused_to_their_laptop() {
    let cell = Cell::of("acts of her own").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let laptop = kept_token(&cell.bound(), "acme", "grace@example.com").await;
    let making = ("If-None-Match", "*");
    let by_laptop = |method, path: &str, said: Option<(&str, &str)>, body: &Value| {
        let shown = by(&laptop, None);
        let mut headers = pairs(&shown);
        headers.extend(said);
        http(cell.listen, method, path, &headers, &body.to_string())
    };
    let keyed = |key| Some(("Idempotency-Key", key));
    let words = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    let yes = json!({ "brief_revision": 1 });

    let one = card(CARD, "main", &[]);
    let created = sends(&mut browser, &cell, "1", &cards_of("acme"), &one);
    let commented = by_laptop("POST", &to("comment"), keyed("2"), &words);
    let theirs = by_laptop("POST", &to("accept"), keyed("3"), &yes);
    let hers = sends(&mut browser, &cell, "4", &to("accept"), &yes);
    let first = by_laptop("PUT", &pool("main"), Some(making), &json!({}));
    let second = by_laptop("PUT", &pool("spare"), Some(making), &json!({}));
    let later = browser.sends(&cell, "PUT", &pool("spare"), &[OURS, making], "{}");
    let lines = log(cell.test.as_ref().unwrap(), &acme()).await;
    let admin = cell.admin;
    cell.told().await;

    for done in [&created, &hers, &later] {
        assert_eq!(done.status(), 200, "{}", done.0);
    }
    assert_eq!([commented.0, first.0], [200; 2], "{commented:?} {first:?}");
    let refused =
        [theirs, second].map(|(status, answer)| (status, answer["error"]["code"].clone()));
    let expected = [(403, "person_only"), (403, "not_permitted")];
    assert_eq!(
        refused,
        expected.map(|(status, code)| (status, json!(code)))
    );
    let written = lines.iter().skip(2);
    let written: Vec<Value> = written
        .map(|line| json!([json!(line)["kind"], line.via, line.actor]))
        .collect();
    let expected = [
        ("identity.bound", Via::Page),
        ("card.created", Via::Page),
        ("comment.added", Via::Laptop),
        ("card.accepted", Via::Page),
    ];
    assert_eq!(
        written,
        expected.map(|(kind, via)| json!([kind, via, admin]))
    );
}

/// An admin pauses a card and resumes it from a page that they signed in from, and both stand in the log as theirs, through the page.
///
/// Scenario: Grace, the first admin of `acme`, is signed in from a browser. From a page she creates the card 1, pauses it, reads it, resumes it, and reads it again.
///
/// Expected behavior:
/// - each is 200, and the card tells first that she paused it, through the page, and then no pause;
/// - the log's last two lines are the tag `paused` put on and taken off, each through the page, by her actor.
#[tokio::test]
async fn an_admin_pauses_a_card_and_resumes_it_from_a_page() {
    let cell = Cell::of("paused at a page").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let read = format!("{}/{CARD}", cards_of("acme"));
    let none = json!({});

    let one = card(CARD, "main", &[]);
    let created = sends(&mut browser, &cell, "1", &cards_of("acme"), &one);
    let pause = sends(&mut browser, &cell, "2", &to("pause"), &none);
    let paused = browser.sends(&cell, "GET", &read, &[OURS], "");
    let resume = sends(&mut browser, &cell, "3", &to("resume"), &none);
    let resumed = browser.sends(&cell, "GET", &read, &[OURS], "");
    let lines = log(cell.test.as_ref().unwrap(), &acme()).await;
    let admin = cell.admin;
    cell.told().await;

    for done in [&created, &pause, &paused, &resume, &resumed] {
        assert_eq!(done.status(), 200, "{}", done.0);
    }
    let [hers, gone] = [paused, resumed].map(|read| read.json().1["result"]["paused"].clone());
    assert_eq!(
        [&hers["by"], &hers["via"], &gone],
        [&json!(admin), &json!("page"), &Value::Null]
    );
    let [.., put_on, taken_off] = lines.as_slice() else {
        panic!("a pause's line and a resume's: {lines:?}")
    };
    let wrote = [put_on, taken_off].map(|line| {
        let line = json!(line);
        json!([
            line["kind"],
            line["payload"]["tag"],
            line["via"],
            line["actor"]
        ])
    });
    assert_eq!(
        wrote,
        ["tag.added", "tag.removed"].map(|kind| json!([kind, "paused", "page", admin]))
    );
}

/// An engineer beside the people of the folder's own.
const ADA: &str = r#"
[[person]]
email = "ada@example.com"
name = "Ada"
role = "engineer"
"#;

/// A card that somebody else paused is resumed by a person's own act, from a page that they signed in from, and by no agent on their laptop, which is told whose the pause is and to leave it to a person.
///
/// Scenario: the policy of `acme` lists Ada, an engineer, beside Grace, who is signed in from a browser, and a laptop's token of each is kept. From a page Grace creates the card 1, and Ada's laptop pauses it. Grace's laptop reads the card, and sends `resume` to it; and then she sends it from the page.
///
/// Expected behavior:
/// - the card tells that Ada paused it, through a laptop;
/// - Grace's laptop is refused the resume, 403 `person_only`, in the sentence and with the fix that this test writes out;
/// - from the page it is 200, and the log's last two lines are the pause's, by Ada through a laptop, and the resume's, by Grace through the page.
#[tokio::test]
async fn what_somebody_else_paused_is_resumed_from_a_page_and_refused_to_a_laptop() {
    let cell = Cell::of("paused by another").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let folder = folder("paused by another", "OPS", "grace@example.com");
    let mut policy = files(&folder);
    policy.get_mut("people.toml").unwrap().push_str(ADA);
    cell.is_under(&policy).await;
    let bound = cell.bound();
    let adas = kept_token_of(&bound, "acme", "ada@example.com", &[8; 32]).await;
    let graces = kept_token(&bound, "acme", "grace@example.com").await;
    let by_laptop = |token: &str, method, path: &str, key| {
        let shown = by(token, key);
        http(cell.listen, method, path, &pairs(&shown), "{}")
    };

    let one = card(CARD, "fo", &[]);
    let created = sends(&mut browser, &cell, "1", &cards_of("acme"), &one);
    let paused = by_laptop(&adas, "POST", &to("pause"), Some("2"));
    let read = format!("{}/{CARD}", cards_of("acme"));
    let (_, told) = by_laptop(&graces, "GET", &read, None);
    let (status, refused) = by_laptop(&graces, "POST", &to("resume"), Some("3"));
    let resumed = sends(&mut browser, &cell, "4", &to("resume"), &json!({}));
    let lines = log(cell.test.as_ref().unwrap(), &acme()).await;
    let admin = cell.admin;
    cell.told().await;

    assert_eq!(created.status(), 200, "{}", created.0);
    assert_eq!(paused.0, 200, "{paused:?}");
    assert_eq!(
        (status, &refused["error"]["code"]),
        (403, &json!("person_only"))
    );
    assert_eq!(
        [&refused["error"]["message"], &refused["fix"]],
        [
            "The pause is somebody else's, and an agent ends only one that its own person made.",
            "Leave it to a person, who resumes the card, signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's.",
        ]
    );
    assert_eq!(resumed.status(), 200, "{}", resumed.0);
    let [.., pause, resume] = lines.as_slice() else {
        panic!("a pause's line and a resume's: {lines:?}")
    };
    let said = &told["result"]["paused"];
    assert_eq!(
        [&said["by"], &said["via"], &said["at"]],
        [&json!(pause.actor), &json!("laptop"), &json!(pause.at)]
    );
    assert_ne!(pause.actor, admin);
    let wrote = [pause, resume].map(|line| json!([json!(line)["kind"], line.via]));
    assert_eq!(
        wrote,
        [
            json!(["tag.added", "laptop"]),
            json!(["tag.removed", "page"])
        ]
    );
    assert_eq!(resume.actor, admin);
}

/// A person is told at a page why a card waits, as their laptop is told it.
///
/// Scenario: Grace, the first admin of `acme`, is signed in from a browser, and a laptop's token of hers is kept. From a page she creates the card 1, and asks why it waits; and her laptop asks the same. No engine runs beside the program.
///
/// Expected behavior:
/// - both are 200, and answer the same but for `now`, the time of each: that no engine is running, `stood_still`.
#[tokio::test]
async fn a_person_at_a_page_is_told_why_a_card_waits_as_their_laptop_is() {
    let cell = Cell::of("told why at a page").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let laptop = kept_token(&cell.bound(), "acme", "grace@example.com").await;
    let one = card(CARD, "main", &[]);
    let created = sends(&mut browser, &cell, "1", &cards_of("acme"), &one);

    let mut at_a_page = browser.sends(&cell, "GET", &to("why"), &[OURS], "").json();
    let shown = by(&laptop, None);
    let mut by_laptop = http(cell.listen, "GET", &to("why"), &pairs(&shown), "");
    cell.told().await;
    let times = [&mut at_a_page, &mut by_laptop].map(|(_, told)| told["result"]["now"].take());

    assert_eq!(created.status(), 200, "{}", created.0);
    assert_eq!(at_a_page.0, 200, "{at_a_page:?}");
    assert_eq!(at_a_page.1["result"]["code"], "stood_still");
    assert_eq!(at_a_page, by_laptop);
    assert!(times.iter().all(Value::is_string), "{times:?}");
}

/// Has `browser` ask `cell` for the cards of `acme`, for its feed and for its settings, and send what would create a card with a body that is no JSON, each in six ways that no page of the program's own does; and returns what each is answered. The six are the site `cross-site`, and the site `same-site`, each beside the program's own address; another address alone; neither a site nor an address; and the site `same-origin`, and the program's own address, each said twice. The site `none`, which a browser says of an address that its person types, is judged in the crate `http`'s `browser.rs`.
fn from_elsewhere(browser: &mut Browser, cell: &Cell) -> Vec<Answered> {
    let origin = ("Origin", PUBLIC);
    let cards = cards_of("acme");
    let asks = [
        ("GET", cards.as_str(), ""),
        ("GET", "/v1/orgs/acme/feed", ""),
        ("GET", "/v1/orgs/acme/settings", ""),
        ("POST", &cards, "no JSON"),
    ];
    let mut answers = Vec::new();
    for says in [
        [("Sec-Fetch-Site", "cross-site"), origin].as_slice(),
        &[("Sec-Fetch-Site", "same-site"), origin],
        &[("Origin", "https://elsewhere.example")],
        &[],
        &[OURS, OURS],
        &[origin, origin],
    ] {
        for (method, path, body) in asks {
            answers.push(browser.sends(cell, method, path, says, body));
        }
    }
    answers
}

/// An endpoint takes a browser's sign-in from a page of the program's own alone, for a read as for a write, and refuses it from elsewhere before a body is read and before the store is asked: so no page of another site, nor of another host of the same site, acts as the person whose browser it is, or has the store asked who they are.
///
/// Scenario: Grace is signed in from a browser, which asks for the cards, for the feed and for the settings, and sends a create whose body is no JSON, each six times: for a page of another site, and for one of another host of the same site; for a page at another address, by a browser that says no site; with no word of where it comes from; and with the word of a page of the program's own said twice, as its site and then as its address. A page of the program's own then creates the card 1, by a browser that says its address alone, and reads the feed. Last, the database is removed, and all that came from elsewhere is sent again.
///
/// Expected behavior:
/// - each of those from elsewhere is 422 `bad_request`, in the sentence and with the fix that this test writes out, which say nothing of the body, with the store there and without it;
/// - the two from the program's own page are 200.
#[tokio::test]
async fn an_endpoint_takes_a_sign_in_from_a_page_of_the_programs_own_alone() {
    let mut cell = Cell::logging("asked from elsewhere", "error").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;

    let refused = from_elsewhere(&mut browser, &cell);
    let says = [("Origin", PUBLIC), ("Idempotency-Key", "create-1")];
    let one = card(CARD, "main", &[]).to_string();
    let created = browser.sends(&cell, "POST", &cards_of("acme"), &says, &one);
    let read = browser.sends(&cell, "GET", "/v1/orgs/acme/feed", &[OURS], "");
    cell.is_without_its_store().await;
    let unasked = from_elsewhere(&mut browser, &cell);
    cell.told().await;

    for refused in refused.iter().chain(&unasked) {
        let (status, answer) = refused.json();
        let error = &answer["error"];
        assert_eq!((status, &error["code"]), (422, &json!("bad_request")));
        assert_eq!(
            [&error["message"], &answer["fix"]],
            [
                "The request does not say that it comes from a page of the program's own, and a browser may send its person's cookie with what another page asks for.",
                "Make the request from a page that the program serves, opened at its public address, so that the browser says `Sec-Fetch-Site: same-origin`, or names that address as the `Origin`.",
            ]
        );
    }
    assert_eq!(created.status(), 200, "{}", created.0);
    assert_eq!(read.status(), 200, "{}", read.0);
}

/// A tag of the group of the folder's own, `channel-night`, which brings one card a day.
const DAY: &str = r#"
[tag.channel-day]
means = "Brought by the day's run."
group = "channel"
route = { lead = "grace@example.com", cap_per_day = 1 }
"#;

/// A person at a page is told what to do of each refusal that no laptop's session and no automation comes to, since each of these is refused before it.
///
/// Scenario: the policy of `acme` states two tags of one group, one of which brings a card a day; Grace is signed in from a browser. From a page she creates the card 1 with that tag, and then the card 2 with it; adds the other tag to the card 1; and waives a check that the card does not hold.
///
/// Expected behavior:
/// - the first is 200, and the others `over_cap`, `tag_conflict` and `no_check`, each with the fix that this test writes out.
#[tokio::test]
async fn a_person_at_a_page_is_told_what_to_do_of_what_no_laptop_meets() {
    let cell = Cell::of("refusals at a page").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let folder = folder("refusals at a page", "OPS", "grace@example.com");
    let mut policy = files(&folder);
    policy.get_mut("tags.toml").unwrap().push_str(DAY);
    cell.is_under(&policy).await;

    let cards = cards_of("acme");
    let waiver = json!({ "check": "lint", "subject": "card", "reason": "No code changed." });
    let mut asks =
        |key: &str, path: &str, args: &Value| sends(&mut browser, &cell, key, path, args);
    let created = asks("1", &cards, &card(CARD, "fo", &["channel-day"]));
    let refused = [
        asks("2", &cards, &card(OTHER, "fo", &["channel-day"])),
        asks("3", &to("tag"), &json!({ "tag": "channel-night" })),
        asks("4", &to("waive"), &waiver),
    ];
    cell.told().await;

    assert_eq!(created.status(), 200, "{}", created.0);
    let told = refused.map(|refused| {
        let (_, answer) = refused.json();
        [answer["error"]["code"].clone(), answer["fix"].clone()]
    });
    let expected = [
        [
            "over_cap",
            "Under a new key, create the card without the tag that the refusal names, or create it with the tag tomorrow.",
        ],
        [
            "tag_conflict",
            "Under a new key, name one alone of the tags that disagree; or, where the card carries the other already, send `untag` for that one first.",
        ],
        [
            "no_check",
            "Name a check that the card holds, by its name and its subject, and send the command again under a new key.",
        ],
    ];
    assert_eq!(told, expected.map(|said| said.map(|text| json!(text))));
}

/// Sets every sign-in of `cell` back by 11 hours, as if each had been made, and last used, that much earlier by the store's clock.
pub(super) async fn eleven_hours_pass(cell: &Cell) {
    let test = cell.test.as_ref().unwrap();
    test.kept(
        "UPDATE sign_ins SET made = made - interval '11 hours', used = used - interval '11 hours'",
    )
    .await
    .unwrap();
}

/// A person who works on is signed in past twelve hours, since each request uses their sign-in; and one who does nothing for twelve is signed in no more, though a page elsewhere has their browser ask.
///
/// Scenario: Grace is signed in from two browsers; 11 hours pass, by the store's clock, the first reads the settings, and a page of another site sends the second to the feed; 11 more pass, and each reads the settings.
///
/// Expected behavior:
/// - the first is answered 200 both times, 22 hours after it signed in;
/// - the second is 422 at the feed, and then 401 `not_signed_in`.
#[tokio::test]
async fn a_person_who_works_past_twelve_hours_is_still_signed_in() {
    let cell = Cell::of("works past twelve hours").await;
    let (mut works, mut rests) = (Browser::default(), Browser::default());
    works.signs_grace_in(&cell).await;
    let sent = rests.asks(&cell);
    cell.gives(&cell.says_of_grace(&sent).await);
    rests.goes(&cell, &sent.back("two"));
    let reads = |browser: &mut Browser| {
        let settings = "/v1/orgs/acme/settings";
        let (status, answer) = browser.sends(&cell, "GET", settings, &[OURS], "").json();
        (status, answer["error"]["code"].clone())
    };

    eleven_hours_pass(&cell).await;
    let first = reads(&mut works);
    let sent = rests.goes(&cell, "/v1/orgs/acme/feed");
    eleven_hours_pass(&cell).await;
    let last = [reads(&mut works), reads(&mut rests)];
    cell.told().await;

    let is_in = (200, Value::Null);
    assert_eq!(first, is_in);
    assert_eq!(sent.status(), 422, "{}", sent.0);
    assert_eq!(last, [is_in, (401, json!("not_signed_in"))]);
}
