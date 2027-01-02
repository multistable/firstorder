// SPDX-License-Identifier: Apache-2.0
//! The endpoints of an organisation's tokens, as the built program answers each sort of caller that they take: an admin at a page and by her laptop, a member by his laptop, who reads and ends his own alone, and an automation; and the commands that call them, `token list` and `token end`.

use serde_json::{Value, json};
use wire::board::{ActorId, Via};

use super::acts::OURS;
use super::browsers::{Browser, Cell};
use crate::calls::{
    automations_token, by, http, kept_for_a_pool, kept_token, kept_token_of, pairs, served,
};
use crate::cards::served::commanded;
use crate::organisations::{acme, files, log};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// Returns the path of the tokens of `acme`, with `rest` after it: a query, or `/` and what names a token.
fn tokens(rest: &str) -> String {
    format!("/v1/orgs/acme/tokens{rest}")
}

/// Sends `method` to the tokens of `acme` in `cell`, with `rest` after their path, by `token`, and returns what it is answered.
fn shows(cell: &Cell, token: &str, method: &str, rest: &str) -> (u16, Value) {
    let shown = by(token, None);
    http(cell.listen, method, &tokens(rest), &pairs(&shown), "")
}

/// Sends it from `browser`, as a page of the program's own does.
fn sends(browser: &mut Browser, cell: &Cell, method: &str, rest: &str) -> (u16, Value) {
    let path = tokens(rest);
    browser.sends(cell, method, &path, &[OURS], "").json()
}

/// Returns the tokens that `answered`, a page, lists.
fn listed((status, answer): &(u16, Value)) -> &Vec<Value> {
    assert_eq!(*status, 200, "{answer}");
    answer["result"]["items"].as_array().unwrap()
}

/// Returns the status of `answered`, a refusal, with its code.
fn refused((status, answer): &(u16, Value)) -> (u16, &str) {
    let code = answer["error"]["code"].as_str();
    (*status, code.unwrap_or_default())
}

/// The four tokens that a test keeps in `acme`, by their texts.
struct Kept {
    /// Grace's laptop's: she is the first admin.
    graces: String,
    /// Alan's laptop's, a reporter's.
    alans: String,
    /// The pool `main`'s.
    pools: String,
    /// An automation's.
    automations: String,
}

impl Kept {
    /// Puts in force in `acme` a policy that lists Grace and Alan, for the test `name`, and keeps the four.
    async fn of(cell: &Cell, name: &str) -> Self {
        let policy = files(&folder(name, "OPS", "grace@example.com"));
        cell.is_under(&policy).await;
        let bound = cell.bound();
        let pools = kept_for_a_pool(&bound, "acme", "main", 10).await;
        Self {
            graces: kept_token(&bound, "acme", "grace@example.com").await,
            alans: kept_token_of(&bound, "acme", "alan@example.com", &[8; 32]).await,
            pools: pools.written().to_owned(),
            automations: automations_token(cell.test.as_ref().unwrap(), "acme", 7).await,
        }
    }
}

/// Returns `/` and the id of the token of `listed` whose field `of` is `whose`.
fn named(listed: &[Value], of: &str, whose: &Value) -> String {
    let token = listed.iter().find(|token| token[of] == *whose).unwrap();
    format!("/{}", token["id"].as_str().unwrap())
}

/// The tokens are listed whole to an admin, at a page and by her laptop, and to an automation, a page at a time; and to a member his own alone, as though there were no other; and none is listed with its text.
///
/// Scenario: Grace, the first admin of `acme`, is signed in from a browser, and she and Alan, a reporter, have each a laptop's token, the pool `main` one and an automation one. The tokens are listed to Grace at the page and by her laptop, to the automation, and to Alan; and then to Grace's laptop one token long, and after the token that this page ends with.
///
/// Expected behavior:
/// - the first three are told of the four, in one answer, one of each bearer;
/// - Alan is told of one, his own, and that there is one in all, and nothing of where more stand;
/// - the page of one and the page after it hold the four between them, in their order;
/// - no answer holds a token's text.
#[tokio::test]
async fn an_admin_lists_every_live_token_and_a_member_his_own() {
    let cell = Cell::of("tokens listed").await;
    let kept = Kept::of(&cell, "tokens listed").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;

    let all = shows(&cell, &kept.graces, "GET", "");
    let alike = [
        sends(&mut browser, &cell, "GET", ""),
        shows(&cell, &kept.automations, "GET", ""),
    ];
    let own = shows(&cell, &kept.alans, "GET", "");
    let first = shows(&cell, &kept.graces, "GET", "?limit=1");
    let after = first.1["result"]["after"].as_str().unwrap_or_default();
    let rest = shows(&cell, &kept.graces, "GET", &format!("?after={after}"));
    let admin = cell.admin;
    cell.told().await;

    for alike in &alike {
        assert_eq!(*alike, all);
    }
    let mut whose: Vec<Value> = listed(&all)
        .iter()
        .map(|token| json!([token["type"], token.get("actor"), token.get("pool")]))
        .collect();
    whose.sort_by_key(Value::to_string);
    let alan = &listed(&own)[0]["actor"];
    let mut expected = [
        json!(["automation", ActorId::numbered(0xa7), null]),
        json!(["laptop", admin, null]),
        json!(["laptop", alan, null]),
        json!(["pool", null, "main"]),
    ];
    expected.sort_by_key(Value::to_string);
    assert_eq!(whose, expected);
    let his = named(listed(&all), "actor", alan);
    let his = listed(&all)
        .iter()
        .find(|token| his.ends_with(token["id"].as_str().unwrap()));
    assert_eq!(
        own.1["result"],
        json!({ "items": [his], "count": 1, "total": 1, "truncated": false })
    );
    assert_eq!(
        (&first.1["result"]["count"], &first.1["result"]["total"]),
        (&json!(1), &json!(4))
    );
    assert_eq!(
        [listed(&first).as_slice(), listed(&rest)].concat(),
        *listed(&all)
    );
    let told = json!([all, own, first, rest]).to_string();
    for text in [&kept.graces, &kept.alans, &kept.pools, &kept.automations] {
        assert!(!told.contains(text.as_str()), "{told}");
    }
}

/// `token list` prints the live tokens as the server answers them, a page at a time, and `token end` ends one by the id that it gives, the caller's own among them.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, Grace's, and a token of a second laptop of hers is kept after it. The built program runs by the first: `token list --limit 1`, and then the one line that it offers; `token end` of the one of the two that was made last; `token list`; `token end` of the one that is left, its own; and `token list` again, as that offers it.
///
/// Expected behavior:
/// - the two pages hold two tokens, and the list after the first end holds the other alone;
/// - each end exits 0 with the token that it names, which then ends before it did;
/// - the last list is refused `token_ended`, and says that the token was ended before its time, and when.
#[tokio::test]
async fn the_program_lists_the_tokens_and_ends_one() {
    let test = fresh().await;
    let policy = folder("tokens by command", "OPS", "grace@example.com");
    let server = served(&test, &policy, "tokens by command", &[]);
    kept_token(&local(&test), LOCAL, "grace@example.com").await;
    let runs = |words: &[&str]| {
        let (exit, said) = commanded(&server, words);
        assert_eq!(exit, Some(0), "{said}");
        said
    };
    let offered = |said: &Value| {
        let next = said["next_actions"][0]["command"].as_str().unwrap();
        commanded(&server, &next.split(' ').skip(1).collect::<Vec<_>>()).1
    };

    let first = runs(&["token", "list", "--limit", "1"]);
    let second = offered(&first);
    let mut both = [&first, &second].map(|said| said["result"]["items"][0].clone());
    both.sort_by_key(|token| token["made"].to_string());
    let [own, other] = both.each_ref().map(|token| token["id"].as_str().unwrap());
    let ended = runs(&["token", "end", other]);
    let left = runs(&["token", "list"]);
    let over = runs(&["token", "end", own]);
    let refused = offered(&over);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(left["result"]["items"], json!([both[0]]));
    for (said, token) in [(&ended, &both[1]), (&over, &both[0])] {
        assert_eq!(said["result"]["id"], token["id"], "{said}");
        let [now, before] = [said, &json!({"result": token})]
            .map(|said| said["result"]["ends"].as_str().unwrap().to_owned());
        assert!(now < before, "{now} is not before {before}");
    }
    let ends = over["result"]["ends"].as_str().unwrap();
    assert_eq!(refused["error"]["code"], "token_ended", "{refused}");
    assert_eq!(
        refused["error"]["message"],
        format!("The request's token was ended at {ends}, before its time.")
    );
}

/// Each ends what is their own, by the credential that it is or by another, and an admin at a page and an automation anybody's; an agent on an admin's laptop ends nobody else's, and is told the same of one that there is not; and each token that was ended opens nothing after, and is a line of the log.
///
/// Scenario: Grace, the first admin of `acme`, is signed in from a browser, and she and Alan, a reporter, have each a laptop's token, the pool `main` one and an automation one. Grace's laptop ends Alan's token, the pool's, an id that no token has, a word that is no id, and the text of Alan's token where an id stands; and then its own, first with a query, and then without. Her page ends Alan's; the automation ends the pool's, twice; and the page ends the id that no token has, and lists what is left. Grace's laptop and Alan's each list the tokens with the token that was ended.
///
/// Expected behavior:
/// - the laptop's first five are one answer, 403 `not_permitted`, and its own end with a query is 422 `bad_request`, and ends nothing;
/// - each other end is 200, with the token's id and the time at which it ended, and the pool's is answered alike both times; but that of no token is 404 `no_object`;
/// - the automation's token is left alone, and the two laptops' open nothing more: 401 `token_ended`, which says that each was ended before its time, and when;
/// - the log's last three lines are the three ends, by Grace through a laptop, by her through the page, and by the automation.
#[tokio::test]
async fn whoever_may_end_a_token_ends_it_and_a_laptop_its_persons_own_alone() {
    let cell = Cell::of("tokens ended").await;
    let kept = Kept::of(&cell, "tokens ended").await;
    let mut browser = Browser::default();
    browser.signs_grace_in(&cell).await;
    let all = shows(&cell, &kept.graces, "GET", "");
    let all = listed(&all);
    let (admin, automation) = (cell.admin, ActorId::numbered(0xa7));
    let graces = named(all, "actor", &json!(admin));
    let pools = named(all, "pool", &json!("main"));
    let alan = &listed(&shows(&cell, &kept.alans, "GET", ""))[0]["actor"].clone();
    let alans = named(all, "actor", alan);
    let nobodys = "/00000000-0000-4000-8000-0000000000f0".to_owned();
    let text = format!("/{}", kept.alans);

    let not_hers = [&alans, &pools, &nobodys, &"/none".to_owned(), &text]
        .map(|named| shows(&cell, &kept.graces, "DELETE", named));
    let asked = shows(&cell, &kept.graces, "DELETE", &format!("{graces}?dry=1"));
    let ends = [
        shows(&cell, &kept.graces, "DELETE", &graces),
        sends(&mut browser, &cell, "DELETE", &alans),
        shows(&cell, &kept.automations, "DELETE", &pools),
    ];
    let again = shows(&cell, &kept.automations, "DELETE", &pools);
    let none = sends(&mut browser, &cell, "DELETE", &nobodys);
    let left = sends(&mut browser, &cell, "GET", "");
    let over = [&kept.graces, &kept.alans].map(|token| shows(&cell, token, "GET", ""));
    let lines = log(cell.test.as_ref().unwrap(), &acme()).await;
    cell.told().await;

    assert_eq!(refused(&not_hers[0]), (403, "not_permitted"));
    for answered in &not_hers {
        assert_eq!(*answered, not_hers[0]);
    }
    assert_eq!(refused(&asked), (422, "bad_request"), "{}", asked.1);
    for ((status, answer), named) in ends.iter().zip([&graces, &alans, &pools]) {
        assert_eq!(*status, 200, "{answer}");
        let ended = &answer["result"];
        let id = ended["id"].as_str().unwrap();
        assert_eq!(*named, format!("/{id}"), "{answer}");
        assert!(all.iter().all(|token| token["ends"] != ended["ends"]));
    }
    assert_eq!(again, ends[2]);
    assert_eq!(refused(&none), (404, "no_object"), "{}", none.1);
    let left: Vec<&Value> = listed(&left).iter().map(|token| &token["type"]).collect();
    assert_eq!(left, ["automation"]);
    for (over, (_, answer)) in over.iter().zip(&ends) {
        assert_eq!(refused(over), (401, "token_ended"), "{}", over.1);
        let ended = answer["result"]["ends"].as_str().unwrap();
        assert_eq!(
            over.1["error"]["message"],
            format!("The request's token was ended at {ended}, before its time.")
        );
    }
    let [.., first, second, third] = lines.as_slice() else {
        panic!("a line for each of the three ends: {lines:?}")
    };
    let wrote = [first, second, third].map(|line| {
        let written = json!(line);
        let id = &written["payload"]["token"];
        json!([
            written["kind"],
            format!("/{}", id.as_str().unwrap()),
            line.via,
            line.actor
        ])
    });
    let expected = [
        (&graces, Via::Laptop, admin),
        (&alans, Via::Page, admin),
        (&pools, Via::Automation, automation),
    ];
    assert_eq!(
        wrote,
        expected.map(|(id, via, actor)| json!(["token.ended", id, via, actor]))
    );
}
