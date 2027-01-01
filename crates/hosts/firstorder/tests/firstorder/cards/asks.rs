// SPDX-License-Identifier: Apache-2.0
//! The commands of the asks on a card, of the built program, against a served program: what each does to the card's asks, and what the board, and access's check before it, refuse of them to a laptop's token.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::served;
use crate::organisations::log;
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// The fix of an answer that is a person's own act: it leaves the act to a person, says where they do it, and says which ask an agent's session answers.
const A_PERSONS_ANSWER: &str = "Leave it to a person, who does it signed in from a browser, by an address of their own, where the program knows its public address: no token that this door reads is such a session, and a laptop's, the owner's own among them, is an agent's. Of the asks on a card, an agent's session answers a `question` alone, where its person may: an acceptance, a sign-off and a trial's verdict are each a person's own act.";

/// Returns the words of a line that asks the card's reporter whether to keep a column, after its card: private, with the options `keep`, recommended, and `drop`, with `default` as its default after 600 seconds, and each thing else that `card ask` takes of an ask.
fn whole(default: &str) -> [&str; 19] {
    [
        "--kind",
        "question",
        "--question",
        "Keep the column?",
        "--to",
        "reporter",
        "--private",
        "--need",
        "product_decision",
        "--options",
        r#"[{"key":"keep","text":"Keep it"},{"key":"drop","text":"Drop it"}]"#,
        "--recommend",
        "keep",
        "--default",
        default,
        "--after-seconds",
        "600",
        "--reversible",
        "--blocking",
    ]
}

/// An ask put by its command stands on a served card with each thing that its line says, and its withdrawal leaves it there as withdrawn and settled; and the board refuses a default that the ask does not offer, a withdrawal that says no reason, one of an ask that is settled, and one of an ask that the card does not hold.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with its first admin's first token, a laptop's; `card create` makes a card; `card ask` puts a question to its reporter, privately, with two options, one recommended and the other its default after 600 seconds, which can be undone and holds the card up; `card ask` puts one whose default it does not offer; `card withdraw-ask` takes the first back with an empty reason, and then for a reason, twice, and takes back an ask that the card does not hold. `card show` reads the card after each step that writes.
///
/// Expected behavior:
/// - the card holds the one ask, open, by the id that the ask's run printed, with its question, its options and each thing that the line said of it;
/// - the ask withdrawn is on the card still, settled as `withdrawn`;
/// - the default that is not offered is refused `bad_ref` and the empty reason `empty_words`, each exit 6; the second withdrawal `already_settled`, exit 4, and the one of no ask `no_ask`, exit 3, each of which offers `card show` of the card first;
/// - no answer to a withdrawal holds its reason, and no answer to an ask its question.
#[tokio::test]
async fn an_ask_is_put_on_a_served_card_and_withdrawn() {
    let test = fresh().await;
    let policy = folder("commands asks", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands asks", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let made =
        |said: &Value, what: &str| said["args"][what].as_str().unwrap_or_default().to_owned();
    let card = made(&commanded(&server, &create).1, "card");
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card.as_str()], more].concat();
        commanded(&server, &line)
    };
    let asks = || sent("show", &[]).1["result"]["asks"].clone();
    let asking = |default| sent("ask", &whole(default));

    let asked = (asking("drop"), asks());
    let unoffered = asking("hide");
    let ask = made(&asked.0.1, "ask");
    let withdrawing =
        |ask: &str, reason: &str| sent("withdraw-ask", &["--ask", ask, "--reason", reason]);
    let unsaid = withdrawing(&ask, "");
    let withdrawn = (withdrawing(&ask, "Superseded"), asks());
    let withdrawn_again = withdrawing(&ask, "Superseded");
    let absent = withdrawing("00000000-0000-4000-8000-000000000099", "Superseded");
    drop(server);
    test.remove().await.unwrap();

    for ((exit, said), _) in [&asked, &withdrawn] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let stands = |asks: &Value| {
        let asks = asks.as_array().unwrap().iter();
        asks.map(|view| json!([view["ask"], view["settled"]]))
            .collect::<Vec<_>>()
    };
    assert_eq!(stands(&asked.1), [json!([ask, null])]);
    let put = &asked.1[0]["put"];
    let expected = json!({
        "ask": ask,
        "kind": "question",
        "to": "reporter",
        "private": true,
        "question": "Keep the column?",
        "options": [{"key": "keep", "text": "Keep it"}, {"key": "drop", "text": "Drop it"}],
        "recommend": "keep",
        "default": {"option": "drop", "after_seconds": 600},
        "reversible": true,
        "blocking": true,
        "need": "product_decision",
    });
    assert_eq!(put, &expected);
    assert_eq!(stands(&withdrawn.1), [json!([ask, "withdrawn"])]);

    let show = format!("firstorder card show {card}");
    let code = |(exit, said): &(Option<i32>, Value)| (*exit, said["error"]["code"].clone());
    assert_eq!(code(&unoffered), (Some(6), json!("bad_ref")));
    assert_eq!(code(&unsaid), (Some(6), json!("empty_words")));
    assert_eq!(code(&withdrawn_again), (Some(4), json!("already_settled")));
    assert_eq!(code(&absent), (Some(3), json!("no_ask")));
    for (_, said) in [&withdrawn_again, &absent] {
        assert_eq!(said["next_actions"][0]["command"], show, "{said}");
    }
    for (_, said) in [&withdrawn.0, &withdrawn_again, &absent] {
        assert!(!said.to_string().contains("Superseded"), "{said}");
    }
    for (_, said) in [&asked.0, &unoffered] {
        assert!(!said.to_string().contains("Keep the column?"), "{said}");
    }
}

/// A laptop's token answers a question put to its person, which settles it, by a line that says that it came by a laptop; and an answer that accepts, signs off or judges a trial, each a person's own act, is refused to it by access's check, for the permission of that act.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with its first admin's first token, a laptop's; `card create` makes a card, which the first admin reports; `card ask` puts an ask of each kind to the reporter, and `card answer` answers each with words; `card show` reads the card after them, and the log is read.
///
/// Expected behavior:
/// - the question's answer exits 0, and the log's one line of an answer came by a laptop, and is of the actor who created the card;
/// - each other answer is refused `person_only`, exit 4, by the check's sentence, for `card.accept`, `card.signoff` and `card.verdict`, and its fix says to leave it to a person, where a person does it, and that an agent's session answers a question, with `describe` alone to run next;
/// - no answer holds the answer's words;
/// - the question stands settled as `answered`, and the three others open.
#[tokio::test]
async fn a_laptops_answer_settles_a_question_and_no_other_ask() {
    let test = fresh().await;
    let policy = folder("commands answers", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands answers", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let created = commanded(&server, &create).1;
    let card = created["args"]["card"].as_str().unwrap_or_default();

    let answers = ["question", "acceptance", "signoff", "trial"].map(|kind| {
        let to = ["--to", "reporter", "--need", "governance"];
        let asking = ["card", "ask", card, "--kind", kind, "--question", "Well?"];
        let asked = commanded(&server, &[&asking[..], &to].concat()).1;
        let ask = asked["args"]["ask"].as_str().unwrap_or_default();
        let answering = ["card", "answer", card, "--ask", ask, "--words", "Agreed"];
        commanded(&server, &answering)
    });
    let shown = commanded(&server, &["card", "show", card]).1;
    drop(server);
    let lines = log(&test, &LOCAL.parse().unwrap()).await;
    test.remove().await.unwrap();

    let [question, others @ ..] = &answers;
    assert_eq!(question.0, Some(0), "{}", question.1);
    let by = |kind: &str| -> Vec<Value> {
        let lines = lines.iter().map(|line| json!(line));
        let of_kind = lines.filter(|line| line["kind"] == kind);
        of_kind
            .map(|line| json!([line["via"], line["actor"]]))
            .collect()
    };
    assert_eq!(by("ask.answered").len(), 1, "{lines:?}");
    assert_eq!(by("ask.answered")[0][0], "laptop", "{lines:?}");
    assert_eq!(by("ask.answered"), by("card.created"), "{lines:?}");

    let permissions = ["card.accept", "card.signoff", "card.verdict"];
    for ((exit, said), permission) in others.iter().zip(permissions) {
        let error = &said["error"];
        let code = &error["code"];
        assert_eq!((*exit, code), (Some(4), &json!("person_only")), "{said}");
        assert_eq!(error["details"]["permission"], permission, "{said}");
        assert_eq!(
            error["message"],
            format!(
                "Only a person may do this, never an agent: `{permission}` is a person's own act."
            ),
            "{said}"
        );
        assert_eq!(said["fix"], A_PERSONS_ANSWER, "{said}");
        let next = said["next_actions"].as_array().unwrap();
        let next: Vec<&Value> = next.iter().map(|action| &action["command"]).collect();
        assert_eq!(next, ["firstorder describe"], "{said}");
    }
    for (_, said) in &answers {
        assert!(!said.to_string().contains("Agreed"), "{said}");
    }
    let asks = shown["result"]["asks"].as_array().unwrap();
    let mut settled: Vec<(Option<&str>, Option<&str>)> = asks
        .iter()
        .map(|ask| (ask["put"]["kind"].as_str(), ask["settled"].as_str()))
        .collect();
    settled.sort_unstable();
    let expected = [
        (Some("acceptance"), None),
        (Some("question"), Some("answered")),
        (Some("signoff"), None),
        (Some("trial"), None),
    ];
    assert_eq!(settled, expected, "{shown}");
}
