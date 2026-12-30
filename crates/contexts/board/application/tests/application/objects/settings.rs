// SPDX-License-Identifier: Apache-2.0
//! An organisation's settings as an object, as a door reads them from the store: what the policy kept last holds of them, each value that it leaves out, what the store keeps of them beside it, and the etag.

use std::collections::BTreeSet;

use board_infrastructure::testing::Empty;
use board_ports::{KeptObject, Store};
use firstorder_board_application::keep_policy_files;
use serde_json::{Value, json};
use wire::Refusal;
use wire::object::{Generation, SettingsSpec};

use crate::given::{files, kept};
use crate::objects::reading::settings_of;

/// Returns the settings of the organisation `acme` from the store of `empty`, as JSON writes them and the policy's first owner reads them, or the refusal.
async fn read(empty: &Empty) -> Result<Value, Box<Refusal>> {
    settings_of(&empty.store())
        .await
        .map(|object| serde_json::to_value(object).unwrap())
}

/// The settings of an organisation that wrote nothing are an object whose spec is empty, and whose every value is the program's.
///
/// Scenario: a store keeps a policy with no `settings.toml`, and the settings of the organisation `acme` are read twice.
///
/// Expected behavior:
/// - the object is what this test writes out: the id `settings`, an etag that is the digest of the object's canonical text, as `shasum` works it out, generation 1, no manager, an empty spec, the four defaults, and a status that observed generation 1;
/// - both reads give the same.
#[tokio::test]
async fn an_organisation_that_wrote_nothing_reads_the_programs_settings() {
    let empty = kept(&["main"]).await;

    let (first, second) = (read(&empty).await, read(&empty).await);
    empty.remove().await.unwrap();

    assert_eq!(
        first,
        Ok(json!({
            "id": "settings",
            "etag": "7668845dc19c0b4412a6401fb935e8a47f6a566c54727a7cd1dbad265e609ba7",
            "generation": 1,
            "spec": {},
            "defaults": {
                "name": {"value": "acme", "from": "binary"},
                "unseen_ask_after_hours": {"value": 24, "from": "binary"},
                "working_days": {"value": ["monday", "tuesday", "wednesday", "thursday", "friday"], "from": "binary"},
                "zone": {"value": "UTC", "from": "binary"},
            },
            "status": {"observed": 1, "conditions": []},
        }))
    );
    assert_eq!(first, second);
}

/// The settings are those of the policy kept last, so that a policy kept since is read with no restart, under another etag.
///
/// Scenario: a store keeps a policy with no `settings.toml`, then one whose `settings.toml` gives a name and the hours of an ask, then one that gives the name alone; the settings are read after each.
///
/// Expected behavior:
/// - the spec is empty, then the two that were written, then the one, and each time the defaults are the others;
/// - each time the generation is 1, since a policy's files raise none;
/// - the three etags are three.
#[tokio::test]
async fn the_settings_are_those_of_the_policy_kept_last() {
    let empty = kept(&["main"]).await;
    let mut read_after = vec![read(&empty).await.unwrap()];
    for text in [
        "name = \"Acme\"\nunseen_ask_after_hours = 4\n",
        "name = \"Acme\"\n",
    ] {
        let mut files = files(&["main"]);
        files.insert("settings.toml".to_owned(), text.to_owned());
        keep_policy_files(&empty.store(), &files).await.unwrap();
        read_after.push(read(&empty).await.unwrap());
    }
    empty.remove().await.unwrap();

    let written: Vec<(&Value, Vec<&str>)> = read_after
        .iter()
        .map(|object| {
            let defaults = object["defaults"].as_object().unwrap();
            (
                &object["spec"],
                defaults.keys().map(String::as_str).collect(),
            )
        })
        .collect();
    assert_eq!(
        written,
        [
            (
                &json!({}),
                vec!["name", "unseen_ask_after_hours", "working_days", "zone"]
            ),
            (
                &json!({"name": "Acme", "unseen_ask_after_hours": 4}),
                vec!["working_days", "zone"]
            ),
            (
                &json!({"name": "Acme"}),
                vec!["unseen_ask_after_hours", "working_days", "zone"]
            ),
        ]
    );
    let generations: Vec<&Value> = read_after
        .iter()
        .map(|object| &object["generation"])
        .collect();
    assert_eq!(generations, [1, 1, 1]);
    let etags: BTreeSet<&str> = read_after
        .iter()
        .map(|object| object["etag"].as_str().unwrap())
        .collect();
    assert_eq!(etags.len(), 3, "{etags:?}");
}

/// The settings' generation and their manager are what the store keeps of them beside the policy, and their etag covers both.
///
/// Scenario: a store keeps a policy with no `settings.toml`, and a unit keeps the settings at generation 3, managed by the Terraform workspace `infra`; the settings of the organisation `acme` are read; then the files of another policy, with no `settings.toml` either, are kept as a program keeps a folder's, and the settings are read again.
///
/// Expected behavior:
/// - the object is at generation 3, its status observed 3, its manager is that workspace, its spec is empty, and its etag is the digest of its canonical text, as `shasum` works it out;
/// - the second read gives the same.
#[tokio::test]
async fn the_settings_generation_and_manager_are_those_kept_beside_the_policy() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let object = KeptObject {
        generation: Generation::try_from(3).unwrap(),
        manager: serde_json::from_value(json!({"manager": "terraform", "id": "infra"})).unwrap(),
    };
    let unit = store.lock_policy(store.begin().await.unwrap()).await;
    let unit = store
        .keep_object(
            unit.unwrap(),
            SettingsSpec::COLLECTION,
            &SettingsSpec::id(),
            &object,
        )
        .await
        .unwrap();
    store.finish(unit).await.unwrap();

    let first = read(&empty).await.unwrap();
    let later = keep_policy_files(&store, &files(&["main", "side"])).await;
    let second = read(&empty).await.unwrap();
    empty.remove().await.unwrap();

    let said = ["etag", "generation", "managed_by", "spec", "status"].map(|field| &first[field]);
    assert_eq!(
        said,
        [
            &json!("a07d405aa92f8e964542a50a65c21621a586a09e88a514e3d82acf797e513e4a"),
            &json!(3),
            &json!({"manager": "terraform", "id": "infra"}),
            &json!({}),
            &json!({"observed": 3, "conditions": []}),
        ]
    );
    assert_eq!(later.map(|number| number.get().get()), Ok(2));
    assert_eq!(second, first);
}

/// Settings of a store that keeps no policy, or one that does not read, are a bug that says so, and never the program's own.
///
/// Scenario: the settings are read from a store that keeps no policy, and then from one whose policy holds no file.
///
/// Expected behavior:
/// - each is refused `bug`: the first since the store keeps no policy, and the second since the policy kept last, number 1, does not read.
#[tokio::test]
async fn settings_with_no_policy_that_reads_are_a_bug() {
    let empty = Empty::create().await.unwrap();

    let none = read(&empty).await.unwrap_err();
    empty
        .kept("INSERT INTO policies (org, number, files) VALUES ('test', 1, '{}')")
        .await
        .unwrap();
    let unread = read(&empty).await.unwrap_err();
    empty.remove().await.unwrap();

    assert_eq!([json!(none.code()), json!(unread.code())], ["bug", "bug"]);
    assert_eq!(
        none.to_string(),
        "The store keeps no policy, which the making of an organisation keeps."
    );
    assert!(
        unread
            .to_string()
            .starts_with("The policy kept last, number 1, does not read: "),
        "{unread}"
    );
}
