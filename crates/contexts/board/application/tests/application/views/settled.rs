// SPDX-License-Identifier: Apache-2.0
//! Law 74: what a card's view tells of an ask that is settled, how, by whom, when and with what words, to each reader of the card, of an ask that everyone reads and of a private one; and, by law 79, of one that the act which it asked for settled.

use std::num::NonZeroU32;

use board_infrastructure::PostgresStore;
use serde_json::{Map, Value, json};
use wire::access::{Caller, Role, Surface};
use wire::board::{
    Accept, ActorId, Addressee, Answer, Ask, AskId, AskKind, AskView, CardId, Check, CheckState,
    Command, SIGNOFF, WithdrawAsk,
};
use wire::{Code, Sample};

use super::feed::log;
use super::{HOLDER, laptop, reading};
use crate::given::{self, Granted, card, commit, judging, kept, untaken};

/// The engineer who puts each ask here, and withdraws the one that is withdrawn.
const ASKER: ActorId = ActorId::numbered(0xe002);

/// The reporter of each card here, whom each ask is for, and who answers those that are answered.
const ADDRESSEE: ActorId = ActorId::numbered(0xe003);

/// A reporter of the policy's who is nobody to any card here.
const THIRD: ActorId = ActorId::numbered(0xe004);

/// Returns `actor` on the page, of the role `role`.
const fn on_page(actor: ActorId, role: Role) -> Caller {
    Caller::Person {
        actor,
        role,
        surface: Surface::Page,
    }
}

/// What the asker asks each time.
const QUESTION: &str = "Does the export keep the header?";

/// What the addressee says in words.
const WORDS: &str = "It does, and its order.";

/// Why the asker takes an ask back.
const REASON: &str = "The schema answers it.";

/// Returns what settles the ask `n`: an answer by an option, by words and by both, and a withdrawal; and none for the fifth, which stays open.
fn settling(n: u8) -> Option<(ActorId, Command)> {
    let ask = AskId::numbered(n.into());
    let answer = |option: Option<&str>, words: Option<&str>| {
        let answer = Answer {
            ask,
            option: option.map(|key| key.parse().unwrap()),
            words: words.map(str::to_owned),
        };
        Some((ADDRESSEE, Command::Answer(answer)))
    };
    match n {
        1 => answer(Some("keep"), None),
        2 => answer(None, Some(WORDS)),
        3 => answer(Some("keep"), Some(WORDS)),
        4 => {
            let reason = REASON.to_owned();
            Some((ASKER, Command::WithdrawAsk(WithdrawAsk { ask, reason })))
        }
        _ => None,
    }
}

/// Has the addressee create the card `n`, and the asker put on it the asks 1 to 5 for its reporter, private where `private` says so, each settled as [`settling`] says.
async fn asked_and_settled(store: &PostgresStore, n: u8, private: Option<bool>) {
    let mut judging = judging(&["main"]);
    judging.listed.insert(ASKER, Role::Engineer);
    judging.listed.insert(ADDRESSEE, Role::Reporter);
    let mut commands = vec![(ADDRESSEE, untaken(n))];
    for ask in 1..=5 {
        let put = Command::Ask(Ask {
            ask: AskId::numbered(ask.into()),
            to: Addressee::Reporter,
            private,
            question: QUESTION.to_owned(),
            ..Ask::samples().remove(0)
        });
        commands.push((ASKER, put));
        commands.extend(settling(ask));
    }
    for (at, (by, command)) in commands.iter().enumerate() {
        let caller = on_page(*by, judging.listed[by]);
        let key = given::key(&format!("card-{n}-{at}"));
        commit(store, &judging, card(n), command, &caller, &key, None)
            .await
            .unwrap();
    }
}

/// Returns when each line of `on` of one of `kinds` was written, as the log tells it, in the order of the lines.
async fn when_written(store: &PostgresStore, on: CardId, kinds: &[&str]) -> Vec<Value> {
    let written = |line: &Value| {
        let kind = line["kind"].as_str();
        line["card"] == json!(on) && kind.is_some_and(|kind| kinds.contains(&kind))
    };
    let lines = log(store).await;
    lines
        .iter()
        .map(|line| &line["item"])
        .filter(|line| written(line))
        .map(|line| line["at"].clone())
        .collect()
}

/// An ask that is settled tells how, by whom and when to whoever reads its card, and by which option and in what words, or why it was withdrawn, to those alone who are shown the ask as it was put; and one that is open tells none of it.
///
/// Scenario: an engineer puts five asks on a card, each for its reporter and of two options: the reporter answers the first by an option, the second by words and the third by both, and the engineer withdraws the fourth, for a reason; the fifth stays open. On a second card the same is done, with each ask private. Then each card is viewed by the engineer who asked and by its reporter, who hold no `private.read` any more, by an engineer who is nobody to it and holds it, and by a reporter who is nobody to it and does not.
///
/// Expected behavior:
/// - of the asks that everyone reads, all four readers are told the same: whether each was answered or withdrawn, by whom, at the time of the line that did it, and the option, the words, both, or the reason, each as it was given and no field in the place of what was not;
/// - of the private ones, the first three are told the same as of the others; the fourth is told how each was settled, by whom and when, and no ask as it was put, no option, no words and no reason;
/// - the fifth tells nobody anything of the kind.
#[tokio::test]
async fn a_settled_ask_tells_how_by_whom_and_when_and_its_words_to_whoever_reads_the_ask() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    asked_and_settled(&store, 1, None).await;
    asked_and_settled(&store, 2, Some(true)).await;

    let reading = reading(&[ASKER, ADDRESSEE, THIRD]);
    let readers = [ASKER, ADDRESSEE, HOLDER, THIRD];
    let mut told = Vec::new();
    for n in [1, 2] {
        let settles = ["ask.answered", "ask.withdrawn"];
        let when = when_written(&store, card(n), &settles).await;
        for reader in readers {
            let (named, by) = (card(n).to_string(), (&Granted::default(), &reading));
            let view = given::viewed(&store, by, &named, &laptop(reader)).await;
            let asks: Vec<Value> = view.unwrap().asks.iter().map(settled_as).collect();
            told.push((n, reader, asks, when.clone()));
        }
    }
    empty.remove().await.unwrap();

    assert_eq!(told.len(), 8);
    for (n, reader, asks, when) in told {
        assert_eq!(when.len(), 4);
        let answered = |at: usize| json!({"settled": "answered", "settled_by": ADDRESSEE, "settled_at": when[at]});
        let withdrawn = json!({"settled": "withdrawn", "settled_by": ASKER, "settled_at": when[3]});
        let mut expected = [answered(0), answered(1), answered(2), withdrawn, json!({})];
        if n == 1 || reader != THIRD {
            for ask in &mut expected {
                ask["question"] = json!(QUESTION);
            }
            expected[0]["option"] = json!("keep");
            expected[1]["words"] = json!(WORDS);
            expected[2]["option"] = json!("keep");
            expected[2]["words"] = json!(WORDS);
            expected[3]["reason"] = json!(REASON);
        }
        assert_eq!(asks, expected, "the card {n}, to {reader}");
    }
}

/// Returns the ask `n` of `kind` for the card's reporter, private where `private` says so, as its command takes it.
fn asking(n: u128, kind: AskKind, private: Option<bool>) -> Command {
    Command::Ask(Ask {
        ask: AskId::numbered(n),
        kind,
        to: Addressee::Reporter,
        private,
        question: QUESTION.to_owned(),
        ..Ask::samples().remove(0)
    })
}

/// An ask that the act which it asked for settled tells that it was answered, by who acted and at the time of their line, to whoever reads its card, with no option and no words, and nothing in their place; and after that it takes no answer and no withdrawal.
///
/// Scenario: an engineer puts two asks on a card, each for its reporter: whether to accept the card, which is private, and whether to sign it off. An owner of the policy accepts the card, and passes its check `signoff`; then the owner answers the first ask by an option that it offers, and the engineer withdraws the second. The card is viewed by its reporter and by a reporter who is nobody to it.
///
/// Expected behavior:
/// - each command commits but the answer and the withdrawal, each of which is refused `already_settled`;
/// - both readers are told that each ask was answered, by the owner, the first at the time of the line `card.accepted` and the second at that of the line `check.set`, and are told no option, no words and no reason of either;
/// - the reader who is nobody to the card is told nothing of what the private one asks, and the reporter its question.
#[tokio::test]
async fn an_ask_that_its_act_settled_tells_who_acted_and_when_and_takes_no_answer() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut judging = judging(&["main"]);
    judging.listed.insert(ASKER, Role::Engineer);
    judging.listed.insert(ADDRESSEE, Role::Reporter);
    let owner = given::first_owner();
    let accept = Command::Accept(Accept {
        brief_revision: NonZeroU32::MIN,
        cites: None,
    });
    let sign_off = Command::Check(Check {
        check: SIGNOFF.parse().unwrap(),
        state: CheckState::Passed,
        ..Check::sample()
    });
    let answer = Command::Answer(Answer {
        ask: AskId::numbered(1),
        option: Some("keep".parse().unwrap()),
        words: None,
    });
    let withdrawal = Command::WithdrawAsk(WithdrawAsk {
        ask: AskId::numbered(2),
        reason: REASON.to_owned(),
    });
    let commands = [
        (ADDRESSEE, untaken(1)),
        (ASKER, asking(1, AskKind::Acceptance, Some(true))),
        (ASKER, asking(2, AskKind::Signoff, None)),
        (owner, accept),
        (owner, sign_off),
        (owner, answer),
        (ASKER, withdrawal),
    ];

    let mut met = Vec::new();
    for (at, (by, command)) in commands.iter().enumerate() {
        let caller = on_page(*by, judging.listed[by]);
        let key = given::key(&format!("acted-{at}"));
        let done = commit(&store, &judging, card(1), command, &caller, &key, None).await;
        met.push(done.err().map(|refusal| refusal.code()));
    }
    let when = when_written(&store, card(1), &["card.accepted", "check.set"]).await;
    let (granted, reading) = (Granted::default(), reading(&[ASKER, ADDRESSEE, THIRD]));
    let mut told = Vec::new();
    for reader in [ADDRESSEE, THIRD] {
        let (named, by) = (card(1).to_string(), (&granted, &reading));
        let view = given::viewed(&store, by, &named, &laptop(reader)).await;
        let asks: Vec<Value> = view.unwrap().asks.iter().map(settled_as).collect();
        told.push(asks);
    }
    empty.remove().await.unwrap();

    let refused = || Some(Code::AlreadySettled.into());
    assert_eq!(met, [None, None, None, None, None, refused(), refused()]);
    let by_act =
        |at: usize| json!({"settled": "answered", "settled_by": owner, "settled_at": when[at]});
    let mut whole = [by_act(0), by_act(1)];
    whole[1]["question"] = json!(QUESTION);
    let to_the_third = whole.clone();
    whole[0]["question"] = json!(QUESTION);
    assert_eq!(told, [whole, to_the_third]);
}

/// Returns what `ask` tells of how it stands: its question, where it is shown as it was put, and each field that it has once it is settled.
fn settled_as(ask: &AskView) -> Value {
    let written = serde_json::to_value(ask).unwrap();
    let mut told = Map::new();
    if let Some(question) = written.pointer("/put/question") {
        told.insert("question".to_owned(), question.clone());
    }
    for field in [
        "settled",
        "settled_by",
        "settled_at",
        "option",
        "words",
        "reason",
        "settled_hides",
    ] {
        if let Some(value) = written.get(field) {
            told.insert(field.to_owned(), value.clone());
        }
    }
    Value::Object(told)
}
