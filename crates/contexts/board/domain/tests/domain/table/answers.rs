// SPDX-License-Identifier: Apache-2.0
//! Which asks a laptop answers: a question, wherever its person may, and an ask of no other kind.

use firstorder_board_domain::{Card, decide};
use serde_json::json;
use wire::access::{Caller, Role as PersonRole};
use wire::board::{ActorId, Addressee, Answer, AskAnswered, AskKind, Command};
use wire::log::Event;
use wire::{Code, Open};

use super::marked;
use crate::fixtures::{ada, code_of, given, grace, id, now, reporter};

/// Returns the laptop of `actor`, who holds `role`.
fn laptop(actor: ActorId, role: PersonRole) -> Caller {
    Caller::Laptop { actor, role }
}

/// Returns the bug of the command table, whose engineer is ada, with its ask 50 of `kind`, put to `to`.
fn asking(kind: Open<AskKind>, to: Addressee) -> Card {
    let mut card = marked();
    card.engineer = Some(ada());
    let ask = card.asks.get_mut(&id(50)).unwrap();
    ask.put.kind = kind;
    ask.put.to = Open::Known(to);
    card
}

/// Returns what an answer by `caller` to the ask 50 of `card` writes, with the option `option` and the words `words` where they are given; or the code of its refusal.
fn answered(
    card: &Card,
    caller: &Caller,
    (option, words): (Option<&str>, Option<&str>),
) -> Result<Vec<Event>, Code> {
    let answer = Command::Answer(Answer {
        ask: id(50),
        option: option.map(|key| key.parse().unwrap()),
        words: words.map(ToOwned::to_owned),
    });
    match decide(Some(card), &answer, caller, &given(), now()) {
        Ok(written) => Ok(written.into_iter().map(|line| line.event).collect()),
        Err(refusal) => Err(code_of(&refusal)),
    }
}

/// A question is a laptop's to answer wherever its person may: where they are whom it was put to, and, for an engineer's laptop, where another is.
///
/// Scenario: a question on the reporter's bug, whose engineer is ada, is put to the reporter, and then to the engineer. The laptops of the reporter, of ada, of grace, who is an engineer of the board and not the card's, and of another reporter, who is neither whom it was put to nor an engineer, each answer it with the option `yes`, with words, and with both.
///
/// Expected behavior:
/// - the reporter's laptop answers what was put to the reporter, and is refused `not_yours` what was put to the engineer;
/// - ada's and grace's answer both;
/// - the other reporter's is refused `not_yours` both;
/// - each answer that is taken writes `ask.answered` alone, with the option and the words that it gave.
#[test]
fn a_laptop_answers_a_question_where_its_person_may() {
    let laptops = [
        laptop(reporter(), PersonRole::Reporter),
        laptop(ada(), PersonRole::Engineer),
        laptop(grace(), PersonRole::Engineer),
        laptop(id(8), PersonRole::Reporter),
    ];

    for (to, may) in [
        (Addressee::Reporter, [true, true, true, false]),
        (Addressee::Engineer, [false, true, true, false]),
    ] {
        let card = asking(Open::Known(AskKind::Question), to);
        for (caller, may) in laptops.iter().zip(may) {
            for (option, words) in [
                (Some("yes"), None),
                (None, Some("Keep it.")),
                (Some("yes"), Some("Keep it.")),
            ] {
                let expected = may.then(|| {
                    vec![Event::AskAnswered(AskAnswered {
                        ask: id(50),
                        option: option.map(|key| key.parse().unwrap()),
                        words: words.map(ToOwned::to_owned),
                    })]
                });

                assert_eq!(
                    answered(&card, caller, (option, words)),
                    expected.ok_or(Code::NotYours),
                    "{caller:?} {to:?} {option:?} {words:?}"
                );
            }
        }
    }
}

/// An acceptance, a sign-off and a trial are each a person's own act to answer, and an ask of a kind that the program does not know may be one, so no laptop answers any of them, by an option or by words, whoever its person is.
///
/// Scenario: on the reporter's bug, whose engineer is ada, an ask of each kind but a question, and one of the kind `rehearsal`, which the program does not know, is put to everyone on the card; the laptops of ada, of an owner and of the reporter each answer it with the option `yes`, and with words.
///
/// Expected behavior:
/// - each is refused `person_only`.
#[test]
fn an_ask_of_any_other_kind_is_never_a_laptops_to_answer() {
    let laptops = [
        laptop(ada(), PersonRole::Engineer),
        laptop(id(5), PersonRole::Owner),
        laptop(reporter(), PersonRole::Reporter),
    ];

    for kind in [
        Open::Known(AskKind::Acceptance),
        Open::Known(AskKind::Signoff),
        Open::Known(AskKind::Trial),
        Open::Unknown(json!("rehearsal")),
    ] {
        let card = asking(kind.clone(), Addressee::Everyone);
        for caller in &laptops {
            for said in [(Some("yes"), None), (None, Some("Keep it."))] {
                assert_eq!(
                    answered(&card, caller, said),
                    Err(Code::PersonOnly),
                    "{caller:?} {kind:?} {said:?}"
                );
            }
        }
    }
}
