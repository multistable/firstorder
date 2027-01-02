// SPDX-License-Identifier: Apache-2.0
//! What a served program answers of a card beside the card itself, and the built program's `card show` prints in full: by what name people call those whom it names, as the policy in force writes them, and what its reader may do on it.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::{CARD, CARD_VIEW, by, cards_of, create, http, kept_token, pairs, read, served};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// Serves the organisation `local`, made on an empty test database with a first token, Grace's, the policy's owner, under the name `name`; keeps a laptop's token for Rosa, whom the policy does not list; has her create a card, by which Grace is its owner, and Grace comment on it; and returns the card as Rosa reads it over HTTP and as the built program's `card show` prints it in full for Grace.
async fn read_by_both(name: &str) -> [Value; 2] {
    let test = fresh().await;
    let policy = folder(name, "OPS", "grace@example.com");
    let server = served(&test, &policy, name, &[]);
    let rosa = kept_token(&local(&test), LOCAL, "rosa@example.com").await;
    let listen = server.listen;
    let made = create(listen, &rosa, "create-1", CARD, "fo", "The export");
    let words = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Seen." });
    let said = http(
        listen,
        "POST",
        &format!("{}/{CARD}/comment", cards_of(LOCAL)),
        &pairs(&by(&server.token, Some("comment-1"))),
        &words.to_string(),
    );

    let (_, rosas) = read(listen, &rosa, CARD);
    let (_, graces) = commanded(&server, &["card", "show", CARD, "--detail", "full"]);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!((made.0, said.0), (200, 200), "{} {}", made.1, said.1);
    [rosas, graces]
}

/// Whoever reads a card is told the name that the policy gives each person whom the card shows them by their actor, a guest who reported it as the policy's owner, and is told nobody's address.
///
/// Scenario: [`read_by_both`]'s: a guest, Rosa, reported a card that Grace owns and comments on, and each reads it by their laptop.
///
/// Expected behavior:
/// - each answer is one that the contract admits;
/// - each holds the same two people, in the order of their ids: Rosa, its reporter and its creator, with no name, and Grace, its owner, by her name;
/// - neither holds the address of either.
#[tokio::test]
async fn whoever_reads_a_card_is_told_the_names_of_its_people_and_no_address() {
    let [rosas, graces] = read_by_both("cards named").await;

    let view = &rosas["result"];
    let mut people = [
        json!({"actor": view["reporter"], "parts": ["reporter", "creator"]}),
        json!({"actor": view["comments"][0]["author"], "name": "Grace", "parts": ["owner"]}),
    ];
    people.sort_by_key(|person| person["actor"].to_string());
    for answer in [&rosas, &graces] {
        assert!(admitted(CARD_VIEW, answer), "{answer}");
        assert_eq!(answer["result"]["people"], Value::from(people.to_vec()));
        assert!(!answer.to_string().contains("@example.com"), "{answer}");
    }
}

/// Whoever reads a card is told what they may do on it from where they read it: a guest who reported it little, and the policy's owner, from their laptop, all but what is a person's own act.
///
/// Scenario: [`read_by_both`]'s: a guest, Rosa, reported a card that Grace, the policy's owner, owns, and each reads it by their laptop.
///
/// Expected behavior:
/// - each answer is one that the contract admits;
/// - Rosa is told the role `guest`, and that she reads the card, comments on it, answers and attaches;
/// - Grace is told the role `admin`, and each permission that a command to the card asks, with those of its two reads, but the seven that are a person's own act: `card.accept`, `card.decline`, `card.waive`, `card.tag_guarded`, `card.verdict`, `card.signoff` and `card.withdraw`;
/// - neither is told of an ask, since the card holds none.
#[tokio::test]
async fn whoever_reads_a_card_is_told_what_they_may_do_there() {
    let [rosas, graces] = read_by_both("cards held").await;

    for answer in [&rosas, &graces] {
        assert!(admitted(CARD_VIEW, answer), "{answer}");
    }
    assert_eq!(
        rosas["result"]["may"],
        json!({
            "role": "guest",
            "holds": ["card.read", "card.comment", "card.answer", "card.attach"],
            "answers": [],
        })
    );
    assert_eq!(
        graces["result"]["may"],
        json!({
            "role": "admin",
            "holds": [
                "card.read",
                "card.comment",
                "card.edit",
                "card.move",
                "card.take",
                "card.assign",
                "card.tag",
                "card.close",
                "card.reopen",
                "card.answer",
                "card.split",
                "card.note",
                "card.link",
                "card.attach",
                "card.ask",
                "card.check",
                "card.proof",
                "card.pause",
                "private.read",
            ],
            "answers": [],
        })
    );
}
