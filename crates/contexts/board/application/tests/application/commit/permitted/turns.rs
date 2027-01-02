// SPDX-License-Identifier: Apache-2.0
//! What a turn is told: that another card is not its own, then that its attempt has ended, and only then what the check says of it; what a turn's lines name as their cause, and a comment that passes a held one on; and what a create of a turn's asks and takes of the turn's own card, and what that card's turns began under says of it.

use std::num::NonZeroU32;

use board_infrastructure::PostgresStore;
use board_ports::Line;
use board_ports::suite::Stores as _;
use firstorder_board_application::{Declared, Store as _, begin, finish, lock};
use serde_json::json;
use wire::access::{Caller, Classification, Kind, Turn};
use wire::board::{ActorId, Command, Create, PolicyNumber, Seq, Via};
use wire::flow::{TurnNumber, TurnStarted};
use wire::log::Event;
use wire::policy::{Hold, PAUSED, Stops};
use wire::{Code, Sample as _};

use super::hidden::newer_line;
use super::{Door, command, reporter, turn, written};
use crate::act::folded;
use crate::commit::code;
use crate::given::{asked, caller, card, comment, kept, pass, person, platforms, sent, untaken};

/// Writes on the card 1 that its first two turns started, two investigations that each began under `class`, as the engine does, through `store`, which is run as the platform's database role; and returns the line of each start.
async fn started_twice(store: &PostgresStore, class: Classification) -> [Seq; 2] {
    let first = TurnStarted {
        may_read: Some(class.into()),
        ..TurnStarted::samples().swap_remove(0)
    };
    let second = TurnStarted {
        turn: TurnNumber::FIRST.next(),
        ..first.clone()
    };
    let lines = [first, second].map(|started| Line {
        card: Some(card(1)),
        event: Event::TurnStarted(started),
        actor: ActorId::numbered(0xf001),
        via: Via::Engine,
        policy: PolicyNumber::new(NonZeroU32::MIN),
        cause: None,
    });
    let unit = begin(store).await.unwrap();
    let (unit, _) = lock(store, unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, entries) = store.append(unit, &lines).await.unwrap();
    finish(store, unit).await.unwrap();
    [entries[0].seq, entries[1].seq]
}

/// Returns the cause of the last line of the card `n`.
async fn last_cause(store: &PostgresStore, n: u8) -> Option<Seq> {
    let unit = begin(store).await.unwrap();
    let (unit, _) = lock(store, unit, card(n)).await.unwrap();
    let (_, entries) = store.lines(unit, card(n)).await.unwrap();
    entries.last().unwrap().cause
}

/// A line that a turn writes names, as its cause, the line that the turn itself began by, and so says which turn wrote it: on its own card and on a card that it creates. A person's line, which nothing caused, names none.
///
/// Scenario: an engineer creates the card 1, in intake, and comments on it; the engine writes that the card's first turn started, and then its second, each under internal data. The first, a live investigation's, comments on the card; then the second, which is live too, comments on it and creates the card 2 on its board.
///
/// Expected behavior:
/// - the engineer's comment has no cause;
/// - the first turn's comment names the first start, and the second's comment, and its card's creation, the second.
#[tokio::test]
async fn a_turns_lines_name_the_line_that_it_began_by() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let store = &door.store;
    sent(store, card(1), &untaken(1), "create-1").await.unwrap();
    sent(store, card(1), &comment(1, "Drop it."), "words")
        .await
        .unwrap();
    let of_a_person = last_cause(store, 1).await;
    let starts = started_twice(&platforms(&empty), Classification::Internal).await;
    let first = Caller::Turn(turn(Kind::Investigate, 1));
    let second = second_turn();

    let mut causes = Vec::new();
    for (caller, n, command, key) in [
        (&first, 1, comment(2, "Reading."), "first"),
        (&second, 1, comment(3, "Read."), "second"),
        (&second, 2, untaken(2), "creates"),
    ] {
        door.commits(caller, card(n), &command, key, None)
            .await
            .unwrap();
        causes.push(last_cause(store, n).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(of_a_person, None);
    let [began_first, began_second] = starts.map(Some);
    assert_eq!(causes, [began_first, began_second, began_second]);
}

/// A comment that passes a held one on names that one's line as its cause, and so says which turn's words it sends on, each time that the comment is passed on.
///
/// Scenario: an engineer creates the card 1, two investigations of which start under restricted data; the second, which is live, comments on the card, and the comment is held. The engineer passes it on, and then passes it on again.
///
/// Expected behavior:
/// - the cause of each of the engineer's two comments is the line of the held comment.
#[tokio::test]
async fn a_comment_that_passes_a_held_one_on_is_caused_by_its_line() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    let store = &door.store;
    sent(store, card(1), &untaken(1), "create-1").await.unwrap();
    started_twice(&platforms(&empty), Classification::Restricted).await;
    let held = door
        .commits(&second_turn(), card(1), &comment(1, "Read."), "says", None)
        .await
        .unwrap();

    let mut causes = Vec::new();
    for (n, key) in [(2, "passes"), (3, "again")] {
        sent(store, card(1), &pass(n, 1, "Read."), key)
            .await
            .unwrap();
        causes.push(last_cause(store, 1).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(causes, [Some(held.seqs[0]); 2]);
}

/// Returns the live second turn of the card 1, an investigation's.
fn second_turn() -> Caller {
    Caller::Turn(Turn {
        number: TurnNumber::FIRST.next(),
        ..turn(Kind::Investigate, 1)
    })
}

/// A turn of a card whose turns began under more than the policy in force lets its kind read has its words held, on that card and in a card that it creates: so it creates none, since a new card has no private form, and is told so.
///
/// Scenario: the policy lets an investigation read internal data alone. An engineer creates the card 1, and the engine writes that two investigations of it started under restricted data, before the policy said so. The second, which is live, comments on the card and creates the card 2.
///
/// Expected behavior:
/// - the comment is taken, and is answered as one that is held;
/// - the create is refused `bad_request`, and the store holds no card 2.
#[tokio::test]
async fn a_turn_whose_card_began_under_more_creates_no_card() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    started_twice(&platforms(&empty), Classification::Restricted).await;
    let second = second_turn();

    let said = door
        .commits(&second, card(1), &comment(1, "Read."), "says", None)
        .await;
    let filed = door
        .commits(&second, card(2), &untaken(2), "files", None)
        .await;
    let made = door.store.read_card(card(2)).await.unwrap();
    empty.remove().await.unwrap();

    assert!(said.unwrap().held.is_some());
    assert_eq!(code(&filed), Some(Code::BadRequest));
    assert_eq!(made, None);
}

/// A turn that sends an act that is a person's own is told that it is, as a laptop is, and not that it lacks a permission; an act that its kind merely does not do is not permitted to it.
///
/// Scenario: an engineer creates the card 1, in intake; a live build's turn on the card, and then a live investigation's, each accepts it, declines it, waives a check of it, signs it off and closes it.
///
/// Expected behavior:
/// - each turn is refused `person_only` four times, for `card.accept`, `card.decline`, `card.waive` and `card.signoff`, in the sentence that no agent does a person's own act;
/// - each is refused the close `not_permitted`, since the kind does not declare it.
#[tokio::test]
async fn a_turn_that_sends_a_persons_own_act_is_told_that_it_is_a_persons() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let why = "It runs at night.";
    let acts = [
        ("accept", json!({ "brief_revision": 1 })),
        ("decline", json!({ "brief_revision": 1, "reason": why })),
        (
            "waive",
            json!({ "check": "lint", "subject": "card", "reason": why }),
        ),
        (
            "check",
            json!({ "check": "signoff", "subject": "card", "state": "passed" }),
        ),
        ("close", json!({ "how": "answer" })),
    ];

    let mut told = Vec::new();
    for kind in [Kind::Build, Kind::Investigate] {
        let caller = Caller::Turn(turn(kind, 1));
        for (name, args) in &acts {
            let key = format!("{kind:?}-{name}");
            let met = door
                .commits(&caller, card(1), &command(name, args), &key, None)
                .await;
            let refused = written(met);
            told.push((
                refused["code"].clone(),
                refused["details"]["permission"].clone(),
                refused["message"].clone(),
            ));
        }
    }
    empty.remove().await.unwrap();

    let personal = ["card.accept", "card.decline", "card.waive", "card.signoff"];
    let own = personal.map(|permission| {
        let sentence = format!(
            "Only a person may do this, never an agent: `{permission}` is a person's own act."
        );
        (json!("person_only"), json!(permission), json!(sentence))
    });
    let close = (
        json!("not_permitted"),
        json!("card.close"),
        json!(
            "This caller may not do this: their credential does not hold `card.close`, whatever they are granted."
        ),
    );
    let each: Vec<_> = own.into_iter().chain([close]).collect();
    assert_eq!(told, [each.clone(), each].concat());
}

/// A turn whose attempt has ended is told of another card that it is not its own, before that the attempt has ended, and of its own card that it has ended.
///
/// Scenario: an engineer creates the cards 1 and 2; a turn on the card 2, whose attempt has ended, comments on each.
///
/// Expected behavior:
/// - on the card 1 it is refused `not_yours`, and on the card 2 `not_live`.
#[tokio::test]
async fn an_ended_turn_is_told_that_another_card_is_not_its_own_before_that_it_has_ended() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    for n in [1, 2] {
        sent(&door.store, card(n), &untaken(n), &format!("create-{n}"))
            .await
            .unwrap();
    }
    let ended = Caller::Turn(Turn {
        live: false,
        ..turn(Kind::Build, 2)
    });

    let mut met = Vec::new();
    for n in [1, 2] {
        let words = comment(n, "Done.");
        let key = format!("ended-{n}");
        met.push(code(
            &door.commits(&ended, card(n), &words, &key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NotYours), Some(Code::NotLive)]);
}

/// A turn whose kind creates no card is told so before that its attempt has ended, and one whose kind creates them that it has ended.
///
/// Scenario: an engineer creates the card 1; three turns on it each create the card 2: a build's whose attempt has ended, an investigation's whose attempt has ended, and a live build's.
///
/// Expected behavior:
/// - they are refused, in turn, `not_yours`, `not_live` and `not_permitted`.
#[tokio::test]
async fn an_ended_turns_create_is_refused_by_its_kind_before_that_it_has_ended() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let on_first = |kind, live| {
        Caller::Turn(Turn {
            live,
            ..turn(kind, 1)
        })
    };

    let mut met = Vec::new();
    for (key, caller) in [
        ("ended-build", on_first(Kind::Build, false)),
        ("ended-investigation", on_first(Kind::Investigate, false)),
        ("live-build", on_first(Kind::Build, true)),
    ] {
        met.push(code(
            &door.commits(&caller, card(2), &untaken(2), key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(
        met,
        [
            Some(Code::NotYours),
            Some(Code::NotLive),
            Some(Code::NotPermitted),
        ]
    );
}

/// A live turn is told that another card is not its own before that the card is at another revision than it expects.
///
/// Scenario: an engineer creates the cards 1 and 2; a live turn on the card 2 comments on each, expecting the revision 9, which neither is at.
///
/// Expected behavior:
/// - on the card 1 it is refused `not_yours`, and on the card 2 `stale`.
#[tokio::test]
async fn a_turn_is_told_that_another_card_is_not_its_own_before_its_revision() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    for n in [1, 2] {
        sent(&door.store, card(n), &untaken(n), &format!("create-{n}"))
            .await
            .unwrap();
    }
    let on_second = Caller::Turn(turn(Kind::Build, 2));

    let mut met = Vec::new();
    for n in [1, 2] {
        let words = comment(n, "Done.");
        let (key, ninth) = (format!("ninth-{n}"), NonZeroU32::new(9));
        met.push(code(
            &door.commits(&on_second, card(n), &words, &key, ninth).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NotYours), Some(Code::Stale)]);
}

/// A turn whose own card holds a line that a newer program wrote creates no card, and is told so before what its kind may do, since this program decides nothing on such a card.
///
/// Scenario: an engineer creates the card 1, on which a newer program then writes a line; an investigation's turn on it, whose kind creates cards, and a build's, whose kind creates none, each create the card 2, both live.
///
/// Expected behavior:
/// - each is refused `newer_card`.
#[tokio::test]
async fn a_turn_whose_own_card_holds_a_newer_programs_line_creates_no_card() {
    let empty = kept(&["main"]).await;
    let door = Door::on(empty.store(), &["main"]);
    sent(&door.store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    empty.write_by_hand(newer_line(1)).await;

    let mut met = Vec::new();
    for (key, kind) in [("investigation", Kind::Investigate), ("build", Kind::Build)] {
        let caller = Caller::Turn(turn(kind, 1));
        met.push(code(
            &door.commits(&caller, card(2), &untaken(2), key, None).await,
        ));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::NewerCard), Some(Code::NewerCard)]);
}

/// Returns what the policy declares of a tag that holds the turns of whichever card carries it.
fn holding() -> Declared {
    Declared {
        group: None,
        setters: Vec::new(),
        route: None,
        card_type: None,
        acceptance: None,
        hold: Some(Hold { what: Stops::Turns }),
        runner: None,
        requires: Vec::new(),
    }
}

/// A turn's create asks the turn's own card as any other command of the turn does: while a person holds that card it is refused, and makes no card; and where that card was closed or paused, or another tag holds its turns, and the engine has not stopped the turn yet, it is taken, as a comment is.
///
/// Scenario: the policy lets an investigation read internal data alone, so that none of its words is held. An engineer creates the cards 1 to 4, and takes the first, closes the second, pauses the third, and tags the fourth `frozen`; a pause and that tag hold a card's turns. A live investigation's turn on each comments on it, and creates a card.
///
/// Expected behavior:
/// - of the card 1, the comment and the create are both refused `taken`, and the store holds no card that the turn made;
/// - of each other, both commit.
#[tokio::test]
async fn a_turns_create_asks_its_own_card_as_its_comment_does() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    let tags = [PAUSED, "frozen"].map(|tag| (tag.parse().unwrap(), holding()));
    door.judging.tags.extend(tags);
    let acts = [
        command("take", &json!({})),
        command("close", &json!({ "how": "answer" })),
        command("pause", &json!({})),
        command("tag", &json!({ "tag": "frozen" })),
    ];

    let mut met = Vec::new();
    for (n, act) in (1..).zip(&acts) {
        let turned = Caller::Turn(turn(Kind::Investigate, n));
        for (by, to, command, key) in [
            (&caller(), n, &untaken(n), "creates"),
            (&caller(), n, act, "acts"),
            (&turned, n, &comment(n, "Reading."), "says"),
            (&turned, 10 + n, &untaken(10 + n), "files"),
        ] {
            let key = format!("{key}-{n}");
            met.push(code(&door.commits(by, card(to), command, &key, None).await));
        }
    }
    let filed = door.store.read_card(card(11)).await.unwrap();
    empty.remove().await.unwrap();

    let taken = Some(Code::Taken);
    let expected = [[None, None, taken, taken], [None; 4], [None; 4], [None; 4]];
    assert_eq!(met, expected.concat());
    assert_eq!(filed, None);
}

/// A card that a turn files is asked for and owned by the people of the turn's own card, whatever card it grows out of, so that whoever is asked about it is a person: and one is made where nobody else could own it. That the turn sent it is told by its actor.
///
/// Scenario: no owner of the policy has an actor. A reporter creates the card 1, and an engineer makes themselves its owner; the engineer creates the card 2. A live investigation's turn on the card 1 creates the card 3, and then the card 4, out of the card 2.
///
/// Expected behavior:
/// - the reporter reported each, the engineer owns each, and the actor of the investigation's agents created each.
#[tokio::test]
async fn a_card_that_a_turn_files_is_its_own_cards_peoples() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    door.judging.first_owner = None;
    let investigation = Caller::Turn(turn(Kind::Investigate, 1));
    let owned = command("set-owner", &json!({ "owner": person() }));
    let out_of_another = Command::Create(Create {
        from: Some(card(2)),
        ..asked(4)
    });
    for (by, n, command, key) in [
        (&reporter(), 1, &untaken(1), "create-1"),
        (&caller(), 1, &owned, "owned"),
        (&caller(), 2, &untaken(2), "create-2"),
        (&investigation, 3, &untaken(3), "files-3"),
        (&investigation, 4, &out_of_another, "files-4"),
    ] {
        door.commits(by, card(n), command, key, None).await.unwrap();
    }

    let mut filed = Vec::new();
    for n in [3, 4] {
        let made = folded(door.store.read_card(card(n)).await.unwrap());
        filed.push([made.reporter, made.owner, made.creator]);
    }
    empty.remove().await.unwrap();

    let people = [*reporter().actor(), person(), *investigation.actor()];
    assert_eq!(filed, [people, people]);
}
