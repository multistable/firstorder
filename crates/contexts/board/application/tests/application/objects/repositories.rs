// SPDX-License-Identifier: Apache-2.0
//! An organisation's repositories as objects, as a door reads them from the store: each as its entry of the policy says it, under the entry's id or the one that its name gives.

use board_infrastructure::testing::Empty;
use firstorder_board_application::keep_policy_files;
use serde_json::{Value, json};
use wire::Refusal;
use wire::object::RepositorySpec;

use crate::given::{Granted, files, judging, kept};
use crate::objects::reading::{page_by, read_by};
use crate::objects::written::owner;

/// Two repositories, as `repositories.toml` writes them in the order in which a change lands: one whose entry gives each key, its id among them, and one whose entry gives its name alone.
const TWO: &str = r#"
[[repository]]
id = "site"
forge_id = 870214563
name = "acme/Web.site"
required = ["ci-ok"]
merge = "queue"
applied_by = "apply/"

[[repository]]
name = "acme/core"
"#;

/// Returns an empty database whose store keeps the policy that states the board `main`, with the repositories that `repositories`, the text of `repositories.toml`, lists.
async fn listing(repositories: &str) -> Empty {
    let empty = kept(&["main"]).await;
    let mut files = files(&["main"]);
    files.insert("repositories.toml".to_owned(), repositories.to_owned());
    keep_policy_files(&empty.store(), &files).await.unwrap();
    empty
}

/// Returns the repository `id` from the store of `empty`, as JSON writes it and the policy's first owner reads it, or the refusal.
async fn read(empty: &Empty, id: &str) -> Result<Value, Box<Refusal>> {
    let (access, judging) = (Granted::default(), judging(&["main"]));
    let store = empty.store();
    let object = read_by::<RepositorySpec, _>(&store, &access, &judging, &owner(), id).await?;
    Ok(serde_json::to_value(object).unwrap())
}

/// Returns the first page of the repositories, of any number, from the store of `empty`, as JSON writes it and the policy's first owner reads it.
async fn page(empty: &Empty) -> Value {
    let (access, judging) = (Granted::default(), judging(&["main"]));
    let store = empty.store();
    let page = page_by::<RepositorySpec, _>(&store, &access, &judging, &owner(), None, None).await;
    serde_json::to_value(page.unwrap()).unwrap()
}

/// A repository is read as its entry of the policy says it, under the id that the entry gives or the second part of its name, and never as more than that: each value that the entry leaves out is in the defaults, and one that is the forge's to say has none there, so that what is not known is never read as nothing.
///
/// Scenario: the policy lists `acme/Web.site`, whose entry gives each key and the id `site`, and then `acme/core`, whose entry gives its name alone; the first owner reads `site` and `core`, and is listed them.
///
/// Expected behavior:
/// - each is what this test writes out: an etag that is the digest of the object's canonical text, as `shasum` works it out, generation 1, no manager, a spec of what the entry says and not of its id, and a status that observed generation 1;
/// - `site` leaves nothing out, and `core` leaves out its number at the forge and what it requires, both from `forge` with no value, and how it merges, `direct` from `binary`;
/// - the list holds the two as they are read, in the order of their ids and not of their entries.
#[tokio::test]
async fn a_repository_is_read_as_its_entry_says_it() {
    let empty = listing(TWO).await;

    let [site, core] = [read(&empty, "site").await, read(&empty, "core").await].map(Result::unwrap);
    let list = page(&empty).await;
    empty.remove().await.unwrap();

    assert_eq!(
        site,
        json!({
            "id": "site",
            "etag": "12f57aad01b69e827f7afbf5996ed54aeb29ecb3c88b09237981b6fa3ea33533",
            "generation": 1,
            "spec": {
                "forge_id": 870_214_563,
                "name": "acme/Web.site",
                "required": ["ci-ok"],
                "merge": "queue",
                "applied_by": "apply/",
            },
            "defaults": {},
            "status": {"observed": 1, "conditions": []},
        })
    );
    assert_eq!(
        core,
        json!({
            "id": "core",
            "etag": "5a83b7f81f7cc4b98065de3b634a9195d82b9ed97f5550b153fc266e07d2fe31",
            "generation": 1,
            "spec": {"name": "acme/core"},
            "defaults": {
                "forge_id": {"from": "forge"},
                "merge": {"value": "direct", "from": "binary"},
                "required": {"from": "forge"},
            },
            "status": {"observed": 1, "conditions": []},
        })
    );
    assert_eq!(list["items"], json!([core, site]));
}

/// A policy that was kept before a repository had an id still reads, and lists each repository that an address can name: an entry that gives no id, whose name gives no slug, is no object, and of two entries of one id the first is.
///
/// Scenario: a store keeps a policy that lists `acme/core`, `acme/Docs.old` and `other/core`, none of which gives an id; the first owner is listed the repositories, and reads `core`.
///
/// Expected behavior:
/// - the list holds one repository, of one in all: `core`, whose name is `acme/core`;
/// - it is what the read answers.
#[tokio::test]
async fn an_entry_that_no_address_can_name_is_no_object() {
    let names = ["acme/core", "acme/Docs.old", "other/core"];
    let entries = names.map(|name| format!("[[repository]]\nname = \"{name}\"\n"));
    let empty = listing(&entries.concat()).await;

    let (list, core) = (page(&empty).await, read(&empty, "core").await);
    empty.remove().await.unwrap();

    let core = core.unwrap();
    assert_eq!(core["spec"]["name"], "acme/core");
    assert_eq!(
        [&list["items"], &list["total"]],
        [&json!([core]), &json!(1)]
    );
}
