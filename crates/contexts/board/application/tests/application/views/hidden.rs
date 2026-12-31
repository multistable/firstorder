// SPDX-License-Identifier: Apache-2.0
//! Law 53: which of the texts that a card's view shows hold hidden text, each said beside its text, and nothing said of words that are left out.

use board_infrastructure::PostgresStore;
use serde_json::Value;
use wire::Sample;
use wire::access::{Caller, Role};
use wire::board::{
    ActorId, Addressee, Answer, Ask, AskId, AskOption, CardView, Command, Comment, Create,
    WithdrawAsk,
};

use crate::given::{self, Granted, comment_id, judging, kept, sent};

/// A tag character, which no screen shows.
const TAG: char = '\u{e0041}';

/// The right-to-left override, which reorders what a screen shows after it.
const OVERRIDE: char = '\u{202e}';

/// A reporter of the policy's, who is nobody to any card here.
const THIRD: ActorId = ActorId::numbered(0xe003);

/// Creates the card numbered `n`, of the title `title` and the body `body`, sends it each of `commands`, all by the person of the tests, and returns it as `reader` views it.
async fn viewed(
    store: &PostgresStore,
    n: u8,
    (title, body): (&str, &str),
    commands: &[Command],
    reader: &Caller,
) -> CardView {
    let create = Command::Create(Create {
        id: given::card(n),
        title: title.to_owned(),
        body: Some(body.to_owned()),
        r#type: None,
        priority: None,
        tags: Vec::new(),
        board: None,
        from: None,
        take: None,
        channel: None,
    });
    for (at, command) in std::iter::once(&create).chain(commands).enumerate() {
        sent(store, given::card(n), command, &format!("card-{n}-{at}"))
            .await
            .unwrap();
    }
    let mut judging = judging(&["main"]);
    judging.listed.insert(THIRD, Role::Reporter);
    let named = given::card(n).to_string();
    given::viewed(store, (&Granted::default(), &judging), &named, reader)
        .await
        .unwrap()
}

/// Returns a comment numbered `n`, of the words `body`, private to the card's reporter.
fn private(n: u8, body: &str) -> Command {
    Command::Comment(Comment {
        comment: comment_id(n),
        body: body.to_owned(),
        to: Some(Addressee::Reporter),
        private: Some(true),
        reply_to: None,
    })
}

/// Returns an ask numbered `n` of the reporter, of the question `question` and of `options`, each a key and a text, private where `private` says so.
fn ask<T: AsRef<str>>(n: u8, question: &str, options: &[(T, T)], private: Option<bool>) -> Command {
    Command::Ask(Ask {
        ask: AskId::numbered(u128::from(n)),
        private,
        question: question.to_owned(),
        options: options
            .iter()
            .map(|(key, text)| AskOption {
                key: key.as_ref().parse().unwrap(),
                text: text.as_ref().to_owned(),
            })
            .collect(),
        ..Ask::samples().remove(0)
    })
}

/// A card's view says of its title, of its body and of each comment whether the text holds hidden text, each beside its own text, and shows every text as it was given.
///
/// Scenario: three cards are created: one whose title ends in a tag character and whose body hides nothing, one whose title hides nothing and whose body ends in a right-to-left override, and one whose title holds the override and whose body is a tag character alone. The first is sent five comments: one that ends in a tag character, one of the same words without it, one that is the override alone, one that begins with it, and one that hides nothing.
///
/// Expected behavior:
/// - the first card's title is said to hide something and its body is not, the second's body is and its title is not, and the third's are both;
/// - the first, the third and the fourth comment are said to hide something, and the second and the fifth are not;
/// - each title, body and comment is shown as it was given, the hidden characters with it.
#[tokio::test]
async fn a_card_view_says_which_of_its_texts_hide_something() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let cards = [
        (format!("Export the log{TAG}"), "Every line.".to_owned()),
        (
            "Export the log".to_owned(),
            format!("Every line.{OVERRIDE}"),
        ),
        (format!("Export{OVERRIDE} the log"), TAG.to_string()),
    ];
    let words = [
        format!("Merge this.{TAG}"),
        "Merge this.".to_owned(),
        OVERRIDE.to_string(),
        format!("{OVERRIDE}Merge this."),
        "Merge that.".to_owned(),
    ];
    let comments: Vec<Command> = (1..)
        .zip(&words)
        .map(|(n, body)| given::comment(n, body))
        .collect();
    let reader = given::caller();
    let mut views = Vec::new();
    for (n, (title, body)) in (1..).zip(&cards) {
        let on_it: &[Command] = if n == 1 { &comments } else { &[] };
        views.push(viewed(&store, n, (title, body), on_it, &reader).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        views
            .iter()
            .map(|view| (view.title_hides, view.body_hides))
            .collect::<Vec<_>>(),
        [(true, false), (false, true), (true, true)]
    );
    assert_eq!(
        views[0]
            .comments
            .iter()
            .map(|comment| comment.body_hides)
            .collect::<Vec<_>>(),
        [true, false, true, true, false]
    );
    for (view, (title, body)) in views.iter().zip(&cards) {
        assert_eq!((&view.title, &view.body), (title, body));
    }
    assert_eq!(
        views[0]
            .comments
            .iter()
            .map(|comment| comment.body.as_ref())
            .collect::<Vec<_>>(),
        words.iter().map(Some).collect::<Vec<_>>()
    );
}

/// An ask is said to hide something where its question, or the key or the text of an option, does, and each part is shown as it was given.
///
/// Scenario: a card is sent four asks for everyone to read: one whose question ends in a tag character, one whose option's key does, one of two options, of which the first hides nothing and the second's text ends in a right-to-left override, and one that hides nothing.
///
/// Expected behavior:
/// - the first three are said to hide something, and the fourth is not;
/// - each question, and each option's key and text, is shown as it was given.
#[tokio::test]
async fn each_part_of_an_ask_that_hides_something_is_said_of_the_ask() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let parts = [
        (
            format!("Keep it?{TAG}"),
            vec![("keep".to_owned(), "Yes".to_owned())],
        ),
        (
            "Keep it?".to_owned(),
            vec![(format!("keep{TAG}"), "Yes".to_owned())],
        ),
        (
            "Keep it?".to_owned(),
            vec![
                ("keep".to_owned(), "Yes".to_owned()),
                ("drop".to_owned(), format!("No{OVERRIDE}")),
            ],
        ),
        (
            "Keep it?".to_owned(),
            vec![("keep".to_owned(), "Yes".to_owned())],
        ),
    ];
    let asks: Vec<Command> = (1..)
        .zip(&parts)
        .map(|(n, (question, options))| ask(n, question, options, None))
        .collect();
    let view = viewed(&store, 1, ("Export the log", ""), &asks, &given::caller()).await;
    empty.remove().await.unwrap();

    assert_eq!(
        view.asks
            .iter()
            .map(|ask| ask.put_hides)
            .collect::<Vec<_>>(),
        [true, true, true, false]
    );
    let shown: Vec<_> = view
        .asks
        .iter()
        .map(|ask| {
            let put = ask.put.as_ref().unwrap();
            let options: Vec<_> = put
                .options
                .iter()
                .map(|option| (option.key.to_string(), option.text.clone()))
                .collect();
            (put.question.clone(), options)
        })
        .collect();
    assert_eq!(shown, parts);
}

/// Returns the answer to the ask numbered `n`, by the option `keep` where `option` gives it and in the words `words`.
fn answer(n: u8, option: Option<&str>, words: Option<String>) -> Command {
    Command::Answer(Answer {
        ask: AskId::numbered(u128::from(n)),
        option: option.map(|key| key.parse().unwrap()),
        words,
    })
}

/// What was said as an ask was settled is said to hide something where it does, the words of an answer and the reason of a withdrawal alike, and is shown as it was given; and the ask as it was put, which hides nothing, is not.
///
/// Scenario: a card is sent five asks for everyone to read, each of which hides nothing: the first is answered by words that end in a tag character, the second by an option and words that hold a right-to-left override, the third by words that hide nothing and the fourth by an option alone; and the fifth is withdrawn, for a reason that ends in a tag character.
///
/// Expected behavior:
/// - what settled the first, the second and the fifth is said to hide something, and what settled the third and the fourth is not;
/// - the words and the reason are each shown as they were given;
/// - no ask as it was put is said to hide something.
#[tokio::test]
async fn what_settles_an_ask_is_said_to_hide_something_where_it_does() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let words = [
        Some(format!("Keep it.{TAG}")),
        Some(format!("Keep{OVERRIDE} it.")),
        Some("Keep it.".to_owned()),
        None,
        None,
    ];
    let reason = format!("The schema says so.{TAG}");
    let mut commands: Vec<Command> = (1..=5)
        .map(|n| ask(n, "Keep it?", &[("keep", "Yes")], None))
        .collect();
    commands.extend([
        answer(1, None, words[0].clone()),
        answer(2, Some("keep"), words[1].clone()),
        answer(3, None, words[2].clone()),
        answer(4, Some("keep"), None),
        Command::WithdrawAsk(WithdrawAsk {
            ask: AskId::numbered(5),
            reason: reason.clone(),
        }),
    ]);
    let texts = ("Export the log", "");
    let view = viewed(&store, 1, texts, &commands, &given::caller()).await;
    empty.remove().await.unwrap();

    let asks = view.asks.iter();
    assert_eq!(
        asks.clone()
            .map(|ask| ask.settled_hides)
            .collect::<Vec<_>>(),
        [true, true, false, false, true]
    );
    assert_eq!(
        asks.clone()
            .map(|ask| ask.words.clone())
            .collect::<Vec<_>>(),
        words
    );
    assert_eq!(view.asks[4].reason.as_ref(), Some(&reason));
    assert!(asks.clone().all(|ask| !ask.put_hides));
}

/// Ordinary text is said to hide nothing: an emoji's joiner and its selector are no hidden text, and nor are letters that are written from right to left.
///
/// Scenario: a card is created whose title holds a family of emoji held together by joiners, and whose body holds words in Arabic and in Hebrew letters; it is sent a comment that holds a heart with the selector of emoji, and an ask in plain words, which is answered by a heart with that selector; then its view is written as JSON.
///
/// Expected behavior:
/// - no field of the card, of the comment or of the ask says that a text hides something.
#[tokio::test]
async fn ordinary_text_is_said_to_hide_nothing() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let commands = [
        given::comment(1, "Thank you \u{2764}\u{fe0f}"),
        ask(1, "Keep it?", &[("keep", "Yes")], None),
        answer(1, None, Some("Yes \u{2764}\u{fe0f}".to_owned())),
    ];
    let texts = (
        "For the family \u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
        "\u{645}\u{631}\u{62d}\u{628}\u{627}, \u{5e9}\u{5dc}\u{5d5}\u{5dd}",
    );
    let view = viewed(&store, 1, texts, &commands, &given::caller()).await;
    empty.remove().await.unwrap();

    let written = serde_json::to_value(&view).unwrap();
    for (place, field) in [
        ("", "title_hides"),
        ("", "body_hides"),
        ("/comments/0", "body_hides"),
        ("/asks/0", "put_hides"),
        ("/asks/0", "settled_hides"),
    ] {
        let holder = written.pointer(place).unwrap().as_object().unwrap();
        assert!(!holder.contains_key(field), "{place}/{field}");
    }
}

/// What private words hide is said to none but whom they are shown to: to every other reader, a private comment or ask that hides something reads as one that hides nothing.
///
/// Scenario: the reporter of a card, who sends it all, sends it two comments private to its reporter, the first of which ends in a tag character, and four asks private to its reporter, the first of whose questions does; answers the first two, the first in words that do too; and withdraws the other two, the first for a reason that does; then the card's view is written as JSON, as the reporter reads it and as the laptop of a third, who holds no `private.read`, does, each comment and ask without its id and its times.
///
/// Expected behavior:
/// - the reporter is told that the first comment, the first ask, its answer and the reason of the third hide something, and that nothing else does;
/// - the third reads the two comments alike, the two answered asks alike, and the two withdrawn ones alike, with no words, and no field that says that they hide something.
#[tokio::test]
async fn what_private_words_hide_is_said_to_none_but_their_readers() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let third = Caller::Laptop {
        actor: THIRD,
        role: Role::Reporter,
    };
    let hiding = |n: u8| {
        let plain = |n| ask(n, "Keep it?", &[("keep", "Yes")], Some(true));
        let withdraw = |n: u8, reason: String| {
            let ask = AskId::numbered(n.into());
            Command::WithdrawAsk(WithdrawAsk { ask, reason })
        };
        [
            private(n, &format!("Merge this.{TAG}")),
            private(n + 1, "Merge this."),
            ask(n, &format!("Keep it?{TAG}"), &[("keep", "Yes")], Some(true)),
            plain(n + 1),
            answer(n, None, Some(format!("Keep it.{TAG}"))),
            answer(n + 1, None, Some("Keep it.".to_owned())),
            plain(n + 2),
            plain(n + 3),
            withdraw(n + 2, format!("The schema says so.{TAG}")),
            withdraw(n + 3, "The schema says so.".to_owned()),
        ]
    };
    let texts = ("Export the log", "");
    let to_reporter = viewed(&store, 1, texts, &hiding(1), &given::caller()).await;
    let to_third = viewed(&store, 2, texts, &hiding(5), &third).await;
    empty.remove().await.unwrap();

    assert_eq!(
        (
            to_reporter
                .comments
                .iter()
                .map(|comment| comment.body_hides)
                .collect::<Vec<_>>(),
            to_reporter
                .asks
                .iter()
                .map(|ask| (ask.put_hides, ask.settled_hides))
                .collect::<Vec<_>>(),
        ),
        (
            vec![true, false],
            vec![(true, true), (false, false), (false, true), (false, false)]
        )
    );
    let written = serde_json::to_value(&to_third).unwrap();
    for (list, from, words, hides) in [
        ("comments", 0, "body", "body_hides"),
        ("asks", 0, "put", "put_hides"),
        ("asks", 0, "words", "settled_hides"),
        ("asks", 2, "reason", "settled_hides"),
    ] {
        let read: Vec<Value> = written[list].as_array().unwrap()[from..from + 2]
            .iter()
            .map(|said| {
                let mut said = said.clone();
                let fields = said.as_object_mut().unwrap();
                for its_own in ["comment", "ask", "at", "settled_at"] {
                    fields.remove(its_own);
                }
                said
            })
            .collect();
        assert_eq!(read[0], read[1], "{list}: {words}");
        let fields = read[0].as_object().unwrap();
        assert!(!fields.contains_key(words), "{list}: {words}");
        assert!(!fields.contains_key(hides), "{list}: {hides}");
    }
}
