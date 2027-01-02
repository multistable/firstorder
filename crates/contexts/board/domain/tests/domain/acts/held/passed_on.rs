// SPDX-License-Identifier: Apache-2.0
//! Law 89: a held comment that an engineer passes on, by a comment of their own that names it: whom it is for, what becomes of its ask, and which comment is not passed on.

use firstorder_board_domain::{Card, Settled, Settling, decide, evolve};
use serde_json::json;
use wire::Open;
use wire::access::{Caller, Role as PersonRole};
use wire::board::{
    ActorId, Addressee, AskId, AskKind, Command, CommentAdded, CommentId, Move, Pass, Role, Seq,
    WithdrawComment,
};
use wire::log::Event;

use super::{PRIVATE_TOO, ask, comment, folded, investigation, met, team, withdrawing};
use crate::fixtures::{ada, engineer, entry, grace, id, in_role, now, person};
use crate::table::marked;

/// The words that an engineer writes in the place of those that were held.
const CHANGED: &str = "One customer has no policy.";

/// Returns the card of the table of commands, worked on, with the investigation's comments 63, for everyone, and 65, for the reporter alone, both held, and its question 64, held too.
fn holding() -> Card {
    let team = team(PRIVATE_TOO);
    let written = [
        comment(63, None, None),
        comment(65, Some(Addressee::Reporter), Some(true)),
        ask(64, AskKind::Question),
    ];
    let start = in_role(&marked(), Role::Working);
    written.iter().fold(start, |card, command| {
        let lines = met(Some(&card), command, &investigation(), &team).unwrap();
        folded(card, &lines)
    })
}

/// Returns the command that passes the comment `passes` on, by the comment 90 with the words [`CHANGED`], for `to` and private as `private` says.
fn pass(passes: u128, to: Option<Addressee>, private: Option<bool>) -> Pass {
    Pass {
        comment: id(90),
        passes: id(passes),
        body: CHANGED.to_owned(),
        to,
        private,
    }
}

/// Returns the line that passes the comment `passes` on, as [`pass`] sends it, for whom `meant` names and private as it says.
fn passed(passes: u128, meant: (Addressee, bool)) -> Event {
    let (to, private) = meant;
    Event::CommentAdded(CommentAdded {
        comment: id(90),
        reply_to: None,
        to: to.into(),
        private,
        held_for: None,
        passes: Some(id(passes)),
        body: CHANGED.to_owned(),
    })
}

/// Returns `card` once `caller` sent `command` to it: each line is theirs, and the first is numbered `seq`.
fn then(card: &Card, command: Pass, caller: &Caller, seq: u64) -> Card {
    let command = Command::Pass(command);
    let written = met(Some(card), &command, caller, &team(PRIVATE_TOO)).unwrap();
    let mut after = Some(card.clone());
    for (event, seq) in written.iter().zip(seq..) {
        after = evolve(after, &entry(seq, caller, now(), event));
    }
    after.unwrap()
}

/// Returns how the ask of the held comment `n` is settled on `card`; none where it waits.
fn settled(card: &Card, n: u128) -> Option<Settled> {
    card.asks[&id::<AskId>(n)].settled.clone()
}

/// Returns how an ask is settled that an act of `by` settled.
fn by_act(by: ActorId) -> Settled {
    let how = Settling::Answered {
        option: None,
        words: None,
    };
    Settled { by, at: now(), how }
}

/// Words that are passed on are for whom the agent meant them, and private where it sent them so, unless the engineer says otherwise of either; for everyone on the card they are never private.
///
/// Scenario: ada passes on the comment 63, which was meant for everyone, and 65, which was meant for the reporter alone, with words of her own: first saying nothing of whom they are for; then for the reporter, with no word on private; then 65 for the engineer, with no word on private and then privately, and for everyone with no word on private; and last 65 as no private words, naming nobody and then the reporter.
///
/// Expected behavior:
/// - each writes one line, `comment.added`, which names the held comment and holds ada's words, and nothing says that they were held, nor that they were changed;
/// - the first two are for everyone, and for the reporter and private;
/// - the next two are for the reporter, 63 not private and 65 private, as the agent sent each;
/// - the fifth, for somebody other than whom the agent meant, is private still, as the agent sent the words, and so is the sixth, which says so; the seventh is for everyone and not private;
/// - the last two are for the reporter and not private.
#[test]
fn words_are_passed_on_to_whom_the_agent_meant_them_unless_the_engineer_says() {
    let card = holding();
    let team = team(PRIVATE_TOO);
    let (all, theirs, ours) = (
        Addressee::Everyone,
        Addressee::Reporter,
        Addressee::Engineer,
    );

    for (command, line) in [
        (pass(63, None, None), passed(63, (all, false))),
        (pass(65, None, None), passed(65, (theirs, true))),
        (pass(63, Some(theirs), None), passed(63, (theirs, false))),
        (pass(65, Some(theirs), None), passed(65, (theirs, true))),
        (pass(65, Some(ours), None), passed(65, (ours, true))),
        (pass(65, Some(ours), Some(true)), passed(65, (ours, true))),
        (pass(65, Some(all), None), passed(65, (all, false))),
        (pass(65, None, Some(false)), passed(65, (theirs, false))),
        (
            pass(65, Some(theirs), Some(false)),
            passed(65, (theirs, false)),
        ),
    ] {
        let command = Command::Pass(command);
        let written = met(Some(&card), &command, &engineer(), &team);
        assert_eq!(written, Ok(vec![line]), "{command:?}");
    }
}

/// The first comment that passes a held one on settles its ask, and no other; the held comment stays as it was kept, and the card where it was, on which a turn then does what the ask kept it from.
///
/// Scenario: ada passes the comment 63 on, on a card where another comment and a question are held beside it; then she passes the other on, and the investigation, which was kept from it, moves the card into done.
///
/// Expected behavior:
/// - the ask of 63 is answered by ada, at her line's time, with no option and no words, and the two others wait;
/// - the comment 63 is as it was, and the card is in its role still;
/// - the card's new comment is ada's, names 63, and is the card's line that she wrote;
/// - the move is refused while the second comment waits, and taken once it is passed on.
#[test]
fn the_first_comment_that_passes_a_held_one_on_settles_its_ask_alone() {
    let card = holding();
    let done = Command::Move(Move { to: Role::Done });
    let into_done = |card: &Card| {
        let question = Card {
            card_type: Some("question".parse().unwrap()),
            ..card.clone()
        };
        let team = team(PRIVATE_TOO);
        met(Some(&question), &done, &investigation(), &team).is_ok()
    };

    let once = then(&card, pass(63, None, None), &engineer(), 81);
    let other = Pass {
        comment: id(91),
        ..pass(65, None, None)
    };
    let twice = then(&once, other, &engineer(), 82);

    assert_eq!(settled(&once, 63), Some(by_act(ada())));
    assert_eq!((settled(&once, 65), settled(&once, 64)), (None, None));
    let held = id::<CommentId>(63);
    assert_eq!(once.comments[&held], card.comments[&held]);
    assert_eq!(once.role, Open::Known(Role::Working));
    let new = &once.comments[&id::<CommentId>(90)];
    assert_eq!(
        (new.author, new.passes, Some(new.line)),
        (ada(), Some(held), Seq::new(81))
    );
    assert!(!into_done(&once));
    assert!(into_done(&twice));
}

/// A held comment that was passed on already is passed on again as one more comment, and refused nothing; its ask tells the first still, and one that was withdrawn tells its withdrawal.
///
/// Scenario: ada passes the comment 63 on, and then grace does, and ada once more; of another card ada withdraws the ask of 63, and then passes the comment on.
///
/// Expected behavior:
/// - each is taken, and the first card holds three comments that name 63;
/// - its ask was settled by ada, as it stood after the first;
/// - the other card's ask stands as ada's withdrawal left it.
#[test]
fn a_comment_passed_on_again_is_one_more_comment_and_its_ask_tells_the_first() {
    let card = holding();
    let graces = person(grace(), PersonRole::Engineer);
    let as_comment = |n| Pass {
        comment: id(n),
        ..pass(63, None, None)
    };

    let first = then(&card, as_comment(90), &engineer(), 81);
    let second = then(&first, as_comment(91), &graces, 82);
    let third = then(&second, as_comment(92), &engineer(), 83);
    let team = team(PRIVATE_TOO);
    let taken_back = met(Some(&card), &withdrawing(63), &engineer(), &team).unwrap();
    let withdrawn = folded(card, &taken_back);
    let after = then(&withdrawn, as_comment(90), &engineer(), 84);

    let naming = third.comments.values();
    let naming = naming.filter(|comment| comment.passes == Some(id(63)));
    assert_eq!(naming.count(), 3);
    assert_eq!(settled(&first, 63), Some(by_act(ada())));
    assert_eq!(settled(&third, 63), settled(&first, 63));
    assert_ne!(settled(&withdrawn, 63), None);
    assert_eq!(settled(&after, 63), settled(&withdrawn, 63));
}

/// What is not held, what was taken back and what the card does not have is not passed on, nor words for somebody whom this program does not know; each refusal says what to do. The words are held to what every comment's are.
///
/// Scenario: ada passes on the comment 99, which the card does not have; her own 30, which is not held; 63 once the investigation withdrew it; and 65, which was sent privately, as a newer program's agent meant it for somebody of a sort that this one does not know, naming nobody and then the reporter. Then she passes 63 on with no words, and privately for everyone.
///
/// Expected behavior:
/// - the first is refused `no_comment`, and the next three `bad_request`, each in the sentence that this test writes out;
/// - the one that names the reporter is taken, for the reporter and private, as the agent sent the words;
/// - no words are `empty_words`, and private words for everyone `bad_request`, as of a comment that passes nothing on.
#[test]
fn what_is_not_held_or_was_withdrawn_is_not_passed_on() {
    let card = holding();
    let team = team(PRIVATE_TOO);
    let withdraw = Command::WithdrawComment(WithdrawComment { comment: id(63) });
    let gone = met(Some(&card), &withdraw, &investigation(), &team).unwrap();
    let withdrawn = folded(card.clone(), &gone);
    let mut newer = card.clone();
    let meant = newer.comments.get_mut(&id::<CommentId>(65)).unwrap();
    meant.held_for.as_mut().unwrap().to = Open::Unknown(json!("the_night_shift"));
    let to = |card: &Card, command: Pass| {
        let command = Command::Pass(command);
        let refused = decide(Some(card), &command, &engineer(), &team, now()).unwrap_err();
        let said = json!(refused);
        (said["code"].clone(), said["message"].clone())
    };

    for (card, passes, code, sentence) in [
        (
            &card,
            99,
            "no_comment",
            "The card has no comment of the id that it passes on.",
        ),
        (
            &card,
            30,
            "bad_request",
            "The comment that it passes on is not held, so there is nothing to pass on: send the words as a comment that passes nothing on.",
        ),
        (
            &withdrawn,
            63,
            "bad_request",
            "The comment that it passes on was withdrawn, and words that were taken back are not passed on: send what is still to be said as a comment that passes nothing on.",
        ),
        (
            &newer,
            65,
            "bad_request",
            "The words were meant for somebody whom this program does not know: say whom the comment is for.",
        ),
    ] {
        let refused = to(card, pass(passes, None, None));
        assert_eq!(refused, (json!(code), json!(sentence)));
    }
    let named = Command::Pass(pass(65, Some(Addressee::Reporter), None));
    let written = met(Some(&newer), &named, &engineer(), &team);
    assert_eq!(written, Ok(vec![passed(65, (Addressee::Reporter, true))]));
    let empty = Pass {
        body: " ".to_owned(),
        ..pass(63, None, None)
    };
    assert_eq!(to(&card, empty).0, json!("empty_words"));
    let hiding = pass(63, Some(Addressee::Everyone), Some(true));
    assert_eq!(to(&card, hiding).0, json!("bad_request"));
}
