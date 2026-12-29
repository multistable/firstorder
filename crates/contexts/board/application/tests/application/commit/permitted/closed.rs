// SPDX-License-Identifier: Apache-2.0
//! A board that the policy closes: to whoever holds nothing on it, it and its cards are as ones that are not there; and to whoever holds a role on it, as an open one's.

use serde_json::Value;
use wire::Code;
use wire::access::{At, Caller, Kind, Role};

use super::hidden::untaken_on;
use super::{Door, Judging, Store, edit, guest, listing, on_page, reporter, turn, written};
use crate::commit::code;
use crate::given::{Granted, board, caller, card, comment, first_owner, head, kept};
use crate::twisted::{Twist, Twisted};

/// Returns the policy of [`listing`] that states `boards`, with the board `closed` closed.
fn closing(boards: &[&str], closed: &str) -> Judging {
    let mut judging = listing(boards);
    for stated in &mut judging.boards {
        stated.open = stated.id != board(closed);
    }
    judging
}

/// Returns a person whom no policy lists, and gives them the role `member` at the organisation.
fn member(access: &Granted) -> Caller {
    let member = on_page(0xe018, Role::Guest);
    access.give(*member.actor(), "member", At::Organisation);
    member
}

/// Returns what `caller` is refused of a comment on the card 1 and of an edit of it, of the same two sent to the card 2, which nobody created, and of a create on `main`, as the card numbered `n`; none where it commits.
async fn told<S: Store>(door: &Door<S>, caller: &Caller, n: u8) -> [Option<Value>; 5] {
    let words = comment(n, "Seen.");
    let commands = [
        (1, words.clone()),
        (1, edit()),
        (2, words),
        (2, edit()),
        (n, untaken_on(n, "main")),
    ];
    let mut told = [const { None }; 5];
    for (at, ((to, command), met)) in commands.iter().zip(&mut told).enumerate() {
        let key = format!("told-{at}");
        let answer = door.commits(caller, card(*to), command, &key, None).await;
        *met = answer.is_err().then(|| written(answer));
    }
    told
}

/// Returns the code of each refusal of `told`.
fn codes(told: &[Option<Value>]) -> Vec<Option<&str>> {
    told.iter()
        .map(|refusal| refusal.as_ref()?["code"].as_str())
        .collect()
}

/// A closed board is as one that is not there to whoever holds nothing on it, though they reported one of its cards before it was closed.
///
/// Scenario: while `main` is open, a guest whom the policy does not list creates the card 1 on it; then the policy closes it, and the guest, and a person who holds the role `member` alone, each comment on the card 1, edit it, send the same two to the card 2, which nobody created, and create a card on `main`; and the guest creates one on `none`, which the policy does not state.
///
/// Expected behavior:
/// - each command to the card 1 is refused `no_card`, in every word as the one to the card 2;
/// - each create is refused `bad_ref`, and the guest's on `main` in the words of the one on `none` but for the board's id;
/// - the log's head does not move once `main` is closed.
#[tokio::test]
async fn a_closed_board_is_not_there_to_whoever_holds_nothing_on_it() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    door.commits(&guest(), card(1), &untaken_on(1, "main"), "create-1", None)
        .await
        .unwrap();
    door.judging = closing(&["main", "side"], "main");
    let before = head(&door.store).await;

    let guests = told(&door, &guest(), 3).await;
    let members = told(&door, &member(&door.access), 4).await;
    let unstated = door
        .commits(&guest(), card(5), &untaken_on(5, "none"), "none", None)
        .await;
    let after = head(&door.store).await;
    empty.remove().await.unwrap();

    let hidden = Some("no_card");
    for told in [&guests, &members] {
        assert_eq!(
            codes(told),
            [hidden, hidden, hidden, hidden, Some("bad_ref")]
        );
        assert_eq!(told[..2], told[2..4]);
    }
    assert_eq!(
        guests[4].as_ref().unwrap()["message"],
        "The policy states no board `main`."
    );
    assert_eq!(
        written(unstated)["message"],
        "The policy states no board `none`."
    );
    assert_eq!(after, before);
}

/// An open board answers whoever a closed one is not there to by what they may do on it, so that it is the closing alone that hides the board.
///
/// Scenario: a guest whom the policy does not list creates the card 1 on `main`, which the policy leaves open; the guest, and a person who holds the role `member` alone, each comment on the card 1, edit it, send the same two to the card 2, which nobody created, and create a card on `main`.
///
/// Expected behavior:
/// - the guest comments on the card that they reported and creates, and may not edit it;
/// - the member reads the card, and so is told that they may do neither, and creates;
/// - the card 2 is `no_card` to both.
#[tokio::test]
async fn an_open_board_answers_whoever_a_closed_one_does_not() {
    let empty = kept(&["main", "side"]).await;
    let door = Door::on(empty.store(), &["main", "side"]);
    door.commits(&guest(), card(1), &untaken_on(1, "main"), "create-1", None)
        .await
        .unwrap();

    let guests = told(&door, &guest(), 3).await;
    let members = told(&door, &member(&door.access), 4).await;
    empty.remove().await.unwrap();

    let (hidden, refused) = (Some("no_card"), Some("not_permitted"));
    assert_eq!(codes(&guests), [None, refused, hidden, hidden, None]);
    assert_eq!(codes(&members), [refused, refused, hidden, hidden, None]);
}

/// Returns each sort of caller who holds a role on every board of the tests, by its name, and gives in `door` what each holds by a grant.
fn holders<S>(door: &mut Door<S>) -> [(&'static str, Caller); 6] {
    let granted = member(&door.access);
    let admitted = on_page(0xe019, Role::Guest);
    for on in ["main", "side"] {
        let at = || At::Board(board(on));
        door.access.give(*granted.actor(), "engineer", at());
        door.access.give(*admitted.actor(), "guest", at());
    }
    let admin = on_page(0xe015, Role::Owner);
    door.access.give(*admin.actor(), "admin", At::Organisation);
    door.judging.roles.insert(*admin.actor(), Role::Owner);
    let owner = on_page(0xe000, Role::Owner);
    assert_eq!(owner.actor(), &first_owner());
    [
        ("granted", granted),
        ("admitted", admitted),
        ("admin", admin),
        ("owner", owner),
        ("engineer", caller()),
        ("reporter", reporter()),
    ]
}

/// Whoever holds a role on a closed board is answered there as on an open one, and so is a turn on its own card there.
///
/// Scenario: the policy closes `main` and leaves `side` open; an engineer creates a card on each; on each board, a member granted `engineer` there, a guest admitted there, an admin by a grant, the owner, the engineer and the reporter whom the policy lists each create a card and comment on the engineer's; then an investigation's turn on the engineer's card does so too.
///
/// Expected behavior:
/// - on both boards, each create commits, and so does each comment but the admitted guest's, who sees their own cards alone, and is refused `no_card`.
#[tokio::test]
async fn a_closed_board_answers_whoever_holds_a_role_on_it_as_an_open_one() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    door.judging = closing(&["main", "side"], "main");
    let holders = holders(&mut door);

    let mut met = Vec::new();
    for (on, theirs) in [("main", 1), ("side", 2)] {
        let opened = untaken_on(theirs, on);
        door.commits(&caller(), card(theirs), &opened, on, None)
            .await
            .unwrap();
        let turns = Caller::Turn(turn(Kind::Investigate, theirs));
        let mut on_it = Vec::new();
        for (n, (name, caller)) in (theirs * 10..).zip(holders.iter().chain([&("turn", turns)])) {
            let (creates, says) = (format!("{on}-creates"), format!("{on}-says"));
            let made = door
                .commits(caller, card(n), &untaken_on(n, on), &creates, None)
                .await;
            let said = door
                .commits(caller, card(theirs), &comment(n, "Seen."), &says, None)
                .await;
            on_it.push((*name, code(&made), code(&said)));
        }
        met.push(on_it);
    }
    empty.remove().await.unwrap();

    let expected = [
        ("granted", None, None),
        ("admitted", None, Some(Code::NoCard)),
        ("admin", None, None),
        ("owner", None, None),
        ("engineer", None, None),
        ("reporter", None, None),
        ("turn", None, None),
    ];
    assert_eq!(met[0], expected, "on the closed board");
    assert_eq!(met[1], expected, "on the open board");
}

/// A card on a board that the policy does not state is judged as one on a closed board, so that only whoever would see it there is told of the program's own bug.
///
/// Scenario: a guest whom the policy does not list creates the card 1 on `side`; then, under a policy that states `main` alone, the guest, a person who holds the role `member` alone, the reporter whom the policy lists and an engineer each comment on it.
///
/// Expected behavior:
/// - the guest, though they reported it, and the member are refused `no_card`;
/// - the reporter and the engineer are refused `bug`.
#[tokio::test]
async fn a_card_on_a_board_that_the_policy_does_not_state_is_as_on_a_closed_one() {
    let empty = kept(&["main", "side"]).await;
    let mut door = Door::on(empty.store(), &["main", "side"]);
    door.commits(&guest(), card(1), &untaken_on(1, "side"), "create-1", None)
        .await
        .unwrap();
    door.judging = listing(&["main"]);

    let mut met = Vec::new();
    for caller in [guest(), member(&door.access), reporter(), caller()] {
        met.extend(door.each(&caller, "said", &[comment(1, "Seen.")]).await);
    }
    empty.remove().await.unwrap();

    let (hidden, bug) = (Some(Code::NoCard), Some(Code::Bug));
    assert_eq!(met, [hidden, hidden, bug, bug]);
}

/// A card that holds a line that a newer program wrote does not say its board, so it is told of to whoever reads the cards of every board, and to nobody from whom one of the boards is closed.
///
/// Scenario: an engineer creates the card 1 on `main`; through a store whose lock of a card reads a newer program's line, a person who holds the role `member` alone comments on it while both boards are open; then the policy closes `side`, and the member and the engineer each comment on it.
///
/// Expected behavior:
/// - while both are open, the member is refused `newer_card`;
/// - once `side` is closed, the member is refused `no_card`, and the engineer `newer_card`.
#[tokio::test]
async fn a_closed_board_that_its_caller_does_not_read_hides_a_newer_programs_card() {
    let empty = kept(&["main", "side"]).await;
    let plain = Door::on(empty.store(), &["main", "side"]);
    plain
        .commits(&caller(), card(1), &untaken_on(1, "main"), "create-1", None)
        .await
        .unwrap();
    let mut newer = Door::on(Twisted::new(empty.store(), Twist::Newer), &["main", "side"]);
    let member = member(&newer.access);
    let words = [comment(1, "Seen.")];

    let mut met = newer.each(&member, "open", &words).await;
    newer.judging = closing(&["main", "side"], "side");
    for caller in [member, caller()] {
        met.extend(newer.each(&caller, "closed", &words).await);
    }
    empty.remove().await.unwrap();

    let (hidden, told) = (Some(Code::NoCard), Some(Code::NewerCard));
    assert_eq!(met, [told, hidden, told]);
}
