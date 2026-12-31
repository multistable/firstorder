// SPDX-License-Identifier: Apache-2.0
//! The list of the asks that wait, as each caller is answered it: that one for everyone waits for the card's own people and not for whoever reads its board; what a page tells of each ask and what stands beside it; that a board which the policy hides is in it; whose private words it shows; who is refused it; and what becomes of a page of which this program does not read a line.

use std::num::NonZeroU16;

use board_infrastructure::PostgresStore;
use board_ports::Line;
use board_ports::suite::{ByHand, Stores as _};
use firstorder_board_application::{AsksAsked, Judging, Sender, list_asks};
use serde_json::{Value, json};
use wire::access::{At, Caller, Kind, Role, Surface, Turn};
use wire::board::{
    ActorId, Addressee, AskId, AskKind, AskOption, AskPut, AsksPage, CardId, Need, Seq,
};
use wire::log::Event;
use wire::{Code, Refusal};

use super::listed::{ANOTHER, Boards, READER, made, reader, standing, written};
use crate::commit::code;
use crate::given::{self, Granted, ORGANISATION, board, card, judging, kept};

/// The question of each ask here.
const QUESTION: &str = "Does the export keep the header?";

/// Returns the ask `n`, a plain question for `to` that offers two options and recommends the first, as it is put.
fn ask(n: u128, to: Addressee) -> AskPut {
    let option = |key: &str, text: &str| AskOption {
        key: key.parse().unwrap(),
        text: text.to_owned(),
    };
    AskPut {
        ask: AskId::numbered(n),
        kind: AskKind::Question.into(),
        to: to.into(),
        private: false,
        question: QUESTION.to_owned(),
        options: vec![option("keep", "Keep it."), option("drop", "Drop it.")],
        recommend: Some("keep".parse().unwrap()),
        default: None,
        reversible: true,
        blocking: false,
        need: Need::ProductDecision.into(),
    }
}

/// Returns the line that puts `ask` on the card `n`, of the board `on`.
fn put(n: u8, on: &str, ask: AskPut) -> Line {
    Line {
        event: Event::AskPut(ask),
        ..made(n, on, |_| {})
    }
}

/// Returns the page that `asked` names, as `caller` is answered it under `judging`, where `access` holds the grants.
async fn listed(
    store: &PostgresStore,
    (access, judging): (&Granted, &Judging),
    caller: &Caller,
    asked: &AsksAsked,
) -> Result<AsksPage, Box<Refusal>> {
    let sender = Sender {
        organisation: &ORGANISATION.parse().unwrap(),
        caller,
    };
    list_asks(store, access, judging, &sender, asked).await
}

/// The asks that wait for the caller.
const THEIRS: AsksAsked = AsksAsked {
    card: None,
    after: None,
    limit: None,
};

/// Returns every ask that waits on `card`.
fn on(card: CardId) -> AsksAsked {
    AsksAsked {
        card: Some(card),
        ..THEIRS
    }
}

/// Returns what `page` says as JSON, with the line of each ask in the place of the ask.
fn by_lines(page: &AsksPage) -> Value {
    let mut page = serde_json::to_value(page).unwrap();
    let items = page["items"].take();
    let lines = items.as_array().unwrap().iter();
    page["items"] = lines.map(|item| item["ask"]["line"].clone()).collect();
    page
}

/// Returns `actor`, themselves, on the page, of the role `role`.
fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// An ask for everyone waits for those who have a part in its card, and not for whoever may read the card's board, though each of these reads the ask on its card.
///
/// Scenario: on `main`, open to the organisation, stands the card 1, which one person reported and owns, with an ask for everyone. That person, and an engineer who is nobody to the card, each list what waits for them, and then what waits on the card.
///
/// Expected behavior:
/// - the person is listed the ask, one in all, on `main`;
/// - the engineer is listed none, of none, on no board, and is told so in words;
/// - each is listed it on its card, one in all, with its question.
#[tokio::test]
async fn an_ask_for_everyone_waits_for_the_cards_own_people_and_not_for_whoever_reads_its_board() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |_| {}),
        put(1, "main", ask(1, Addressee::Everyone)),
    ];
    written(&store, "main", &lines).await;

    let by = (&Granted::default(), &judging(&["main"]));
    let mut met = Vec::new();
    for caller in [on_page(ANOTHER, Role::Guest), given::caller()] {
        for asked in [THEIRS, on(card(1))] {
            met.push(listed(&store, by, &caller, &asked).await.unwrap());
        }
    }
    empty.remove().await.unwrap();

    let one = json!({
        "items": [2],
        "count": 1,
        "total": 1,
        "truncated": false,
        "boards": ["main"],
        "place": 2,
    });
    let none = json!({
        "items": [],
        "count": 0,
        "total": 0,
        "truncated": false,
        "guidance": "No ask that the caller may see waits among those that were asked for.",
        "boards": [],
        "place": 2,
    });
    let said: Vec<Value> = met.iter().map(by_lines).collect();
    assert_eq!(said, [one.clone(), one.clone(), none, one]);
    let of_the_card = serde_json::to_value(&met[3]).unwrap();
    assert_eq!(of_the_card["items"][0]["ask"]["question"], QUESTION);
}

/// A page tells of each ask what a person reads to decide, and of its card what they find it by; and beside it stand how many wait for its caller and the boards that hold those, whichever page is read, and nothing of an ask that waits for somebody else.
///
/// Scenario: the caller reported the card 1, a feature on `main` whose title hides something, and the card 2, on `side`, which has no type; somebody else reported the card 3, on `third`. On each stands an ask for its reporter, and on the card 1 one for its engineer, whom it lacks, too. The caller lists what waits for them one ask at a time.
///
/// Expected behavior:
/// - the first page tells the card 1's ask whole, says that more of the two stand after it, and after which line the next page begins;
/// - the page after that line tells the card 2's, with no type of its card, and says neither;
/// - each says two in all, on `main` and `side`, and that the log's last line is the line 7.
#[tokio::test]
async fn a_page_of_asks_stands_beside_the_total_and_the_boards_of_the_callers_own() {
    let boards = ["main", "side", "third"];
    let empty = kept(&boards).await;
    let store = empty.store();
    let first = [
        made(1, "main", |made| {
            made.reporter = READER;
            "Export\u{202e}".clone_into(&mut made.title);
        }),
        put(1, "main", ask(1, Addressee::Reporter)),
        put(1, "main", ask(2, Addressee::Engineer)),
    ];
    written(&store, "main", &first).await;
    let second = [
        made(2, "side", |made| {
            made.reporter = READER;
            made.r#type = None;
        }),
        put(2, "side", ask(3, Addressee::Reporter)),
    ];
    written(&store, "side", &second).await;
    let third = [
        made(3, "third", |_| {}),
        put(3, "third", ask(4, Addressee::Reporter)),
    ];
    written(&store, "third", &third).await;

    let by = (&Granted::default(), &judging(&boards));
    let mut met = Vec::new();
    for after in [None, Seq::new(2)] {
        let asked = AsksAsked {
            after,
            limit: Some(1),
            ..THEIRS
        };
        met.push(listed(&store, by, &reader(), &asked).await.unwrap());
    }
    empty.remove().await.unwrap();

    let whole = serde_json::to_value(&met[0]).unwrap();
    let asked = whole["items"][0]["ask"]["asked"].clone();
    assert_eq!(
        whole["items"],
        json!([{"ask": {
            "line": 2,
            "ask": "00000000-0000-0000-0000-000000000001",
            "kind": "question",
            "asked": asked,
            "private": false,
            "question": QUESTION,
            "options": [
                {"key": "keep", "text": "Keep it."},
                {"key": "drop", "text": "Drop it."},
            ],
            "recommend": "keep",
            "card": {
                "id": "00000000-0000-0000-0000-000000000001",
                "key": "PA-1",
                "title": "Export\u{202e}",
                "title_hides": true,
                "board": "main",
                "type": "feature",
                "revision": 3,
            },
        }}])
    );
    let last = serde_json::to_value(&met[1]).unwrap();
    assert_eq!(last["items"][0]["ask"]["card"].get("type"), None);
    let beside = json!({
        "items": [5],
        "count": 1,
        "total": 2,
        "truncated": false,
        "boards": ["main", "side"],
        "place": 7,
    });
    let mut cut = beside.clone();
    cut["items"] = json!([2]);
    cut["truncated"] = json!(true);
    cut["after"] = json!("2");
    cut["guidance"] = json!("More of the 2 stand after these.");
    assert_eq!([by_lines(&met[0]), by_lines(&met[1])], [cut, beside]);
}

/// An ask on a card of a board that the policy hides is listed to whom it waits for, though a list of cards leaves that board out: no other list would say that it waits.
///
/// Scenario: the policy hides `side`, on which stands a card that the caller reported, with an ask for its reporter. They list what waits for them.
///
/// Expected behavior:
/// - they are listed the ask, one in all, on `side`.
#[tokio::test]
async fn an_ask_on_a_hidden_board_is_listed_to_whom_it_waits_for() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let lines = [
        made(1, "side", |made| made.reporter = READER),
        put(1, "side", ask(1, Addressee::Reporter)),
    ];
    written(&store, "side", &lines).await;
    let mut judging = standing(Boards::Open);
    judging.boards[1].hidden = true;

    let by = (&Granted::default(), &judging);
    let page = listed(&store, by, &reader(), &THEIRS).await.unwrap();
    empty.remove().await.unwrap();

    let page = by_lines(&page);
    let told = (&page["items"], &page["total"], &page["boards"]);
    assert_eq!(told, (&json!([2]), &json!(1), &json!(["side"])));
}

/// A list shows the words of a private ask to those to whom a view of its card shows them, and to every other reader of the card says that it stands there, and nothing of what it asks.
///
/// Scenario: on `main` stands the card 1, which one person reported, with a private ask for its reporter, whose question hides something. What waits on the card is listed, and the card is viewed, by the reporter, by an engineer who is nobody to the card and holds `private.read` on its board, and by another reporter of the policy's, who holds no such permission.
///
/// Expected behavior:
/// - the reporter and the engineer are each told its question, that it hides something, its options and its recommendation, and each view shows the ask as it was put;
/// - the third is told that it is private, its kind and its card, and no question, no option, no recommendation and nothing of hidden text; and their view leaves the same out.
#[tokio::test]
async fn a_private_asks_words_are_listed_to_whom_a_view_of_its_card_shows_them() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let hiding = format!("{QUESTION}\u{202e}");
    let private = AskPut {
        private: true,
        question: hiding.clone(),
        ..ask(1, Addressee::Reporter)
    };
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", private),
    ];
    written(&store, "main", &lines).await;
    let third = ActorId::numbered(0xe023);
    let mut judging = judging(&["main"]);
    judging.listed.insert(third, Role::Reporter);

    let by = (&Granted::default(), &judging);
    let (mut asks, mut viewed) = (Vec::new(), Vec::new());
    for caller in [reader(), given::caller(), on_page(third, Role::Reporter)] {
        let page = listed(&store, by, &caller, &on(card(1))).await.unwrap();
        let page = serde_json::to_value(page).unwrap();
        asks.push(page["items"][0]["ask"].clone());
        let view = given::viewed(&store, by, &card(1).to_string(), &caller).await;
        viewed.push(view.unwrap().asks[0].put.is_some());
    }
    empty.remove().await.unwrap();

    assert_eq!(viewed, [true, true, false]);
    let mut whole = asks[2].clone();
    assert_eq!(
        (&whole["private"], &whole["kind"], &whole["card"]["key"]),
        (&json!(true), &json!("question"), &json!("PA-1"))
    );
    assert_eq!(whole["options"], json!([]));
    for left_out in ["question", "put_hides", "recommend"] {
        assert_eq!(whole.get(left_out), None, "{left_out}: {whole}");
    }
    whole["question"] = json!(hiding);
    whole["put_hides"] = json!(true);
    whole["options"] = json!([
        {"key": "keep", "text": "Keep it."},
        {"key": "drop", "text": "Drop it."},
    ]);
    whole["recommend"] = json!("keep");
    assert_eq!(asks[..2], [whole.clone(), whole]);
}

/// A caller whose credential holds no read of a card is refused the list, and is not told that nothing waits; a turn, which reads its own card by its id, is listed none, nor any of its card; and a guest is listed none of a card that they do not read.
///
/// Scenario: another's card stands on `main` with an ask for everyone. An automation, the live turn of that card and a guest who is nobody to it each list what waits for them, and what waits on the card.
///
/// Expected behavior:
/// - the automation is refused `not_permitted` each time, in words that name `card.read`;
/// - the turn is listed none, of none, on no board, and is told no place of the log;
/// - the guest is listed none, of none, on no board.
#[tokio::test]
async fn whoever_reads_no_card_is_refused_the_asks_or_listed_none() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |_| {}),
        put(1, "main", ask(1, Addressee::Everyone)),
    ];
    written(&store, "main", &lines).await;
    let turn = Caller::Turn(Turn {
        actor: ANOTHER,
        kind: Kind::Build,
        card: card(1),
        live: true,
    });

    let by = (&Granted::default(), &judging(&["main"]));
    let (mut refused, mut empties) = (Vec::new(), Vec::new());
    for asked in [THEIRS, on(card(1))] {
        let automation = Caller::Automation { actor: ANOTHER };
        refused.push(listed(&store, by, &automation, &asked).await);
        for caller in [&turn, &reader()] {
            let page = listed(&store, by, caller, &asked).await.unwrap();
            empties.push((page.page.total(), page.boards.len(), page.place));
        }
    }
    empty.remove().await.unwrap();

    for refused in refused {
        let refused = refused.unwrap_err();
        assert_eq!(refused.code(), Code::NotPermitted);
        assert!(refused.to_string().contains("`card.read`"), "{refused}");
    }
    let (of_the_turn, of_the_guest) = ((0, 0, None), (0, 0, Seq::new(2)));
    assert_eq!(
        empties,
        [of_the_turn, of_the_guest, of_the_turn, of_the_guest]
    );
}

/// An ask that waits for the caller and whose line this program does not read is not passed over in silence: the page that would hold it is refused, as a read of its card is; and a page that would not is answered, and counts it.
///
/// Scenario: the caller reported the card 1 on `main`, with an ask for its reporter, and the card 2, on which a line written by hand stands for an ask of another shape, that a newer program put for its reporter too, as the card's row says. They list what waits for them, what comes after that line, and what waits on the card 1. Then the payload of the card 1's ask is spoilt by hand, and they list what waits on it again.
///
/// Expected behavior:
/// - what waits for them is refused `newer_card`, naming the card 2 by its key;
/// - what comes after that line is answered: none, of two;
/// - what waits on the card 1 is answered, its one ask, and once that is spoilt it is refused `bug`.
#[tokio::test]
async fn an_ask_that_this_program_does_not_read_refuses_the_page_that_would_hold_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", ask(1, Addressee::Reporter)),
        made(2, "main", |made| made.reporter = READER),
    ];
    written(&store, "main", &lines).await;
    let newer = ByHand::Line {
        card: Some(card(2)),
        kind: "ask.put".to_owned(),
        v: NonZeroU16::new(2).unwrap(),
    };
    empty.write_by_hand(newer).await;
    let waits = "UPDATE cards SET asks = '[{\"line\":4,\"for\":[\"00000000-0000-0000-0000-00000000e021\"]}]' WHERE number = 2";
    empty.kept(waits).await.unwrap();

    let by = (&Granted::default(), &judging(&["main"]));
    let past = AsksAsked {
        after: Seq::new(4),
        ..THEIRS
    };
    let both = listed(&store, by, &reader(), &THEIRS).await;
    let mut answered = Vec::new();
    for asked in [past, on(card(1))] {
        let page = by_lines(&listed(&store, by, &reader(), &asked).await.unwrap());
        answered.push((page["items"].clone(), page["total"].clone()));
    }
    empty
        .write_by_hand(ByHand::Payload(2, "{}".to_owned()))
        .await;
    let spoilt = listed(&store, by, &reader(), &on(card(1))).await;
    empty.remove().await.unwrap();

    let both = both.unwrap_err();
    assert_eq!(both.code(), Code::NewerCard, "{both}");
    assert!(both.to_string().contains("`PA-2`"), "{both}");
    assert_eq!(answered, [(json!([]), json!(2)), (json!([2]), json!(1))]);
    assert_eq!(code(&spoilt), Some(Code::Bug));
}

/// A card that is hidden from the caller is answered as one that is not there, whatever its lines hold: that a line of it does not read is said to nobody who may not read the card.
///
/// Scenario: the caller, who is given a role on `side` alone, reported the cards 1 and 2 on `main`, each with an ask for its reporter, the card 2's private. By hand the ask of the card 1 is spoilt, and so is the line that created the card 2. While `main` is closed, and then while it is open, they list what waits for them, what waits on each card, and what waits on a card that is not there.
///
/// Expected behavior:
/// - while it is closed, each of the four is the same page: none, of none, on no board, as the log stood at its line 4;
/// - while it is open, what waits for them and what waits on the card 1 are refused `bug`;
/// - and the card 2's ask is listed without its question, since nobody can say who reads the private words of a card that does not fold.
#[tokio::test]
async fn a_hidden_card_whose_line_does_not_read_is_answered_as_one_that_is_not_there() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let private = AskPut {
        private: true,
        ..ask(2, Addressee::Reporter)
    };
    let lines = [
        made(1, "main", |made| made.reporter = READER),
        put(1, "main", ask(1, Addressee::Reporter)),
        made(2, "main", |made| made.reporter = READER),
        put(2, "main", private),
    ];
    written(&store, "main", &lines).await;
    for spoilt in [2, 3] {
        let spoilt = ByHand::Payload(spoilt, "{}".to_owned());
        empty.write_by_hand(spoilt).await;
    }

    let access = Granted::default();
    access.give(READER, "viewer", At::Board(board("side")));
    let mut met = Vec::new();
    for boards in [Boards::Closed, Boards::Open] {
        let judging = standing(boards);
        for asked in [THEIRS, on(card(1)), on(card(2)), on(card(9))] {
            met.push(listed(&store, (&access, &judging), &reader(), &asked).await);
        }
    }
    empty.remove().await.unwrap();

    let none = json!({
        "items": [],
        "count": 0,
        "total": 0,
        "truncated": false,
        "guidance": "No ask that the caller may see waits among those that were asked for.",
        "boards": [],
        "place": 4,
    });
    let open = met.split_off(4);
    let closed: Vec<Value> = met.iter().map(|page| json!(page.as_ref().ok())).collect();
    assert_eq!(closed, vec![none.clone(); 4]);
    assert_eq!([code(&open[0]), code(&open[1])], [Some(Code::Bug); 2]);
    let second = json!(open[2].as_ref().ok());
    let told = &second["items"][0]["ask"];
    assert_eq!(
        (&told["line"], told.get("question")),
        (&json!(4), None),
        "{second}"
    );
    assert_eq!(json!(open[3].as_ref().ok()), none);
}

/// A page of asks ends before its answer is longer than a client reads, and the next goes on from its last ask.
///
/// Scenario: the caller reported a card on which eleven asks for its reporter wait, each with a question of 174763 characters that JSON writes in six bytes each, so 1 MiB of them. They list what waits for them, and then what comes after the last ask of that page.
///
/// Expected behavior:
/// - the first page holds the first nine, whose questions are 9 MiB as JSON, says that it was cut, and is no longer than 10 MiB as JSON;
/// - the second holds the two others.
#[tokio::test]
async fn a_page_of_asks_ends_before_its_answer_is_longer_than_a_client_reads() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let long = |n| AskPut {
        question: "\u{1}".repeat(174_763),
        ..ask(n, Addressee::Reporter)
    };
    let mut lines = vec![made(1, "main", |made| made.reporter = READER)];
    lines.extend((1..=11).map(|n| put(1, "main", long(n))));
    written(&store, "main", &lines).await;

    let by = (&Granted::default(), &judging(&["main"]));
    let first = listed(&store, by, &reader(), &THEIRS).await.unwrap();
    let after = first.page.after().and_then(|after| after.parse().ok());
    let rest = AsksAsked {
        after: after.and_then(Seq::new),
        ..THEIRS
    };
    let rest = listed(&store, by, &reader(), &rest).await.unwrap();
    empty.remove().await.unwrap();

    let lines = |page: &AsksPage| by_lines(page)["items"].clone();
    assert_eq!(lines(&first), json!([2, 3, 4, 5, 6, 7, 8, 9, 10]));
    assert!(first.page.truncated());
    let bytes = serde_json::to_vec(&first).unwrap().len();
    assert!(bytes <= 10 * 1024 * 1024, "{bytes}");
    assert_eq!(lines(&rest), json!([11, 12]));
}
