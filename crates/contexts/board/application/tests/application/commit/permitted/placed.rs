// SPDX-License-Identifier: Apache-2.0
//! What a create that names no board, or a card that it grows out of, tells its caller of a closed board, which is nothing; and whoever a card may name as its owner or its engineer, who reads the card on a closed board.

use std::future::Future;
use std::num::NonZeroU32;

use board_infrastructure::PostgresStore;
use board_infrastructure::testing::Empty;
use firstorder_board_application::{Engineer, Presence, Store as _};
use serde_json::json;
use wire::Code;
use wire::access::{At, Caller, Kind, Role};
use wire::board::{ActorId, Command, Create, PolicyNumber};

use super::closed::member;
use super::{Door, command, guest, on_page, reporter, turn};
use crate::act::folded;
use crate::commit::code;
use crate::given::{self, asked, board, caller, card, files, first_owner, kept, key, person};

/// Returns a create of the card numbered `n` on `on`, or on no board that it names, that grows out of the card numbered `from`.
fn growing(n: u8, on: Option<&str>, from: Option<u8>) -> Command {
    Command::Create(Create {
        board: on.map(board),
        from: from.map(card),
        ..asked(n)
    })
}

/// Closes the board `closed` of `door`'s policy, and opens every other.
fn close(door: &mut Door<PostgresStore>, closed: &[&str]) {
    for stated in &mut door.judging.boards {
        stated.open = !closed.contains(&stated.id.as_str());
    }
}

/// A create that names no board goes to the one board that its caller sees, and where they see none or several is refused by how many they see, so that a closed board is neither named nor counted to whoever holds nothing on it.
///
/// Scenario: the policy states `main` and `side`. A member, a guest, who reads no board and may create on an open one, and an engineer whom the policy lists, each create a card and name no board: while both boards are open, once `main` is closed, and once both are. Last, under a policy that states `main` alone and closes it, the member creates another card, under a key of its own.
///
/// Expected behavior:
/// - while both are open, each is refused `bad_ref`, and told that they see 2;
/// - once `main` is closed, the member's card and the guest's are on `side`, and the engineer is told that they see 2;
/// - once both are closed, the member and the guest are told that they see none, and the engineer still 2;
/// - under the policy of the one board, the member is told that they see none, and not its name.
#[tokio::test]
async fn a_create_that_names_no_board_goes_to_the_one_board_that_its_caller_sees() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    let member = member(&door.access);

    let mut met = Vec::new();
    let closings: [&[&str]; 3] = [&[], &["main"], &["main", "side"]];
    for (n, closed) in (1..).zip(closings) {
        close(&mut door, closed);
        for (tens, by) in (0..).zip([&member, &guest(), &caller()]) {
            met.push(unnamed(&door, n + 10 * tens, by).await);
        }
    }
    let mut on = Vec::new();
    for n in [2, 12] {
        on.push(folded(door.store.read_card(card(n)).await.unwrap()).board);
    }
    door.judging.boards.truncate(1);
    let alone = unnamed(&door, 4, &member).await;
    empty.remove().await.unwrap();

    let refused = |sentence: &str| Some((Code::BadRef, sentence.to_owned()));
    let several = refused("The create names no board, and this caller sees 2: name one.");
    let none = refused("The create names no board, and this caller sees none.");
    assert_eq!(
        met[..3],
        [several.clone(), several.clone(), several.clone()]
    );
    assert_eq!(met[3..6], [None, None, several.clone()]);
    assert_eq!(on, [board("side"), board("side")]);
    assert_eq!(met[6..], [none.clone(), none.clone(), several]);
    assert_eq!(alone, none);
}

/// Creates the card numbered `n` by `by`, naming no board, under a key of its own, and returns what it is refused, its code and its sentence, or none where it commits.
async fn unnamed(door: &Door<PostgresStore>, n: u8, by: &Caller) -> Option<(Code, String)> {
    let key = format!("unnamed-{n}");
    let made = door
        .commits(by, card(n), &growing(n, None, None), &key, None)
        .await;
    let sentence = made.as_ref().err().map(ToString::to_string);
    code(&made).zip(sentence)
}

/// A create that names no board answers under its key what it did, whatever boards its caller sees by then; and a turn's goes to its own card's board, the one that it sees.
///
/// Scenario: an engineer creates the card 9 on `main`, and the policy closes `main`; a member creates the card 2, naming no board; the policy opens `main`, and the member sends that create again under its key; then an investigation's turn on the card 9 creates the card 3, naming no board.
///
/// Expected behavior:
/// - the member's create commits both times, though they see two boards by the second;
/// - the card 2 is on `side`, and the card 3 on `main`.
#[tokio::test]
async fn a_create_that_names_no_board_keeps_its_answer_and_a_turns_goes_to_its_own_board() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    let member = member(&door.access);
    let own = growing(9, Some("main"), None);
    door.commits(&caller(), card(9), &own, "own", None)
        .await
        .unwrap();

    let mut met = Vec::new();
    for closed in [&["main"][..], &[]] {
        close(&mut door, closed);
        met.push(unnamed(&door, 2, &member).await);
    }
    let investigation = Caller::Turn(turn(Kind::Investigate, 9));
    met.push(unnamed(&door, 3, &investigation).await);
    let mut on = Vec::new();
    for n in [2, 3] {
        on.push(folded(door.store.read_card(card(n)).await.unwrap()).board);
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [None, None, None]);
    assert_eq!(on, [board("side"), board("main")]);
}

/// Sends the create of the card 1 that names no board, by `by`, as [`unnamed`] does, and does `between` once its board was found and before its unit reads the policy: another unit holds the create's key until then.
async fn found_before(
    (empty, door): (&Empty, &Door<PostgresStore>),
    by: &Caller,
    between: impl Future<Output = ()>,
) -> Option<(Code, String)> {
    let unit = door.store.begin().await.unwrap();
    let (holding, _) = door
        .store
        .receipt(unit, *by.actor(), &key("unnamed-1"))
        .await
        .unwrap();
    let (met, ()) = tokio::join!(unnamed(door, 1, by), async {
        empty.waiter().await.unwrap();
        between.await;
        drop(holding);
    });
    met
}

/// A create whose board is closed after it was found, and before the create's own unit, is refused `busy`, and its key keeps nothing: the same create sent again goes to the board that its caller sees by then.
///
/// Scenario: the policy states `main` and `side`, and closes `main`; a member creates the card 1, naming no board; once its board is found, another policy is kept, which opens `main` and closes `side`; then the member sends the same create again under its key, judged by that policy.
///
/// Expected behavior:
/// - the first is refused `busy`, and the store holds no card 1;
/// - the second commits, and the card is on `main`.
#[tokio::test]
async fn a_create_whose_board_is_closed_before_its_unit_is_busy_and_goes_where_its_caller_then_sees()
 {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    let member = member(&door.access);
    close(&mut door, &["main"]);

    let first = Box::pin(found_before((&empty, &door), &member, async {
        let unit = door.store.begin().await.unwrap();
        let unit = door.store.lock_policy(unit).await.unwrap();
        let another = files(&["side", "main"]);
        let (unit, _) = door.store.keep_policy(unit, &another).await.unwrap();
        door.store.finish(unit).await.unwrap();
    }))
    .await;
    let after_first = door.store.read_card(card(1)).await.unwrap();
    door.judging.policy = PolicyNumber::new(NonZeroU32::new(2).unwrap());
    close(&mut door, &["side"]);
    let second = unnamed(&door, 1, &member).await;
    let made = door.store.read_card(card(1)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(first.map(|(code, _)| code), Some(Code::Busy));
    assert!(after_first.is_none(), "{after_first:?}");
    assert_eq!(second, None);
    assert_eq!(folded(made).board, board("main"));
}

/// A create whose caller no longer sees the board that was found for it, since their grant there was revoked before the create's own unit, is told how many boards they see by then, and not the name of the one found.
///
/// Scenario: the policy states `main` and `side`, and closes both; a person whom it does not list holds the role `engineer` at `side`, and creates the card 1, naming no board; once its board is found, their grant is revoked; then they send the same create again under its key.
///
/// Expected behavior:
/// - each is refused `bad_ref`, and told that they see none;
/// - the store holds no card 1.
#[tokio::test]
async fn a_create_whose_caller_no_longer_sees_the_board_found_is_told_nothing_of_it() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    close(&mut door, &["main", "side"]);
    let engineer = on_page(0xe019, Role::Guest);
    let at = At::Board(board("side"));
    door.access.give(*engineer.actor(), "engineer", at);

    let first = found_before((&empty, &door), &engineer, async {
        door.access.revoke(*engineer.actor());
    })
    .await;
    let second = unnamed(&door, 1, &engineer).await;
    let made = door.store.read_card(card(1)).await.unwrap();
    empty.remove().await.unwrap();

    let none = "The create names no board, and this caller sees none.";
    assert_eq!(first, Some((Code::BadRef, none.to_owned())));
    assert_eq!(second, first);
    assert!(made.is_none(), "{made:?}");
}

/// A create whose caller is given a role at another board after its board was found, and before the create's own unit, goes to the board that was found, though they see two by then.
///
/// Scenario: the policy states `main` and `side`, and closes `main`; a member creates the card 1, naming no board; once its board is found, they are given the role `engineer` at `main`; then they create the card 2, naming no board.
///
/// Expected behavior:
/// - the first commits, and the card 1 is on `side`;
/// - the second is refused `bad_ref`, and told that they see 2.
#[tokio::test]
async fn a_create_whose_caller_is_given_another_board_meanwhile_goes_to_the_one_found() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    close(&mut door, &["main"]);
    let member = member(&door.access);

    let first = found_before((&empty, &door), &member, async {
        let at = At::Board(board("main"));
        door.access.give(*member.actor(), "engineer", at);
    })
    .await;
    let made = door.store.read_card(card(1)).await.unwrap();
    let second = unnamed(&door, 2, &member).await;
    empty.remove().await.unwrap();

    assert_eq!(first, None);
    assert_eq!(folded(made).board, board("side"));
    let several = "The create names no board, and this caller sees 2: name one.";
    assert_eq!(second, Some((Code::BadRef, several.to_owned())));
}

/// A create that grows out of a card that its caller may not read is as one that grows out of a card that is not there: it commits, keeps the id that it was given, and takes nobody's name from that card. A turn's takes its people from the turn's own card, whatever card it grows out of.
///
/// Scenario: the reporter whom the policy lists creates the card 1 on `main`, and the card 6 on `side`, where an engineer creates the card 7; and the policy closes `main`. A member creates the card 2 on `side`, out of the card 1, and the card 3, out of the card 9, which nobody created; an engineer creates the card 4 there, out of the card 1; and an investigation's turn on the card 6 creates the card 8 there, out of its own, and the card 10, out of the card 7. While `main` is open, the member creates the card 5 out of the card 1, and a guest creates the card 11 out of it too.
///
/// Expected behavior:
/// - each commits, and holds the id that it was given as what it grew out of;
/// - the member reported the cards 2 and 3 alike, and the check was asked as often for the one as for the other;
/// - the reporter reported the cards 4 and 5, whose creators read the card 1, and the cards 8 and 10, as they did the turn's own;
/// - the guest reported the card 11, since they do not read the card that it grew out of.
#[tokio::test]
async fn a_create_takes_nothing_of_a_card_that_its_caller_may_not_read() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    let member = member(&door.access);
    for (n, on, by) in [
        (1, "main", reporter()),
        (6, "side", reporter()),
        (7, "side", caller()),
    ] {
        let theirs = growing(n, Some(on), None);
        door.commits(&by, card(n), &theirs, &format!("theirs-{n}"), None)
            .await
            .unwrap();
    }
    let investigation = Caller::Turn(turn(Kind::Investigate, 6));

    let (mut met, mut asked) = (Vec::new(), Vec::new());
    for (n, from, by, closed) in [
        (2, 1, &member, "main"),
        (3, 9, &member, "main"),
        (4, 1, &caller(), "main"),
        (8, 6, &investigation, "main"),
        (10, 7, &investigation, "main"),
        (5, 1, &member, "none"),
        (11, 1, &guest(), "none"),
    ] {
        close(&mut door, &[closed]);
        let create = growing(n, Some("side"), Some(from));
        let before = door.access.asked();
        door.commits(by, card(n), &create, &format!("out-{n}"), None)
            .await
            .unwrap();
        asked.push(door.access.asked() - before);
        let made = folded(door.store.read_card(card(n)).await.unwrap());
        met.push((made.from, made.reporter));
    }
    empty.remove().await.unwrap();

    let (members, first) = (*member.actor(), *reporter().actor());
    assert_eq!(
        met,
        [
            (Some(card(1)), members),
            (Some(card(9)), members),
            (Some(card(1)), first),
            (Some(card(6)), first),
            (Some(card(7)), first),
            (Some(card(1)), first),
            (Some(card(1)), *guest().actor()),
        ]
    );
    assert_eq!(asked[0], asked[1]);
}

/// Whoever may be named a card's owner or its engineer reads the card, on a closed board too, and whoever holds nothing there is named neither.
///
/// Scenario: the policy lists an owner, an engineer whom it assigns work to and a reporter, and an admin holds the role by a grant; it closes `main`, where the engineer creates the card 1. The card is given to each of them as its owner, and to the engineer as its engineer, and each then reads it; and it is given so to a member and to a guest.
///
/// Expected behavior:
/// - each of the first four is made its owner, and the engineer its engineer, and each reads the card;
/// - the member and the guest are refused `not_an_owner` and `not_an_engineer`.
#[tokio::test]
async fn whoever_may_be_named_on_a_closed_boards_card_reads_it() {
    let empty = kept(&["main"]).await;
    let mut door = Door::on(empty.store(), &["main"]);
    close(&mut door, &["main"]);
    let admin = on_page(0xe015, Role::Owner);
    door.access.give(*admin.actor(), "admin", At::Organisation);
    door.judging.roles.insert(*admin.actor(), Role::Owner);
    door.judging.engineers = vec![Engineer {
        actor: person(),
        presence: Presence::Present,
    }];
    let first = growing(1, Some("main"), None);
    door.commits(&caller(), card(1), &first, "first", None)
        .await
        .unwrap();
    let naming = |name: &str, field: &str, who: ActorId| command(name, &json!({ field: who }));

    let mut named = Vec::new();
    let owner = on_page(0xe000, Role::Owner);
    assert_eq!(*owner.actor(), first_owner());
    for reader in [&owner, &reporter(), &admin, &caller()] {
        let who = *reader.actor();
        let mut commands = vec![naming("set-owner", "owner", who)];
        if who == person() {
            commands.push(naming("assign", "engineer", who));
        }
        let key = format!("name-{who}");
        named.extend(door.each(&caller(), &key, &commands).await);
        let by = (&door.access, &door.judging);
        let view = given::viewed(&door.store, by, "PA-1", reader).await;
        assert_eq!(view.unwrap().owner, Some(who));
    }
    let mut refused = Vec::new();
    for nobody in [member(&door.access), guest()] {
        let who = *nobody.actor();
        for sent in [
            naming("set-owner", "owner", who),
            naming("assign", "engineer", who),
        ] {
            let key = format!("no-{who}-{}", refused.len());
            let answer = door.commits(&caller(), card(1), &sent, &key, None).await;
            refused.push(code(&answer));
        }
    }
    empty.remove().await.unwrap();

    assert_eq!(named, [None; 5]);
    let neither = [Some(Code::NotAnOwner), Some(Code::NotAnEngineer)];
    assert_eq!(refused, [neither, neither].concat());
}
