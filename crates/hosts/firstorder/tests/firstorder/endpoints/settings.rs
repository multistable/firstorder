// SPDX-License-Identifier: Apache-2.0
//! The read of an organisation's settings, as `serve` answers it: one that wrote none, one that wrote some, and each to its own caller alone, where they may read them.

use std::fs;

use serde_json::{Value, json};

use crate::calls::{BETA, beta, kept_token, served, settings_of};
use crate::policy::folder;
use crate::schema::admitted;
use crate::serve::{LOCAL, fresh, local};

/// The schema of what `GET /v1/orgs/{org}/settings` answers, as the repository holds it.
const SETTINGS: &str = include_str!("../../../../../../contracts/settings.json");

/// Returns the envelope of the settings of an organisation whose spec is `spec`, under the etag `etag`, and whose defaults are `defaults`.
fn answered(etag: &str, spec: &Value, defaults: &Value) -> Value {
    json!({
        "ok": true,
        "command": "settings",
        "result": {
            "id": "settings",
            "etag": etag,
            "generation": 1,
            "spec": spec,
            "defaults": defaults,
            "status": {"observed": 1, "conditions": []},
        },
        "next_actions": [],
    })
}

/// Whoever holds `admin` at an organisation reads its settings by a laptop's live token of it, what it wrote and each value in force that it left out, and reads no other's.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy with no `settings.toml` and with a first token; the organisation `beta` is made there, whose `settings.toml` gives a name and two working days, with a laptop's live token of its own; each token reads its own organisation's settings, and then the other's.
///
/// Expected behavior:
/// - both answers are 200, are admitted by the contract, and are what this test writes out: `local`'s spec is empty, and its four defaults are the program's, its id its name; `beta`'s spec holds the two that it wrote, and its defaults the other two; each etag is the digest that `shasum` gives of the object's canonical text;
/// - each read of the other's is 404 `no_organisation`, admitted by the contract, and holds no settings.
#[tokio::test]
async fn an_organisations_settings_are_read_by_its_own_token_alone() {
    let test = fresh().await;
    let ours = folder("settings unwritten", "OPS", "grace@example.com");
    let theirs = folder("settings written", "OPS", "grace@example.com");
    fs::write(
        theirs.join("settings.toml"),
        "name = \"Beta Works\"\nworking_days = [\"monday\", \"tuesday\"]\n",
    )
    .unwrap();
    let server = served(&test, &ours, "settings", &[]);
    let (listen, local) = (server.listen, server.token.clone());
    let beta = beta(&test, &theirs).await;

    let own = [(LOCAL, &local), (BETA, &beta)].map(|(org, token)| settings_of(org, listen, token));
    let others =
        [(LOCAL, &beta), (BETA, &local)].map(|(org, token)| settings_of(org, listen, token));
    drop(server);
    test.remove().await.unwrap();

    for (_, answer) in own.iter().chain(&others) {
        assert!(admitted(SETTINGS, answer), "{answer}");
    }
    assert_eq!(
        own,
        [
            (
                200,
                answered(
                    "7668845dc19c0b4412a6401fb935e8a47f6a566c54727a7cd1dbad265e609ba7",
                    &json!({}),
                    &json!({
                        "name": {"value": "local", "from": "binary"},
                        "unseen_ask_after_hours": {"value": 24, "from": "binary"},
                        "working_days": {"value": ["monday", "tuesday", "wednesday", "thursday", "friday"], "from": "binary"},
                        "zone": {"value": "UTC", "from": "binary"},
                    }),
                )
            ),
            (
                200,
                answered(
                    "83d5fbb9f2814bbd8cdba0b53d49a3419bcc15c91a1e7eef142f162b5d658c31",
                    &json!({"name": "Beta Works", "working_days": ["monday", "tuesday"]}),
                    &json!({
                        "unseen_ask_after_hours": {"value": 24, "from": "binary"},
                        "zone": {"value": "UTC", "from": "binary"},
                    }),
                )
            ),
        ]
    );
    for (status, answer) in &others {
        assert_eq!(
            (*status, &answer["error"]["code"], &answer["result"]),
            (404, &json!("no_organisation"), &Value::Null),
            "{answer}"
        );
    }
}

/// A person whose role does not hold `settings.read` is refused the settings, in words that are true of a read: it has no key, and nothing of it was to be kept.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that lists `alan@example.com` as a reporter; a laptop's live token of his reads the settings of `local`.
///
/// Expected behavior:
/// - it is answered 403 `not_permitted`, admitted by the contract, whose details name `settings.read`, and which holds no settings;
/// - its fix is what this test writes out, and asks for no key.
#[tokio::test]
async fn a_reporters_laptop_is_refused_the_settings_in_a_reads_words() {
    let test = fresh().await;
    let policy = folder("settings refused", "OPS", "grace@example.com");
    let server = served(&test, &policy, "settings refused", &[]);
    let token = kept_token(&local(&test), LOCAL, "alan@example.com").await;

    let (status, answer) = settings_of(LOCAL, server.listen, &token);
    drop(server);
    test.remove().await.unwrap();

    assert!(admitted(SETTINGS, &answer), "{answer}");
    assert_eq!(
        (
            status,
            &answer["error"]["code"],
            &answer["error"]["details"]["permission"],
            &answer["result"],
        ),
        (
            403,
            &json!("not_permitted"),
            &json!("settings.read"),
            &Value::Null
        )
    );
    assert_eq!(
        answer["fix"],
        "Leave it to a person. Where the refusal has `details`, leave it to one whom the policy in force lists, in its people file, in a role that holds the `permission` that they name, as an `owner` holds each and an `engineer` most, or who holds `admin` at the organisation; once the policy lists this caller so, ask again, but where `ask` in them is empty: no role would allow it to this caller. Where the refusal has none, a person reads it themselves or by their laptop's token, and this caller never does, whatever it is granted."
    );
}
