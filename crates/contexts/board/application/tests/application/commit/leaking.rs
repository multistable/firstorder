// SPDX-License-Identifier: Apache-2.0
//! A command that holds a credential: refused `leak` before anything is read or kept, whoever sends it and wherever in it the credential stands, in words that say of which form it is and where, and never what it is. Each credential is made up, and put together while a test runs, so that no file holds one that a scan for secrets would take for real.

use access_application::{Token, TokenType};
use firstorder_board_application::leaks;
use serde_json::{Value, json};
use wire::access::{Caller, Connector, KeyId, Kind, Role, Signature, Surface, Turn};
use wire::board::{ActorId, Command};
use wire::{AttemptText, Code, Sample};

use super::code;
use super::logged::Logged;
use crate::given::{
    ORGANISATION, card, comment, commit, create, head, judging, kept, key, person, sent,
};

/// The letters that the made-up credentials are made of, 14 of them, which hold no digit.
const MADE_UP: &str = "MadeUpForATest";

/// What a made-up token of an attempt says: an object of JSON, as each does.
const SAYS: &str = r#"{"made_up":"yes"}"#;

/// What the server is asked of every table once a comment was refused that holds a token of GitHub's: that no row holds the beginning of that token's own letters, and that one holds the words of the comment that was committed, so that a row is read as its text at all.
const KEPT_NOWHERE: &str = "DO $$
DECLARE
    each text;
    here boolean;
    words boolean := false;
BEGIN
    FOR each IN SELECT tablename FROM pg_tables WHERE schemaname = 'public' LOOP
        EXECUTE format('SELECT count(*) > 0 FROM %I AS held WHERE strpos(held::text, %L) > 0', each, 'MadeUp') INTO here;
        IF here THEN
            RAISE 'the table % keeps a refused comment', each;
        END IF;
        EXECUTE format('SELECT count(*) > 0 FROM %I AS held WHERE strpos(held::text, %L) > 0', each, 'Go ahead.') INTO here;
        words := words OR here;
    END LOOP;
    IF NOT words THEN
        RAISE 'no table keeps the comment that was committed';
    END IF;
END $$";

/// Returns `count` letters of [`MADE_UP`], over and over.
fn made_up(count: usize) -> String {
    MADE_UP.chars().cycle().take(count).collect()
}

/// Returns a made-up token of GitHub's, of 40 characters.
fn github() -> String {
    ["gh", "p_"].concat() + &made_up(36)
}

/// Returns a made-up token of the program's own, whole and of 64 characters, as access makes one for a laptop of the tests' organisation.
fn ours() -> String {
    let organisation = ORGANISATION.parse().unwrap();
    Token::made(TokenType::Laptop, &organisation, &[0xa7; 32])
        .written()
        .to_owned()
}

/// Returns a made-up token of an attempt, of 170 characters, which says `says`, 17 of them.
fn attempts(says: &str) -> String {
    let text = AttemptText {
        organisation: ORGANISATION.parse().unwrap(),
        key: KeyId::read(&made_up(43)).unwrap(),
        says: says.into(),
    };
    text.signed(&Signature::new([0xa7; 64]))
}

/// Returns `text` with its last character another.
fn another_last(text: &str) -> String {
    let (rest, last) = text.split_at(text.len() - 1);
    format!("{rest}{}", if last == "A" { "B" } else { "A" })
}

/// A command that holds a credential is refused whole: nothing of it is kept, by its key either, and the refusal and its log line say the credential's form and never its characters.
///
/// Scenario: the card 1 is created; a comment whose body holds a token of GitHub's from its 13th character on is sent under the key `words`; then, under `words` again, one of other words; and then every table of the database is read as its rows' text.
///
/// Expected behavior:
/// - the first is refused `leak`, of the class `invalid`, in the words and with the details written here, which hold nothing of the token;
/// - the log's head does not move, and the second commits under the same key;
/// - no table holds the token's beginning, and one holds the second comment's words;
/// - the board writes one log line of it, at `info`, of the organisation, the card, the actor and the form.
#[tokio::test]
async fn a_command_that_holds_a_credential_is_refused_and_kept_nowhere() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let before = head(&store).await;
    let logged = Logged::begin();

    let holding = comment(1, &format!("The key is: {}, for the build.", github()));
    let refused = sent(&store, card(1), &holding, "words").await;
    let after = head(&store).await;
    let without = sent(&store, card(1), &comment(1, "Go ahead."), "words").await;
    let nowhere = empty.kept(KEPT_NOWHERE).await;
    empty.remove().await.unwrap();

    assert_eq!(
        json!(refused.unwrap_err()),
        json!({
            "code": "leak",
            "class": "invalid",
            "message": "The command's `/body` reads as holding a token of GitHub's, at its characters 13 to 52. The command was not taken, and nothing of it was written.",
            "retryable": false,
            "details": {
                "found": [{ "field": "/body", "from": 13, "to": 52, "form": "github-token" }],
            },
        })
    );
    assert_eq!(after, before);
    assert!(without.is_ok(), "{without:?}");
    assert_eq!(nowhere.err(), None);
    assert_eq!(
        logged.lines(),
        [json!({
            "level": "INFO",
            "event": "board.leak",
            "outcome": "refused",
            "org": ORGANISATION,
            "card": card(1).to_string(),
            "actor": person().to_string(),
            "form": "github-token",
        })]
    );
}

/// Whoever sends it, a command that holds a credential is refused `leak`, before anything else that would refuse it.
///
/// Scenario: on a store that holds no card, a comment that holds a token of the program's own is sent to the card 1 by a person on the page and one at the command line, by a laptop's session, by a live turn on the card, by one whose attempt has ended and by one on another card, by an automation, by an extension and by a connector for a person; then a create of the card 1, whose title holds one, is sent to the card 2.
///
/// Expected behavior:
/// - each is refused `leak`, though the card is not there, the turns may not send it, and the create is astray.
#[tokio::test]
async fn whoever_sends_it_a_credential_is_refused_before_all_else() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    let (actor, role) = (person(), Role::Engineer);
    let itself = ActorId::numbered(0xf001);
    let on = |surface| Caller::Person {
        actor,
        role,
        surface,
    };
    let turn = |n, live| {
        Caller::Turn(Turn {
            actor: itself,
            kind: Kind::Build,
            card: card(n),
            number: wire::flow::TurnNumber::FIRST,
            live,
        })
    };
    let connector = Connector::Slack;
    let callers = [
        on(Surface::Page),
        on(Surface::CommandLine),
        Caller::Laptop { actor, role },
        turn(1, true),
        turn(1, false),
        turn(2, true),
        Caller::Automation { actor: itself },
        Caller::Extension { actor: itself },
        Caller::Connector {
            connector,
            actor,
            role,
        },
    ];
    let words = comment(1, &ours());

    let mut met = Vec::new();
    for (at, caller) in callers.iter().enumerate() {
        let key = key(&format!("words-{at}"));
        let answer = commit(&store, &judging, card(1), &words, caller, &key, None).await;
        met.push(code(&answer));
    }
    let titled = json!({
        "command": "create",
        "args": { "id": card(1), "title": ours(), "tags": [] },
    });
    let titled: Command = serde_json::from_value(titled).unwrap();
    let astray = sent(&store, card(2), &titled, "astray").await;
    empty.remove().await.unwrap();

    assert_eq!(met, [Some(Code::Leak); 9]);
    assert_eq!(code(&astray), Some(Code::Leak));
}

/// Every text of every command is read, at whatever depth it stands, and so is the command's key.
///
/// Scenario: of each sample of each command, and of a link to an address, each text in turn, at any depth, is a token of GitHub's, and then ends with one, wherever the command may still be read with it; and each is sent, as is a comment of ordinary words under a key that ends with one.
///
/// Expected behavior:
/// - each is refused `leak`, and the first find of its details names that text by its JSON pointer, or the key by `key`;
/// - among the texts so read are a comment's body, the title of a split's second piece, the text of an ask's option, the address that a link points at, and of a proof the command that ran and the reason that none did.
#[tokio::test]
async fn every_text_of_every_command_and_its_key_is_read() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let address = json!({
        "command": "link",
        "args": {
            "link": "00000000-0000-4000-8000-0000000000d2",
            "kind": "thread",
            "target": { "form": "address", "locator": "https://example.com/threads/" },
        },
    });
    let samples = Command::samples().into_iter().map(|sample| json!(sample));

    let mut read = Vec::new();
    for sample in samples.chain([address]) {
        for place in texts(&sample["args"], "") {
            let at = format!("/args{place}");
            let itself = sample.pointer(&at).and_then(Value::as_str).unwrap();
            for text in [github(), format!("{itself}{}", github())] {
                let mut holding = sample.clone();
                *holding.pointer_mut(&at).unwrap() = json!(text);
                let Ok(command) = serde_json::from_value::<Command>(holding) else {
                    continue;
                };
                let refused = sent(&store, card(1), &command, "read").await;
                let named = format!("{} {place}", sample["command"].as_str().unwrap());
                assert_eq!(code(&refused), Some(Code::Leak), "{named}");
                let refused = json!(refused.unwrap_err());
                assert_eq!(refused["details"]["found"][0]["field"], place, "{named}");
                read.push(named);
            }
        }
    }
    let keyed = format!("key-{}", github());
    let of_key = sent(&store, card(1), &comment(1, "Go ahead."), &keyed).await;
    empty.remove().await.unwrap();

    for place in [
        "comment /body",
        "split /pieces/1/title",
        "ask /options/0/text",
        "link /target/locator",
        "proof /entries/0/said/ran/command",
        "proof /entries/0/said/not_run/reason",
    ] {
        assert!(read.iter().any(|read| read == place), "{place}: {read:?}");
    }
    let of_key = json!(of_key.unwrap_err());
    assert_eq!(
        of_key["message"],
        "The command's key reads as holding a token of GitHub's, at its characters 5 to 44. The command was not taken, and nothing of it was written."
    );
    assert_eq!(
        of_key["details"]["found"],
        json!([{ "field": "key", "from": 5, "to": 44, "form": "github-token" }])
    );
}

/// Returns the JSON pointer of each text that `value` holds, at any depth, `place` before it.
fn texts(value: &Value, place: &str) -> Vec<String> {
    match value {
        Value::String(_) => vec![place.to_owned()],
        Value::Array(values) => (0..)
            .zip(values)
            .flat_map(|(at, value)| texts(value, &format!("{place}/{at}")))
            .collect(),
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(name, value)| texts(value, &format!("{place}/{name}")))
            .collect(),
        Value::Null | Value::Bool(_) | Value::Number(_) => Vec::new(),
    }
}

/// A token of the program's own is told by its checksum, and an attempt's, which has none, by its form; and where a command holds several credentials, the sentence says the first, and the details each one, in their order.
///
/// Scenario: a comment is sent whose body holds a letter of two bytes, a token that access keeps, an attempt's token and the id of a key of AWS's, with a space between two; and an edit whose title is ordinary, and whose body is an attempt's token alone.
///
/// Expected behavior:
/// - the first is refused in the words of the token that access keeps, which hold no doubt, and its details name the three by their characters' places;
/// - the second is refused in the words of an attempt's token, which say how it reads.
#[tokio::test]
async fn the_programs_own_tokens_are_named_and_every_credential_is_in_the_details() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let cloud = ["AK", "IA"].concat() + &made_up(16).to_uppercase();
    let three = format!("\u{e9} {} {} {cloud}", ours(), attempts(SAYS));
    let edit = json!({
        "command": "edit",
        "args": { "title": "The export drops a line", "body": attempts(SAYS) },
    });

    let of_three = sent(&store, card(1), &comment(1, &three), "three").await;
    let edit: Command = serde_json::from_value(edit).unwrap();
    let of_one = sent(&store, card(1), &edit, "one").await;
    empty.remove().await.unwrap();

    let (of_three, of_one) = (json!(of_three.unwrap_err()), json!(of_one.unwrap_err()));
    let found = |from: usize, length: usize, form: &str| json!({ "field": "/body", "from": from, "to": from + length - 1, "form": form });
    assert_eq!(
        of_three["message"],
        "The command's `/body` holds a token of this program's, at its characters 3 to 66. The command was not taken, and nothing of it was written."
    );
    assert_eq!(
        of_three["details"]["found"],
        json!([
            found(3, 64, "firstorder-token"),
            found(68, 170, "firstorder-attempt-token"),
            found(239, 20, "aws-access-key-id"),
        ])
    );
    assert_eq!(
        of_one["message"],
        "The command's `/body` reads as holding the token of an attempt, which is this program's own, at its characters 1 to 170. The command was not taken, and nothing of it was written."
    );
}

/// What only looks like a token of the program's own is no credential: one whose checksum is wrong, one that is cut short, and one that is written as its beginning.
///
/// Scenario: these texts are each asked whether they leak: a token that access keeps, alone and in the middle of a word; an attempt's, alone and after a word; the first with another last character, and without its last; an attempt's whose signature is a character short, one whose organisation is no id and one whose body is no JSON object; and the beginning of each before `…`. The token of the wrong checksum is sent in a comment too.
///
/// Expected behavior:
/// - each of the first four leaks, and none of the others;
/// - the comment commits.
#[tokio::test]
async fn a_token_of_ours_that_is_not_whole_or_not_true_is_no_credential() {
    let (ours, attempts_token) = (ours(), attempts(SAYS));
    let another = another_last(&ours);
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let committed = sent(&store, card(1), &comment(1, &another), "another").await;
    empty.remove().await.unwrap();

    for whole in [
        ours.clone(),
        format!("in{ours}more"),
        attempts_token.clone(),
        format!("Bearer {attempts_token}"),
    ] {
        assert!(leaks(&whole), "{whole:.17}, of {}", whole.len());
    }
    for honest in [
        another,
        ours.split_at(ours.len() - 1).0.to_owned(),
        attempts_token
            .split_at(attempts_token.len() - 1)
            .0
            .to_owned(),
        attempts_token.replacen(ORGANISATION, "Acme!", 1),
        attempts("no object of JSON"),
        "fo_laptop_acme_\u{2026}".to_owned(),
        "fo_attempt_acme_\u{2026}".to_owned(),
        "fo_".to_owned(),
    ] {
        assert!(!leaks(&honest), "{honest:.17}, of {}", honest.len());
    }
    assert!(committed.is_ok(), "{committed:?}");
}
