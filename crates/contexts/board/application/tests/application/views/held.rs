// SPDX-License-Identifier: Apache-2.0
//! Who is told the words of a turn that are held, and whom they were meant for: the turn's own kind, the card's engineer and whoever holds `private.read` on its board, and nobody else, whichever way they read the card: its view, the list of its asks, the feed, and what a turn is told; that the card stays where its engineer finds them; and what each is told once an engineer passes them on.

use firstorder_board_application::{
    AsksAsked, Engineer, Judging, MayRead, Presence, Sender, Store, feed, list_asks, turn_card,
};
use serde_json::{Value, json};
use wire::access::{Caller, Classification, Kind, Role, Surface, Turn};
use wire::board::{ActorId, AskId, Command, Create};
use wire::{Code, Open};

use super::HOLDER;
use crate::given::{
    self, Granted, ORGANISATION, card, comment, comment_id, commit, judging, kept, key, pass,
    untaken,
};

/// The guest who creates the card, and so is its reporter.
const GUEST: ActorId = ActorId::numbered(0xe002);

/// The engineer whom the round robin gives the card, whom the policy lists as a reporter where the card is read, so that they hold no `private.read`.
const ENGINEER: ActorId = ActorId::numbered(0xe004);

/// A reporter of the policy's, who is nobody to the card.
const THIRD: ActorId = ActorId::numbered(0xe005);

/// A word that stands in each of the texts that are held, and nowhere else.
const SECRET: &str = "Swordfish";

/// Returns `actor` on the page, with the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// Returns the live turn of `kind` on the card 1, each kind as an actor of its own.
fn turn(kind: Kind) -> Turn {
    Turn {
        actor: match kind {
            Kind::Build => ActorId::numbered(0xd001),
            Kind::Investigate => ActorId::numbered(0xd002),
        },
        kind,
        card: card(1),
        number: wire::flow::TurnNumber::FIRST,
        live: true,
    }
}

/// Returns the policy of the tests, under which an investigation may read private data, [`ENGINEER`] alone is in the round robin, and each person of the tests has their role.
fn policy() -> Judging {
    let mut judging = judging(&["main"]);
    judging.may_read = MayRead {
        build: Classification::Internal,
        investigate: Classification::Restricted,
    };
    judging.engineers = vec![Engineer {
        actor: ENGINEER,
        presence: Presence::Present,
    }];
    judging.listed.extend([
        (HOLDER, Role::Engineer),
        (ENGINEER, Role::Reporter),
        (THIRD, Role::Reporter),
    ]);
    judging
}

/// Returns the command `name` with the arguments `args`.
fn sent(name: &str, args: &Value) -> Command {
    serde_json::from_value(json!({ "command": name, "args": args })).unwrap()
}

/// Has the guest create the card 1, and an investigation comment on it for everyone, ask its reporter a question, and write a note, each text of which holds [`SECRET`]; and returns how many lines the log then holds.
async fn worked(store: &impl Store) -> usize {
    let investigation = Caller::Turn(turn(Kind::Investigate));
    let ask = json!({
        "ask": AskId::numbered(0xf001),
        "kind": "question",
        "to": "reporter",
        "question": format!("{SECRET}?"),
        "options": [{ "key": "yes", "text": format!("{SECRET}, yes.") }],
        "recommend": "yes",
        "need": "missing_context",
    });
    let note = sent("note", &json!({ "text": format!("{SECRET}, noted.") }));
    let mut lines = 0;
    for (by, command, under) in [
        (&on_page(GUEST, Role::Guest), untaken(1), "create"),
        (&investigation, comment(1, SECRET), "comment"),
        (&investigation, sent("ask", &ask), "ask"),
        (&investigation, note, "note"),
    ] {
        let committed = commit(store, &policy(), card(1), &command, by, &key(under), None).await;
        lines += committed.unwrap().seqs.len();
    }
    lines
}

/// The words of an investigation that are held, and whom they were meant for, are told to the engineer whom the card was given, and to whoever holds `private.read` on its board; every other reader of the card is told that they stand there, private and for its engineer, and nothing of them: not by its view, nor by the list of its asks, nor by the feed.
///
/// Scenario: a guest creates the card 1, and an investigation that may read private data comments on it, asks its reporter a question with an option, and writes a note, all in words of one secret; the card, which had no engineer, was given one. Under a policy that lists that engineer and a third as reporters, the card is viewed, its asks are listed and its feed is read by the engineer, by another engineer who holds `private.read`, by the guest, and by the third.
///
/// Expected behavior:
/// - the engineer and the one who holds `private.read` are each told every text, by each way, and for whom the comment and the ask were meant: everyone, and the card's reporter;
/// - the guest and the third are told no text by any way, nor that anything is `held_for` anyone; the view says of the comment that it is private and for the engineer, and of both asks the same, and the feed of the note, to the third, for a guest is told no line of it;
/// - the ask that waits on the comment is of the kind `held`, and holds the comment's words, for whoever is told any.
#[tokio::test]
async fn held_words_are_told_by_no_way_to_whoever_may_not_read_them() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = worked(&store).await;
    let (access, policy, organisation) = (Granted::default(), policy(), ORGANISATION);
    let organisation = organisation.parse().unwrap();

    let mut told = Vec::new();
    for caller in [
        on_page(ENGINEER, Role::Reporter),
        on_page(HOLDER, Role::Engineer),
        on_page(GUEST, Role::Guest),
        on_page(THIRD, Role::Reporter),
    ] {
        let by = (&access, &policy);
        let view = given::viewed(&store, by, &card(1).to_string(), &caller).await;
        let sender = Sender {
            organisation: &organisation,
            caller: &caller,
        };
        let asked = AsksAsked {
            card: Some(card(1)),
            after: None,
            limit: None,
        };
        let asks = list_asks(&store, &access, &policy, &sender, &asked).await;
        let fed = feed(&store, &access, &policy, &sender, None, Some(card(1))).await;
        told.push([
            json!(view.unwrap()),
            json!(asks.unwrap()),
            json!(fed.unwrap()),
        ]);
    }
    empty.remove().await.unwrap();

    for [view, asks, fed] in &told[..2] {
        let for_everyone = json!({ "to": "everyone", "private": false });
        let comment = &view["comments"][0];
        assert_eq!(
            (&comment["body"], &comment["held_for"]),
            (&json!(SECRET), &for_everyone)
        );
        let put = |at: usize| &view["asks"][at]["put"];
        assert_eq!(
            (&put(0)["kind"], &put(0)["question"], &put(0)["held_for"]),
            (&json!("held"), &json!(SECRET), &for_everyone)
        );
        assert_eq!(
            (&put(1)["question"], &put(1)["held_for"]["to"]),
            (&json!(format!("{SECRET}?")), &json!("reporter"))
        );
        // The comment, and its ask's question; the ask's question and its option; and the note, in the feed alone.
        let held = [view, asks, fed].map(|way| way.to_string().matches(SECRET).count());
        assert_eq!(held, [4, 3, 5]);
    }
    let mut read = Vec::new();
    for [view, asks, fed] in &told[2..] {
        for way in [view, asks, fed] {
            let way = way.to_string();
            assert!(!way.contains(SECRET), "{way}");
            assert!(!way.contains("held"), "{way}");
        }
        for one in [&view["comments"][0], &view["asks"][0], &view["asks"][1]] {
            assert_eq!(
                (&one["to"], &one["private"]),
                (&json!("engineer"), &json!(true))
            );
        }
        let (end, items) = fed.as_array().unwrap().split_last().unwrap();
        assert_eq!(end["end"]["why"], "closed");
        read.push(items.len());
        let Some(note) = items.last() else {
            continue;
        };
        assert_eq!(
            (&note["item"]["kind"], &note["item"]["to"]),
            (&json!("note.added"), &json!("engineer"))
        );
    }
    assert_eq!(read, [0, lines]);
}

/// An answer that is held stands where the card's engineer finds it: the investigation that wrote it does not end its card, and moves it into needs a person, where the answer is among what waits for that engineer; and once it is settled the investigation ends the card.
///
/// Scenario: the guest creates the card 1, a question, which waits for no yes. An investigation that may read private data moves it into working, comments on it, moves it into done, and then into needs a person; and the card's engineer lists what waits for them. Another engineer withdraws the ask by which the comment is held, the investigation moves the card into done again, and the first lists once more.
///
/// Expected behavior:
/// - the first move into done is refused `no_such_move`, and every other command commits;
/// - the card's engineer is listed one ask, of the kind `held`, with the comment's words; and then none.
#[tokio::test]
async fn a_held_answer_is_found_by_its_engineer_before_its_card_is_done() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut policy = policy();
    let no_yes = serde_json::from_value(json!({ "gated": false })).unwrap();
    let types = &mut policy.boards[0].types;
    types.insert("question".parse().unwrap(), no_yes);
    let question = Command::Create(Create {
        r#type: Some("question".parse().unwrap()),
        ..given::asked(1)
    });
    let organisation = ORGANISATION.parse().unwrap();
    let engineer = on_page(ENGINEER, Role::Reporter);
    let sender = Sender {
        organisation: &organisation,
        caller: &engineer,
    };
    let theirs = AsksAsked {
        card: None,
        after: None,
        limit: None,
    };
    let access = Granted::default();
    let agent = Caller::Turn(turn(Kind::Investigate));
    let into = |role: &str| sent("move", &json!({ "to": role }));
    let withdrawal = json!({ "ask": comment_id(1), "reason": "It names a customer." });

    let (mut met, mut waits) = (Vec::new(), Vec::new());
    for (by, command) in [
        (&on_page(GUEST, Role::Guest), question),
        (&agent, into("working")),
        (&agent, comment(1, SECRET)),
        (&agent, into("done")),
        (&agent, into("needs_person")),
        (
            &on_page(HOLDER, Role::Engineer),
            sent("withdraw-ask", &withdrawal),
        ),
        (&agent, into("done")),
    ] {
        let key = key(&format!("sent-{}", met.len()));
        let answer = commit(&store, &policy, card(1), &command, by, &key, None).await;
        met.push(answer.map_err(|refusal| refusal.code()).err());
        let asks = list_asks(&store, &access, &policy, &sender, &theirs).await;
        waits.push(json!(asks.unwrap()));
    }
    empty.remove().await.unwrap();

    let refused = Some(Open::Known(Code::NoSuchMove));
    assert_eq!(met, [None, None, None, refused, None, None, None]);
    let found = &waits[4]["items"][0]["ask"];
    assert_eq!(
        (&found["kind"], &found["question"]),
        (&json!("held"), &json!(SECRET))
    );
    let totals = waits.iter().map(|page| page["total"].clone());
    assert_eq!(totals.collect::<Vec<_>>(), [0, 0, 1, 1, 1, 0, 0]);
}

/// Once an engineer passes a held comment on, every reader of the card is told the new comment, which held one it passes on, and nothing of how that one was held, nor whether its words were changed; and it waits for its engineer no more.
///
/// Scenario: on the card of the tests above an engineer passes the investigation's comment on twice, in other words each time; the card's engineer lists what waits for them before and after. Then a build's turn reads the card, and the guest who reported it and a third read its view and its feed.
///
/// Expected behavior:
/// - the card's engineer is listed two asks, and then one;
/// - the build, the guest and the third are each told both comments with their words, and that they pass the first on, by the fields that this test writes out and by no other; and no word that is held, nor that anything is;
/// - the feed gives the third the line of each with what it passes on.
#[tokio::test]
async fn a_held_comment_that_is_passed_on_tells_nobody_how_it_was_held() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    worked(&store).await;
    let (access, policy) = (Granted::default(), policy());
    let organisation = ORGANISATION.parse().unwrap();
    let theirs = AsksAsked {
        card: None,
        after: None,
        limit: None,
    };
    let engineer = on_page(ENGINEER, Role::Reporter);
    let waits = async || {
        let sender = Sender {
            organisation: &organisation,
            caller: &engineer,
        };
        let asks = list_asks(&store, &access, &policy, &sender, &theirs).await;
        asks.unwrap().page.total()
    };

    let before = waits().await;
    let passing = on_page(HOLDER, Role::Engineer);
    for (n, words, under) in [
        (2, "A customer has none.", "passes"),
        (3, "One has none.", "again"),
    ] {
        let (command, key) = (pass(n, 1, words), key(under));
        let sent = commit(&store, &policy, card(1), &command, &passing, &key, None).await;
        sent.unwrap();
    }
    let after = waits().await;
    let build = turn(Kind::Build);
    let read = turn_card(&store, &access, &policy, &organisation, build).await;
    let mut told = vec![json!(read.unwrap())["card"].clone()];
    let guest = on_page(GUEST, Role::Guest);
    let third = on_page(THIRD, Role::Reporter);
    for caller in [&guest, &third] {
        let by = (&access, &policy);
        let view = given::viewed(&store, by, &card(1).to_string(), caller).await;
        told.push(json!(view.unwrap()));
    }
    let sender = Sender {
        organisation: &organisation,
        caller: &third,
    };
    let fed = feed(&store, &access, &policy, &sender, None, Some(card(1))).await;
    let fed = json!(fed.unwrap());
    empty.remove().await.unwrap();

    assert_eq!((before, after), (2, 1));
    for view in &told {
        for (at, n, words) in [(1, 2, "A customer has none."), (2, 3, "One has none.")] {
            let mut comment = view["comments"][at].clone();
            comment.as_object_mut().unwrap().remove("at");
            let whole = json!({
                "comment": comment_id(n),
                "author": HOLDER,
                "via": "page",
                "to": "everyone",
                "private": false,
                "passes": comment_id(1),
                "body": words,
                "revision": 1,
                "standing": "stands",
            });
            assert_eq!(comment, whole);
        }
    }
    let items = fed.as_array().unwrap().iter();
    let passes: Vec<_> = items
        .map(|item| &item["item"]["payload"]["passes"])
        .filter(|passes| !passes.is_null())
        .collect();
    assert_eq!(passes, [&json!(comment_id(1)); 2]);
    told.push(fed);
    for way in told.iter().map(Value::to_string) {
        assert!(!way.contains(SECRET), "{way}");
        assert!(!way.contains("held"), "{way}");
    }
}

/// A private comment that passes held words on tells every reader of the card which comment it passes on, and keeps its own words from a reader whom they are not for.
///
/// Scenario: on the card of the tests above an engineer passes the investigation's comment on privately, for the card's reporter, in other words. The guest, who is that reporter, and a third, whom it is not for, each read the card's view.
///
/// Expected behavior:
/// - each is told that the comment is private, for the reporter, and passes the first on;
/// - the guest is told its words, and the third is told them nowhere in the view.
#[tokio::test]
async fn a_private_comment_that_passes_held_words_on_tells_which_and_not_its_words() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    worked(&store).await;
    let by = (&Granted::default(), &policy());
    let words = "A customer has none.";
    let passing = json!({
        "comment": comment_id(2),
        "passes": comment_id(1),
        "body": words,
        "to": "reporter",
        "private": true,
    });
    let (passing, engineer) = (sent("pass", &passing), on_page(HOLDER, Role::Engineer));
    let key = key("passes");
    let passed = commit(&store, by.1, card(1), &passing, &engineer, &key, None).await;
    passed.unwrap();

    let mut told = Vec::new();
    for caller in [on_page(GUEST, Role::Guest), on_page(THIRD, Role::Reporter)] {
        let view = given::viewed(&store, by, &card(1).to_string(), &caller).await;
        told.push(json!(view.unwrap()));
    }
    empty.remove().await.unwrap();

    for (view, body) in told.iter().zip([Some(&json!(words)), None]) {
        let comment = &view["comments"][1];
        assert_eq!(comment["passes"], json!(comment_id(1)), "{view}");
        assert_eq!(
            (&comment["to"], &comment["private"]),
            (&json!("reporter"), &json!(true))
        );
        assert_eq!(comment.get("body"), body, "{view}");
        assert_eq!(view.to_string().contains(words), body.is_some(), "{view}");
    }
}

/// A turn is told the words that are held of its own kind's turns, as whoever wrote words is; and a turn of another kind is told none, nor whom they were meant for.
///
/// Scenario: on the card of the test above, an investigation's turn and a build's each read their card.
///
/// Expected behavior:
/// - the investigation is told the comment's words and each ask as it was put;
/// - the build is told that the comment and the two asks stand, private and for the engineer, and none of their words, nor that anything is held.
#[tokio::test]
async fn held_words_are_told_to_a_turn_of_their_own_kind_and_to_no_other() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    worked(&store).await;
    let organisation = ORGANISATION.parse().unwrap();

    let mut told = Vec::new();
    for kind in [Kind::Investigate, Kind::Build] {
        let by = (Granted::default(), policy());
        let read = turn_card(&store, &by.0, &by.1, &organisation, turn(kind)).await;
        told.push(json!(read.unwrap()));
    }
    empty.remove().await.unwrap();

    let [own, others] = &told[..] else {
        panic!("one for each kind");
    };
    assert_eq!(own["card"]["comments"][0]["body"], SECRET);
    assert_eq!(own.to_string().matches(SECRET).count(), 4);
    let (said, asks) = (&others["card"]["comments"][0], &others["card"]["asks"]);
    assert_eq!(
        (&said["comment"], &said["to"], &said["private"]),
        (&json!(comment_id(1)), &json!("engineer"), &json!(true))
    );
    assert_eq!((&asks[0]["to"], &asks[1]["to"]), (&said["to"], &said["to"]));
    let whole = others.to_string();
    assert!(!whole.contains(SECRET), "{whole}");
    assert!(!whole.contains("held"), "{whole}");
}
