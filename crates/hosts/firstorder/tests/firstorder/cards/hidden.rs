// SPDX-License-Identifier: Apache-2.0
//! A card that its caller may not see, named over HTTP by its id and by its key.

use pg::TestDatabase;
use serde_json::{Value, json};

use crate::calls::{
    CARD, OTHER, Served, by, cards_of, create, http, kept_token, pairs, read, served,
};
use crate::policy::folder;
use crate::serve::{LOCAL, fresh, local};

/// A program that serves a card, and a person from whom it is hidden.
struct Hidden {
    /// The program.
    server: Served,
    /// What the card's create was answered, by its first admin.
    made: (u16, Value),
    /// The card's key.
    key: String,
    /// A token of Rosa's laptop, whom the policy does not list.
    rosa: String,
}

impl Hidden {
    /// Serves the organisation `local` on `test`, which is empty, with a card that its first admin created; the files of the test `name` go to a folder of its own.
    async fn on(test: &TestDatabase, name: &str) -> Self {
        let policy = folder(name, "OPS", "grace@example.com");
        let server = served(test, &policy, name, &[]);
        let (listen, token) = (server.listen, &server.token);
        let made = create(listen, token, "create-1", CARD, "fo", "The export");
        let (_, view) = read(listen, token, CARD);
        let key = view["result"]["key"].as_str().unwrap_or_default();
        Self {
            key: key.to_owned(),
            rosa: kept_token(&local(test), LOCAL, "rosa@example.com").await,
            made,
            server,
        }
    }

    /// Comments, by Rosa, on the card that `card` names, with the words `body`, under the key `key`, and returns what it answers.
    fn comments(&self, card: &str, key: &str, body: &str) -> (u16, Value) {
        let words = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": body });
        http(
            self.server.listen,
            "POST",
            &format!("{}/{card}/comment", cards_of(LOCAL)),
            &pairs(&by(&self.rosa, Some(key))),
            &words.to_string(),
        )
    }
}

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
    let hidden = Hidden::on(&test, "cards hidden").await;
    let key = hidden.key.clone();
    let missing = key.replace("-1", "-99");

    let named = [CARD, OTHER, key.as_str(), missing.as_str()];
    let answers = named.map(|card| hidden.comments(card, &format!("hidden-{card}"), "Me too."));
    let (made, answer) = hidden.made.clone();
    drop(hidden);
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

/// A command to a card named by its key leaves the same under its caller's key whether the card is hidden from them or is not there, so that no key given again tells the two apart.
///
/// Scenario: the program serves a card, as above, that is hidden from Rosa; to the card's key, and to a key that no card has, Rosa comments: under a key given before with a comment to an id that no card has; under a fresh key, twice; and under that same key in other words.
///
/// Expected behavior:
/// - the four are refused, in turn, `key_reused`, `no_card`, `no_card` and `key_reused`, for the hidden card and for the other alike;
/// - each answer about the one is the answer about the other, in its status and in every word but the key that it names.
#[tokio::test]
async fn a_hidden_card_named_by_its_key_leaves_under_a_key_what_a_key_that_no_card_has_leaves() {
    let test = fresh().await;
    let hidden = Hidden::on(&test, "cards hidden keys").await;
    let missing = hidden.key.replace("-1", "-99");

    let answers = [hidden.key.clone(), missing].map(|card| {
        let (before, fresh) = (format!("before-{card}"), format!("fresh-{card}"));
        hidden.comments(OTHER, &before, "Me too.");
        [
            (before.as_str(), "Me too."),
            (fresh.as_str(), "Me too."),
            (fresh.as_str(), "Me too."),
            (fresh.as_str(), "And me."),
        ]
        .map(|(key, body)| {
            let (status, answer) = hidden.comments(&card, key, body);
            let code = answer["error"]["code"].as_str().unwrap_or_default();
            (
                status,
                code.to_owned(),
                answer.to_string().replace(&card, "<key>"),
            )
        })
    });
    let (made, answer) = hidden.made.clone();
    drop(hidden);
    test.remove().await.unwrap();

    assert_eq!(made, 200, "{answer}");
    let codes = answers[0].each_ref().map(|(_, code, _)| code.as_str());
    assert_eq!(codes, ["key_reused", "no_card", "no_card", "key_reused"]);
    assert_eq!(answers[0], answers[1]);
}
