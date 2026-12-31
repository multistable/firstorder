// SPDX-License-Identifier: Apache-2.0
//! An organisation's tags as objects, as a door reads them from the store, one of them and a page at a time: what every collection that is listed does.

use std::collections::BTreeMap;

use board_infrastructure::testing::Empty;
use board_ports::{KeptObject, Store};
use firstorder_board_application::{Collected, keep_policy_files};
use serde::{Serialize, Serializer};
use serde_json::{Value, json};
use wire::access::{OrganisationId, Permission};
use wire::endpoints::LONGEST_ANSWER;
use wire::object::{Generation, Id, InForce};
use wire::policy::{Policy, Tag};
use wire::{Envelope, Refusal};

use crate::given::{Granted, files, judging, kept};
use crate::objects::reading::{page_by, read_by};
use crate::objects::written::owner;

/// The tag `paused`, as `tags.toml` writes it.
pub(crate) const PAUSED: &str =
    "[tag.paused]\nmeans = \"Paused by a person.\"\nhold = { what = \"turns\" }\n";

/// Returns an empty database whose store keeps the policy that states the board `main`, with the tags that `tags`, the text of `tags.toml`, declares.
pub(crate) async fn tagged(tags: &str) -> Empty {
    let empty = kept(&["main"]).await;
    declare(&empty, tags).await;
    empty
}

/// Keeps as the next policy of the store of `empty` the one that states the board `main`, with the tags that `tags`, the text of `tags.toml`, declares.
async fn declare(empty: &Empty, tags: &str) {
    let mut files = files(&["main"]);
    files.insert("tags.toml".to_owned(), tags.to_owned());
    keep_policy_files(&empty.store(), &files).await.unwrap();
}

/// The spec of a collection that these tests alone have, of 27 objects whatever the policy holds, each a text that JSON writes in 400000 characters, so that a page of them is long though the store keeps nothing long. All but the last four stand for a control character, U+0001, which JSON writes in six, so that there is a sixth of the characters to go through each time that an object is written: for its etag, for the page's count of its bytes, and by the test.
struct Long(String);

impl Serialize for Long {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl Collected for Long {
    const COLLECTION: &'static str = "long";
    const READ: Permission = Permission::PolicyRead;

    fn taken(_: Policy) -> BTreeMap<Id, Self> {
        let long = "\u{1}".repeat(66_666) + "mmmm";
        let objects = (0..27).map(|n| (format!("t{n:02}"), Self(long.clone())));
        objects
            .map(|(id, long)| (id.parse().unwrap(), long))
            .collect()
    }

    fn left_out(&self, _: &OrganisationId) -> BTreeMap<String, InForce> {
        BTreeMap::new()
    }
}

/// Returns the text of `tags.toml` that declares the five tags `a` to `e`, in no order.
fn five() -> String {
    ["e", "a", "c", "b", "d"]
        .map(|id| format!("[tag.{id}]\nmeans = \"The tag {id}.\"\n"))
        .concat()
}

/// Returns the tag `id` from the store of `empty`, as JSON writes it and the policy's first owner reads it, or the refusal.
async fn read(empty: &Empty, id: &str) -> Result<Value, Box<Refusal>> {
    let access = Granted::default();
    read_by::<Tag, _>(&empty.store(), &access, &judging(&["main"]), &owner(), id)
        .await
        .map(|object| serde_json::to_value(object).unwrap())
}

/// Returns the page of the tags that begins after `after` and holds `limit` of them at the most, from the store of `empty`, as JSON writes it and the policy's first owner reads it.
async fn page(empty: &Empty, after: Option<&str>, limit: Option<usize>) -> Value {
    let (access, judging) = (Granted::default(), judging(&["main"]));
    let store = empty.store();
    let page = page_by::<Tag, _>(&store, &access, &judging, &owner(), after, limit).await;
    serde_json::to_value(page.unwrap()).unwrap()
}

/// Keeps the object `id` of the tags at generation 3, managed by the Terraform workspace `infra`, beside the policy of the store of `empty`.
async fn keep_beside(empty: &Empty, id: &str) {
    let store = empty.store();
    let object = KeptObject {
        generation: Generation::try_from(3).unwrap(),
        manager: serde_json::from_value(json!({"manager": "terraform", "id": "infra"})).unwrap(),
    };
    let id: Id = id.parse().unwrap();
    let unit = store.lock_policy(store.begin().await.unwrap()).await;
    let unit = store.keep_object(unit.unwrap(), "tags", &id, &object).await;
    store.finish(unit.unwrap()).await.unwrap();
}

/// A tag is read as the policy kept last declares it, with what is in force where it is silent.
///
/// Scenario: a store keeps a policy that declares `paused`, with its meaning and its hold, and the tag is read.
///
/// Expected behavior:
/// - the object is what this test writes out: the id `paused`, an etag that is the digest of the object's canonical text, as `shasum` works it out, generation 1, no manager, the spec as it was written, its two lists in force as empty, and a status that observed generation 1.
#[tokio::test]
async fn a_tag_is_read_as_the_policy_declares_it() {
    let empty = tagged(PAUSED).await;

    let read = read(&empty, "paused").await;
    empty.remove().await.unwrap();

    assert_eq!(
        read,
        Ok(json!({
            "id": "paused",
            "etag": "c2b87ecf5be01baefdf08caa1f1f67588db0f960ca5c97ae74769066ef5256c4",
            "generation": 1,
            "spec": {"means": "Paused by a person.", "hold": {"what": "turns"}},
            "defaults": {
                "require": {"value": [], "from": "binary"},
                "set_by": {"value": [], "from": "binary"},
            },
            "status": {"observed": 1, "conditions": []},
        }))
    );
}

/// A list that a tag leaves out and one that it writes empty say one thing, so they are one object under one etag.
///
/// Scenario: a store keeps a policy that declares a tag with its meaning alone, then one that writes its `set_by` and its `require` as empty lists, and then one that names a setter; the tag is read after each.
///
/// Expected behavior:
/// - the second read is the first, its etag too;
/// - the third has another etag.
#[tokio::test]
async fn a_list_left_out_and_an_empty_one_have_one_etag() {
    let bare = "[tag.plain]\nmeans = \"A tag.\"\n";
    let (empty, mut read_after) = (kept(&["main"]).await, Vec::new());
    for lists in [
        "",
        "set_by = []\nrequire = []\n",
        "set_by = [\"kind:investigate\"]\n",
    ] {
        declare(&empty, &format!("{bare}{lists}")).await;
        read_after.push(read(&empty, "plain").await.unwrap());
    }
    empty.remove().await.unwrap();

    let [absent, written, other] = read_after.as_slice() else {
        panic!("one read of each: {read_after:?}");
    };
    assert_eq!(written, absent);
    assert_ne!(other["etag"], absent["etag"]);
}

/// The tags are listed a page at a time in the order of their ids, each as the read of it answers it, and a page that was cut gives the address of the next, whole.
///
/// Scenario: a store keeps a policy that declares the tags `a` to `e`, in no order, and keeps `b` at generation 3, managed by a Terraform workspace; pages of them are read: of 2 from the first, of 2 after `b`, of 2 after `d`, of any number after `bb`, which no tag has, and of any number from the first; then `a` and `b` are each read.
///
/// Expected behavior:
/// - the pages list `a` and `b`, `c` and `d`, `e`, `c` to `e`, and all five, and each says that there are 5 in all;
/// - the first two were cut, and give their last's id as `after`, and the address that lists what follows it, with the 2 that they were asked for; the others were not, and give neither;
/// - the objects of the first page are the two as they are read, `b` at generation 3.
#[tokio::test]
async fn tags_are_listed_a_page_at_a_time_in_the_order_of_their_ids() {
    let empty = tagged(&five()).await;
    keep_beside(&empty, "b").await;

    let first = page(&empty, None, Some(2)).await;
    let pages = [
        first.clone(),
        page(&empty, Some("b"), Some(2)).await,
        page(&empty, Some("d"), Some(2)).await,
        page(&empty, Some("bb"), None).await,
        page(&empty, None, None).await,
    ];
    let each = [read(&empty, "a").await, read(&empty, "b").await].map(Result::unwrap);
    empty.remove().await.unwrap();

    let said = pages.map(|page| {
        let items = page["items"].as_array().unwrap();
        let ids: Vec<Value> = items.iter().map(|tag| tag["id"].clone()).collect();
        json!([
            ids,
            page["total"],
            page["truncated"],
            page["after"],
            page["guidance"]
        ])
    });
    let next = |last: &str| {
        format!(
            "More of the 5 stand after `{last}`: ask `GET /v1/orgs/acme/tags?after={last}&limit=2` for the next page."
        )
    };
    assert_eq!(
        said,
        [
            json!([["a", "b"], 5, true, "b", next("b")]),
            json!([["c", "d"], 5, true, "d", next("d")]),
            json!([["e"], 5, false, null, null]),
            json!([["c", "d", "e"], 5, false, null, null]),
            json!([["a", "b", "c", "d", "e"], 5, false, null, null]),
        ]
    );
    assert_eq!(first["items"], json!(each));
    assert_eq!(each[1]["generation"], 3);
}

/// A page that lists nothing says what was read, so that a reader tells an organisation with no tag from a page past the last.
///
/// Scenario: the tags of a policy that declares none are listed; then those of the next, which declares five, after `z`.
///
/// Expected behavior:
/// - each lists none, and was not cut;
/// - the first says that the organisation has none, and the second that none of the 5 stands after `z`.
#[tokio::test]
async fn a_page_with_no_tag_says_why() {
    let empty = tagged("[tag]\n").await;
    let bare = page(&empty, None, None).await;
    declare(&empty, &five()).await;
    let past = page(&empty, Some("z"), None).await;
    empty.remove().await.unwrap();

    assert_eq!(
        [bare, past],
        [
            json!({"items": [], "count": 0, "total": 0, "truncated": false, "guidance": "The organisation has none."}),
            json!({"items": [], "count": 0, "total": 5, "truncated": false, "guidance": "Of the 5 in all, none stands after `z`."}),
        ]
    );
}

/// An address that names no tag is refused in one text, whatever it is that it names, so that its caller learns nothing of which it was.
///
/// Scenario: a store keeps a policy that declares `paused`, and keeps beside it what it held of `gone`, which the policy no longer declares; then `gone` is read, `missing`, which there never was, a text that is no id, and the empty text.
///
/// Expected behavior:
/// - each is refused `no_object`, in the one sentence that this test writes out, and with nothing more.
#[tokio::test]
async fn an_address_that_names_no_tag_is_refused_in_one_text() {
    let empty = tagged(PAUSED).await;
    keep_beside(&empty, "gone").await;

    let mut refused = Vec::new();
    for id in ["gone", "missing", "No Id", ""] {
        refused.push(json!(read(&empty, id).await.unwrap_err()));
    }
    empty.remove().await.unwrap();

    let one = json!({
        "code": "no_object",
        "class": "not_found",
        "message": "The address names no object of its collection that the caller may see.",
        "retryable": false,
    });
    assert_eq!(refused, vec![one; 4]);
}

/// A page lists as many objects as fit in the bytes that a client reads of an answer, ends before one more would pass them, and says where the next begins.
///
/// Scenario: a page of any number of objects is read, from the first, of a collection of 27 whose text is one that JSON writes in 400000 characters each, by the use case that lists the tags. JSON writes each object in 400165 bytes: its spec in 400002, with its quotes, and its other fields, their names and its braces in 163; and one more is the comma after it. So 26 of them, with the 4096 bytes that a page keeps for the answer about its things, are 10408412, and 27 would be 10808578, past the 10485760 of 10 MiB.
///
/// Expected behavior:
/// - the page lists 26, `t00` to `t25`, says that it was cut, that there are 27 in all and that the next begins after `t25`, and gives the address of the page after its last, with no `limit`, since it was asked for none;
/// - the first object is of the bytes that the scenario counts;
/// - the answer that holds the page is 10485760 bytes at the most.
#[tokio::test]
async fn a_page_ends_before_its_bytes_do() {
    let empty = kept(&["main"]).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["main"]));

    let page = page_by::<Long, _>(&store, &access, &judging, &owner(), None, None).await;
    empty.remove().await.unwrap();

    let answer = Envelope::answered("tags", page.unwrap(), Vec::new());
    let page = &serde_json::to_value(&answer).unwrap()["result"];
    let items = page["items"].as_array().unwrap();
    let ids: Vec<Value> = items.iter().map(|object| object["id"].clone()).collect();
    let fit: Vec<String> = (0..26).map(|n| format!("t{n:02}")).collect();
    assert_eq!(ids, fit);
    assert_eq!(
        [
            &page["count"],
            &page["total"],
            &page["truncated"],
            &page["after"]
        ],
        [&json!(26), &json!(27), &json!(true), &json!("t25")]
    );
    assert_eq!(
        page["guidance"],
        "More of the 27 stand after `t25`: ask `GET /v1/orgs/acme/tags?after=t25` for the next page."
    );
    assert_eq!(items[0].to_string().len(), 400_165);
    assert_eq!(LONGEST_ANSWER, 10_485_760, "say the new bound above");
    let bytes = serde_json::to_vec(&answer).unwrap().len();
    assert!(bytes <= 10_485_760, "{bytes} bytes");
}
