// SPDX-License-Identifier: Apache-2.0
//! What a person who is signed in from a browser is told at a page of an agent's words that are held: all of them as the card's engineer or an engineer of its board, and as anybody else that they stand there and nothing that they say. Who is told them by each way of reading a card is held over the use cases, in the board's `views/held.rs`.

use board_application::{Addressed, Doing, Sender, Sent, agent, commit, judging};
use serde_json::{Value, json};
use wire::access::{Caller, Kind, Turn};
use wire::board::{ActorId, Command, Committed};
use wire::flow::TurnNumber;

use super::acts::{OURS, card, sends};
use super::browsers::{Browser, Cell};
use super::whole::ALAN;
use crate::calls::{CARD, cards_of};
use crate::organisations::{acme, files};
use crate::policy::folder;

/// The words that an investigation writes, which nothing else holds.
pub(super) const WORDS: &str = "The customer is at Swordfish Lane.";

/// The comment that holds them, and the ask that waits on it.
pub(super) const COMMENT: &str = "00000000-0000-4000-8000-0000000000c1";

/// Puts in force in `cell` the tests' policy, for the test `name`, which lists Grace as an owner, and Alan as `role`, or not at all where that is none.
pub(super) async fn lists_alan(cell: &Cell, name: &str, role: Option<&str>) {
    let mut policy = files(&folder(name, "OPS", "grace@example.com"));
    let grace = "[[person]]\nemail = \"grace@example.com\"\nname = \"Grace\"\nrole = \"owner\"\n";
    let alan = role.map(|role| {
        format!("\n[[person]]\nemail = \"alan@example.com\"\nname = \"Alan\"\nrole = \"{role}\"\n")
    });
    let people = format!("{grace}{}", alan.unwrap_or_default());
    policy.insert("people.toml".to_owned(), people);
    cell.is_under(&policy).await;
}

/// Signs Alan in to `cell` from `browser`, once Grace, whose issuer knows him, was signed in.
pub(super) async fn signs_alan_in(cell: &Cell, browser: &mut Browser) {
    cell.test.as_ref().unwrap().kept(ALAN).await.unwrap();
    let sent = browser.asks(cell);
    let mut claims = cell.says_of_grace(&sent).await;
    claims["sub"] = json!("alan");
    claims["email"] = json!("alan@example.com");
    cell.gives(&claims);
    browser.goes(cell, &sent.back("two"));
}

/// Writes [`WORDS`] for everyone as the comment [`COMMENT`] of the card 1 of `acme`, as a live turn of its investigation, by the use case that the turns' endpoint calls, on the database that `cell` serves from.
pub(super) async fn investigated(cell: &Cell) -> Committed {
    let store = board_infrastructure::PostgresStore::new(cell.bound());
    let access = access_infrastructure::PostgresStore::new(cell.bound());
    let judging = judging(&store, &access, Doing::Sending).await.unwrap();
    let actor = agent(&store, &access, Kind::Investigate, ActorId::numbered(0xd1)).await;
    let caller = Caller::Turn(Turn {
        actor: actor.unwrap(),
        kind: Kind::Investigate,
        card: CARD.parse().unwrap(),
        number: TurnNumber::FIRST,
        live: true,
    });
    let args = json!({ "comment": COMMENT, "body": WORDS });
    let command: Command =
        serde_json::from_value(json!({ "command": "comment", "args": args })).unwrap();
    let sender = Sender {
        organisation: &acme(),
        caller: &caller,
    };
    let sent = Sent {
        card: &Addressed::Id(CARD.parse().unwrap()),
        command: &command,
        key: &"investigated".parse().unwrap(),
        expect: None,
    };
    let done = commit(&store, &access, &judging, &sender, &sent).await;
    done.unwrap()
}

/// Returns what a page of the program's own, in `browser`, is told of the card 1 of `acme`, and of the asks that wait for its person.
pub(super) fn told(cell: &Cell, browser: &mut Browser) -> [Value; 2] {
    let card = format!("{}/{CARD}", cards_of("acme"));
    [card.as_str(), "/v1/orgs/acme/asks"].map(|path| {
        let (status, mut answer) = browser.sends(cell, "GET", path, &[OURS], "").json();
        assert_eq!(status, 200, "{answer}");
        answer["result"].take()
    })
}

/// A person who is signed in from a browser is told at a page the words of an investigation that are held where they are the card's engineer, or read private words on its board; and as a guest or a reporter of the organisation they are told that the comment and its ask stand there, and nothing that either says, though the card is their own. No policy of theirs need say that the words are held.
///
/// Scenario: the policy of `acme` lists Grace, its first admin, as an owner, and no engineer; she and Alan, a member whom it does not list, are each signed in from a browser. Alan creates the card 1 from a page, and an investigation of it comments there for everyone. Grace asks for the card, and for what waits for her; Alan asks for both as a guest, as a reporter and as an engineer, as the policy comes to list him; and Grace withdraws the ask from a page, and asks again.
///
/// Expected behavior:
/// - the investigation is answered that its words are held;
/// - Grace, whom the round robin gave the card, is told the words and that they were meant for everyone; the one ask that waits for her is of the kind `held` and holds them; and once she withdraws it, none waits;
/// - Alan, as a guest and as a reporter, is told of one comment and of one ask, each private and for the engineer, and nowhere a word of them, nor that they are held; and as an engineer he is told the words;
/// - nothing waits for Alan, whatever he is.
#[tokio::test]
async fn a_person_at_a_page_is_told_held_words_as_their_role_reads_them() {
    let cell = Cell::of("held at a page").await;
    let (mut hers, mut his) = (Browser::default(), Browser::default());
    lists_alan(&cell, "held at a page", None).await;
    hers.signs_grace_in(&cell).await;
    signs_alan_in(&cell, &mut his).await;
    let one = card(CARD, "fo", &[]);
    let created = sends(&mut his, &cell, "1", &cards_of("acme"), &one);

    let written = investigated(&cell).await;
    let to_grace = told(&cell, &mut hers);
    let mut to_alan = vec![told(&cell, &mut his)];
    for role in ["reporter", "engineer"] {
        lists_alan(&cell, "held at a page", Some(role)).await;
        to_alan.push(told(&cell, &mut his));
    }
    let path = format!("{}/{CARD}/withdraw-ask", cards_of("acme"));
    let withdrawal = json!({ "ask": COMMENT, "reason": "It names a customer." });
    let withdrawn = sends(&mut hers, &cell, "2", &path, &withdrawal);
    let [_, after] = told(&cell, &mut hers);
    let grace = cell.admin;
    cell.told().await;

    assert_eq!(created.status(), 200, "{}", created.0);
    assert_eq!(withdrawn.status(), 200, "{}", withdrawn.0);
    assert!(written.held.is_some(), "{written:?}");
    let [card, asks] = &to_grace;
    let for_everyone = json!({ "to": "everyone", "private": false });
    let comment = &card["comments"][0];
    assert_eq!(card["engineer"], json!(grace));
    assert_eq!(
        (&comment["body"], &comment["held_for"]),
        (&json!(WORDS), &for_everyone)
    );
    let ask = &asks["items"][0]["ask"];
    assert_eq!(
        (&ask["ask"], &ask["kind"], &ask["question"]),
        (&json!(COMMENT), &json!("held"), &json!(WORDS))
    );
    assert_eq!((&asks["total"], &after["total"]), (&json!(1), &json!(0)));
    for [card, asks] in &to_alan[..2] {
        for one in [&card["comments"][0], &card["asks"][0]] {
            assert_eq!(
                (&one["to"], &one["private"]),
                (&json!("engineer"), &json!(true))
            );
        }
        let whole = format!("{card}{asks}");
        assert!(!whole.contains("Swordfish"), "{whole}");
        assert!(!whole.contains("held"), "{whole}");
    }
    assert_eq!(to_alan[2][0]["comments"][0]["body"], WORDS);
    assert!(to_alan.iter().all(|[_, asks]| asks["total"] == 0));
}
