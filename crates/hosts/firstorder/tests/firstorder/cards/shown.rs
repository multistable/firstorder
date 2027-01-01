// SPDX-License-Identifier: Apache-2.0
//! What a served program answers of a card beside the card itself, and the built program's `card show` prints: by what name people call those whom it names, as the policy in force writes them.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::{CARD, CARD_VIEW, by, cards_of, create, http, kept_token, pairs, read, served};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// Whoever reads a card is told the name that the policy gives each person whom the card shows them by their actor, a guest who reported it as the policy's owner, and is told nobody's address.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, Grace's, the policy's owner; a laptop's token is kept for Rosa, whom the policy does not list, and she creates a card, by which Grace is its owner; Grace comments on it. Rosa reads it over HTTP, and the built program's `card show` prints it for Grace.
///
/// Expected behavior:
/// - each answer is one that the contract admits;
/// - each holds the same two people, in the order of their ids: Rosa, its reporter and its creator, with no name, and Grace, its owner, by her name;
/// - neither holds the address of either.
#[tokio::test]
async fn whoever_reads_a_card_is_told_the_names_of_its_people_and_no_address() {
    let test = fresh().await;
    let policy = folder("cards shown", "OPS", "grace@example.com");
    let server = served(&test, &policy, "cards shown", &[]);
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
    let (_, graces) = commanded(&server, &["card", "show", CARD]);
    drop(server);
    test.remove().await.unwrap();

    assert_eq!((made.0, said.0), (200, 200), "{} {}", made.1, said.1);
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
