// SPDX-License-Identifier: Apache-2.0
//! A card that its caller may not see, named over HTTP by its id and by its key.

use pg::TestDatabase;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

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

    /// Creates, by Rosa, a card of her own under the id `id`, and returns what it answers.
    fn creates(&self, id: &str) -> (u16, Value) {
        let key = format!("create-{id}");
        create(self.server.listen, &self.rosa, &key, id, "fo", "Mine")
    }
}

/// Returns the id under which a command's key holds that no card has the key `key`, which anyone can work out: the first 16 bytes of the sha256 of its text.
fn own_id(key: &str) -> String {
    let digest = Sha256::digest(key);
    Uuid::from_slice(&digest[..16]).unwrap().to_string()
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
/// Scenario: the program serves a card, as above, that is hidden from Rosa; to the card's key, and to a key that no card has, Rosa comments: under a key given before with a comment to an id that no card has; under a fresh key, twice; under that same key in other words; and under a key given before with the same comment to a card of Rosa's own, which she created under the id that is worked out from the card's key. Then she sends that last comment to her own card again.
///
/// Expected behavior:
/// - the five are refused, in turn, `key_reused`, `no_card`, `no_card`, `key_reused` and `key_reused`, for the hidden card and for the other alike;
/// - each answer about the one is the answer about the other, in its status and in every word but the key that it names;
/// - Rosa's own card is created, and her comment on it answers 200 and, sent again at the end, the same receipt, for the one and for the other.
#[tokio::test]
async fn a_hidden_card_named_by_its_key_leaves_under_a_key_what_a_key_that_no_card_has_leaves() {
    let test = fresh().await;
    let hidden = Hidden::on(&test, "cards hidden keys").await;
    let missing = hidden.key.replace("-1", "-99");

    let answers = [hidden.key.clone(), missing].map(|card| {
        let [before, fresh, own] = ["before", "fresh", "own"].map(|key| format!("{key}-{card}"));
        let mine = own_id(&card);
        hidden.comments(OTHER, &before, "Me too.");
        let created = hidden.creates(&mine);
        let commented = hidden.comments(&mine, &own, "Me too.");
        let told = [
            (before.as_str(), "Me too."),
            (fresh.as_str(), "Me too."),
            (fresh.as_str(), "Me too."),
            (fresh.as_str(), "And me."),
            (own.as_str(), "Me too."),
        ]
        .map(|(key, body)| {
            let (status, answer) = hidden.comments(&card, key, body);
            let code = answer["error"]["code"].as_str().unwrap_or_default();
            (
                status,
                code.to_owned(),
                answer.to_string().replace(&card, "<key>"),
            )
        });
        let again = hidden.comments(&mine, &own, "Me too.");
        (told, [created, commented, again])
    });
    let (made, answer) = hidden.made.clone();
    drop(hidden);
    test.remove().await.unwrap();

    assert_eq!(made, 200, "{answer}");
    for (_, [created, commented, again]) in &answers {
        assert_eq!((created.0, commented.0), (200, 200), "{created:?}");
        assert_eq!(commented, again);
    }
    let [(of_hidden, _), (of_missing, _)] = &answers;
    let codes = of_hidden.each_ref().map(|(_, code, _)| code.as_str());
    assert_eq!(
        codes,
        [
            "key_reused",
            "no_card",
            "no_card",
            "key_reused",
            "key_reused"
        ]
    );
    assert_eq!(of_hidden, of_missing);
}
