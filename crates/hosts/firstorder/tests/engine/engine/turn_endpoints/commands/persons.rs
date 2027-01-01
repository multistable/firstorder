// SPDX-License-Identifier: Apache-2.0
//! The acts that are a person's own, as a turn sends them: that the ask which each refusal tells the turn to put leads to the act.

use board_ports::Store as _;
use serde_json::{Value, json};

use super::{Sent, arguments, id, of_each_kind, refusal, token_of};
use crate::engine::Both;
use crate::engine::advance::accepted;

/// A tag that names no setter, so that a person alone puts it on a card.
const NIGHT: &str = "\n[tag.night]\nmeans = \"By night.\"\nhold = { what = \"turns\" }\n";

/// Has the policy in force of `both` declare the tag `night` as well.
async fn declares_night(both: &Both) {
    let board = both.board(0);
    let unit = board.begin().await.unwrap();
    let (unit, kept) = board.policy(unit).await.unwrap();
    board.finish(unit).await.unwrap();
    let mut files = kept.unwrap().files;
    files.get_mut("tags.toml").unwrap().push_str(NIGHT);
    both.keep(&files).await;
}

/// Returns the ask `n` of the kind `kind`, for everyone, as a turn sends it.
fn asks(n: u32, kind: &str) -> Sent {
    let args = json!({
        "ask": id(n), "kind": kind, "to": "everyone", "question": "Will you do it?",
        "options": [], "need": "governance",
    });
    ("ask", format!("ask-{n}"), args)
}

/// Returns the kind of ask that the fix of `answer` names for what it calls `act`.
fn named<'a>(answer: &'a Value, act: &str) -> &'a str {
    let fix = answer["fix"].as_str().unwrap();
    let (before, _) = fix.split_once(&format!("` for {act}")).expect(fix);
    before.rsplit('`').next().unwrap()
}

/// A turn that sends an act which is a person's own is told to put an ask, and the kind that it is told is the one that leads to the act: the turn may put it, and, where an act settles an ask, the person's settles this one.
///
/// Scenario: the policy declares a tag `night`, which names no setter. An investigation's turn on a card in intake, which has no engineer, puts a trial. It then moves the card into waiting to start, accepts it, declines it, signs it off, answers the trial, waives a check and adds the tag `night`; and puts, for each, an ask of the kind that the refusal's fix names for that act. A person accepts the card, and signs it off.
///
/// Expected behavior:
/// - the move is refused `person_acceptance`, and each other act `person_only`;
/// - the fix names an acceptance for the first three, a sign-off, a trial, and a question for the last two, and each such ask is taken;
/// - the person's two acts settle the three acceptances and the sign-off; the trial and the questions, which no act settles, stand open.
#[tokio::test]
async fn the_ask_that_a_refused_turn_is_told_to_put_is_the_one_that_the_persons_act_settles() {
    let (mut program, [_, claim]) = of_each_kind().await;
    declares_night(&program.both).await;
    let (own, card) = (token_of(&claim), claim.attempt_ref().card);
    let signoff = json!({ "check": "signoff", "subject": "card", "state": "passed" });
    let verdict = json!({ "ask": id(20), "words": "It works." });
    let acts = [
        (
            "move",
            json!({ "to": "waiting_to_start" }),
            "the card's yes",
        ),
        ("accept", arguments("accept"), "the card's yes"),
        ("decline", arguments("decline"), "the card's yes or no"),
        ("check", signoff.clone(), "its sign-off"),
        ("answer", verdict, "a trial's verdict"),
        ("waive", arguments("waive"), "any other act"),
        ("tag", json!({ "tag": "night" }), "any other act"),
    ];
    let mut sent = vec![asks(20, "trial")];
    sent.extend(
        acts.clone()
            .map(|(name, args, _)| (name, format!("{name}-1"), args)),
    );

    let refused = program.sends(&claim, &own, sent).await.split_off(1);
    let told = refused.iter().zip(&acts);
    let told: Vec<_> = told
        .map(|(answer, (.., act))| (refusal(answer).1, named(&answer.1, act)))
        .collect();
    let put = (21..).zip(&told).map(|(n, (_, kind))| asks(n, kind));
    let put = program.sends(&claim, &own, put.collect()).await;
    let mut signed = signoff;
    signed["stages"] = json!([]);
    let signed = json!({ "kind": "check.set", "payload": signed });
    program.writes(accepted(card).event, card).await;
    program
        .writes(serde_json::from_value(signed).unwrap(), card)
        .await;
    let kept = program.both.read(card).await.asks;
    program.both.remove().await;

    assert!(put.iter().all(|(status, _)| *status == 200), "{put:?}");
    let settled = (21..28).map(|n| kept[&id(n).parse().unwrap()].settled.is_some());
    let met: Vec<_> = told.into_iter().zip(settled).collect();
    assert_eq!(
        met,
        [
            (("person_acceptance", "acceptance"), true),
            (("person_only", "acceptance"), true),
            (("person_only", "acceptance"), true),
            (("person_only", "signoff"), true),
            (("person_only", "trial"), false),
            (("person_only", "question"), false),
            (("person_only", "question"), false),
        ]
    );
}
