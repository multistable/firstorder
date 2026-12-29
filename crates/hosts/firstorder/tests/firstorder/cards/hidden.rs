// SPDX-License-Identifier: Apache-2.0
//! A card that its caller may not see, named over HTTP by its id and by its key.

use serde_json::json;

use crate::calls::{CARD, OTHER, by, cards_of, create, http, kept_token, pairs, read, served};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// A command to a card that is hidden from its caller is answered as one to a card that is not there: by its id, in the words of an id that no card has, and by its key, in those of a key that no card has.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, by which its first admin creates a card; a laptop's token is kept for Rosa, whom the policy does not list; by it, the card is commented on by its id and by its key, and so are two that no card has, an id and a key.
///
/// Expected behavior:
/// - each is answered 404, `no_card`;
/// - by an id, each says that no card has it, and by a key, each says so of the key that it named.
#[tokio::test]
async fn a_hidden_card_named_by_its_key_is_answered_as_a_key_that_no_card_has() {
    let test = fresh().await;
    let policy = folder("cards hidden", "OPS", "grace@example.com");
    let server = served(&test, &policy, "cards hidden", &[]);
    let (made, answer) = create(
        server.listen,
        &server.token,
        "create-1",
        CARD,
        "fo",
        "The export",
    );
    let (_, view) = read(server.listen, &server.token, CARD);
    let key = view["result"]["key"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let rosa = kept_token(&local(&test), LOCAL, "rosa@example.com").await;
    let words = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Me too." });
    let missing = key.replace("-1", "-99");

    let named = [CARD, OTHER, key.as_str(), missing.as_str()];
    let answers = named.map(|card| {
        let sent = format!("hidden-{card}");
        http(
            server.listen,
            "POST",
            &format!("{}/{card}/comment", cards_of(LOCAL)),
            &pairs(&by(&rosa, Some(&sent))),
            &words.to_string(),
        )
    });
    drop(server);
    test.remove().await.unwrap();

    assert_eq!(made, 200, "{answer}");
    let said = answers.map(|(status, answer)| {
        let error = &answer["error"];
        assert_eq!(
            (status, &error["code"]),
            (404, &json!("no_card")),
            "{answer}"
        );
        error["message"].as_str().unwrap_or_default().to_owned()
    });
    let by_id = "No card has this id.".to_owned();
    let by_key = |key: &str| format!("No card is named `{key}`.");
    assert_eq!(said, [by_id.clone(), by_id, by_key(&key), by_key(&missing)]);
}
