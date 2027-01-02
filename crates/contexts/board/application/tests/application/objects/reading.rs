// SPDX-License-Identifier: Apache-2.0
//! Who reads an organisation's configuration, by the role that they hold at the organisation or at one board, or by being an automation, and what a read that a store failed is answered. Who reads a board is in `boards`.

use std::collections::BTreeMap;

use firstorder_board_application::{
    Collected, Judging, On, PageAsked, Sender, Store, card_addressed, feed, list_objects,
    read_object, view,
};
use serde::{Serialize, Serializer};
use serde_json::{Value, json};
use wire::access::{At, Caller, OrganisationId, Permission, Role};
use wire::board::ActorId;
use wire::endpoints::{Asks, Method, declared};
use wire::object::{BoardSpec, Id, InForce, Object, RepositorySpec, SettingsSpec};
use wire::policy::{Policy, Tag};
use wire::{Code, Open, Page, Refusal};

use crate::given::{Granted, board, judging, kept};
use crate::objects::tags::{PAUSED, tagged};
use crate::objects::written::{organisation, owner};

/// Returns the object `id` of a collection of the tests' organisation, as `caller` reads it from `store` under `judging`, where `access` holds the grants.
pub(crate) async fn read_by<C: Collected, S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
    id: &str,
) -> Result<Object<C>, Box<Refusal>> {
    let sender = Sender {
        organisation: &organisation(),
        caller,
    };
    read_object(store, access, judging, &sender, id).await
}

/// Returns the page of a collection of the tests' organisation that begins after `after` and holds `limit` objects at the most, as `caller` reads it from `store` under `judging`, where `access` holds the grants.
pub(crate) async fn page_by<C: Collected, S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
    after: Option<&str>,
    limit: Option<usize>,
) -> Result<Page<Object<C>>, Box<Refusal>> {
    let sender = Sender {
        organisation: &organisation(),
        caller,
    };
    let asked = PageAsked {
        after: after.map(|id| id.parse().unwrap()),
        limit,
    };
    list_objects(store, access, judging, &sender, &asked).await
}

/// Returns the settings of the tests' organisation, as `caller` reads them from `store` under `judging`, where `access` holds the grants.
async fn settings_by<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    read_by(store, access, judging, caller, "settings").await
}

/// Returns the settings of the tests' organisation, as the policy's first owner reads them from `store`.
pub(crate) async fn settings_of<S: Store>(store: &S) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    settings_by(store, &Granted::default(), &judging(&["main"]), &owner()).await
}

/// Returns the laptop of a person whom the policy does not list.
pub(crate) fn stranger() -> Caller {
    Caller::Laptop {
        actor: ActorId::numbered(0xe0ff),
        role: Role::Guest,
    }
}

/// Whether a read answers what was asked for, or is refused `not_permitted`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Answered {
    /// It answers it.
    Read,
    /// It is refused.
    Refused,
}

/// Returns which of the two `answer` is.
fn answered<T: std::fmt::Debug>(answer: &Result<T, Box<Refusal>>) -> Answered {
    match answer {
        Ok(_) => Answered::Read,
        Err(refusal) => {
            assert_eq!(
                refusal.code(),
                Open::Known(Code::NotPermitted),
                "{answer:?}"
            );
            Answered::Refused
        }
    }
}

/// Whoever is no more than a guest at the organisation reads nothing of its configuration, and is told so before anything of it is said.
///
/// Scenario: the laptop of a person whom the policy does not list, and who holds no grant, reads the settings, lists the tags, and reads the tag `paused`, which the policy declares, and the tag `missing`, which it does not.
///
/// Expected behavior:
/// - it is refused the settings `not_permitted` for want of a grant of `settings.read`, which an `admin` can give, in a sentence that says nothing of them;
/// - it is refused the list and each tag `not_permitted` for want of `policy.read`, in one text, which says neither whether there is a tag nor which.
#[tokio::test]
async fn a_guest_reads_no_configuration() {
    let empty = tagged(PAUSED).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["main"]));
    let guest = stranger();

    let settings = settings_by(&store, &access, &judging, &guest).await;
    let list = page_by::<Tag, _>(&store, &access, &judging, &guest, None, None).await;
    let paused = read_by::<Tag, _>(&store, &access, &judging, &guest, "paused").await;
    let missing = read_by::<Tag, _>(&store, &access, &judging, &guest, "missing").await;
    empty.remove().await.unwrap();

    let [list, paused, missing] = [list.map(|_| ()), paused.map(|_| ()), missing.map(|_| ())]
        .map(|read| json!(read.unwrap_err()));
    assert_eq!(
        [
            &list["code"],
            &list["message"],
            &list["details"]["permission"]
        ],
        [
            "not_permitted",
            "This caller may not do this: no grant or relation of theirs gives `policy.read` here.",
            "policy.read",
        ]
    );
    assert_eq!([&paused, &missing], [&list, &list]);

    assert_eq!(
        json!(settings.unwrap_err()),
        json!({
            "code": "not_permitted",
            "class": "forbidden",
            "message": "This caller may not do this: no grant or relation of theirs gives `settings.read` here.",
            "retryable": false,
            "details": {"step": "given", "permission": "settings.read", "missing": "grant", "ask": ["admin"]},
        })
    );
}

/// Returns how each read of the configuration of the organisation of `store` answers `caller` under `judging`, where `access` holds the grants: the settings, the list of the tags, and the tag `paused`.
async fn reads_of<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
) -> [Answered; 3] {
    let settings = settings_by(store, access, judging, caller).await;
    let list = page_by::<Tag, _>(store, access, judging, caller, None, None).await;
    let paused = read_by::<Tag, _>(store, access, judging, caller, "paused").await;
    [answered(&settings), answered(&list), answered(&paused)]
}

/// Returns what [`reads_of`] does of the laptop of a person whom the policy does not list, and who is given `role` alone, at `at`.
async fn read_as<S: Store>(store: &S, judging: &Judging, role: &str, at: At) -> [Answered; 3] {
    let (access, person) = (Granted::default(), stranger());
    access.give(*person.actor(), role, at);
    reads_of(store, &access, judging, &person).await
}

/// Each default role, given at the organisation, reads the collections of the configuration that this test's own table says, and no other.
///
/// Scenario: a person whom the policy does not list reads the settings, lists the tags and reads the tag `paused`, on their laptop, once for each default role, which they are given alone at the organisation.
///
/// Expected behavior:
/// - `admin` alone reads the settings;
/// - `admin`, `member`, `maintainer`, `engineer` and `viewer` read the tags, the list and the one alike, and neither `reporter` nor `guest` does.
#[tokio::test]
async fn each_default_role_reads_what_the_table_says() {
    use Answered::{Read, Refused};
    let table = [
        ("admin", Read, Read),
        ("member", Refused, Read),
        ("maintainer", Refused, Read),
        ("engineer", Refused, Read),
        ("reporter", Refused, Refused),
        ("viewer", Refused, Read),
        ("guest", Refused, Refused),
    ];
    let empty = tagged(PAUSED).await;
    let (store, judging) = (empty.store(), judging(&["main"]));

    let mut met = Vec::new();
    for (role, ..) in table {
        let [settings, list, paused] = read_as(&store, &judging, role, At::Organisation).await;
        assert_eq!(list, paused, "{role}");
        met.push((role, settings, list));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, table);
}

/// A role that is held at one board alone reads nothing of the organisation's configuration, since neither the settings nor the tags are a board's.
///
/// Scenario: a person whom the policy does not list reads the settings, lists the tags and reads the tag `paused`, on their laptop, once for each of the five default roles that are a board's, which they are given alone at the board `main`, which the policy states.
///
/// Expected behavior:
/// - each of the five is refused the settings, the list and the one tag, `not_permitted`.
#[tokio::test]
async fn a_role_held_at_one_board_alone_reads_no_configuration() {
    let roles = ["maintainer", "engineer", "reporter", "viewer", "guest"];
    let empty = tagged(PAUSED).await;
    let (store, judging) = (empty.store(), judging(&["main"]));

    let mut met = Vec::new();
    for role in roles {
        let at = At::Board(board("main"));
        met.push((role, read_as(&store, &judging, role, at).await));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, roles.map(|role| (role, [Answered::Refused; 3])));
}

/// The spec of a collection that these tests alone have, which holds no object, and whose reads ask `audit.read`, a permission that an automation's credential does not hold.
#[derive(Debug)]
enum Audited {}

impl Serialize for Audited {
    fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
        match *self {}
    }
}

impl Collected for Audited {
    const COLLECTION: &'static str = "audited";
    const READ: Permission = Permission::AuditRead;
    const ON: On = On::Organisation;

    fn taken(_: Policy) -> BTreeMap<Id, Self> {
        BTreeMap::new()
    }

    fn left_out(&self, _: &OrganisationId, _: &Id) -> BTreeMap<String, InForce> {
        match *self {}
    }
}

/// An automation reads the settings and the tags, whose permissions its credential holds, and is asked for each as anyone is; and the laptop of a member whose role holds neither permission reads neither.
///
/// Scenario: an automation, which the policy does not list and to which no grant is kept, the laptop of a person whom the policy lists as a reporter, and the policy's first owner each read the settings, list the tags, read the tag `paused`, and list a collection of these tests alone, whose reads ask `audit.read`, which an automation's credential does not hold.
///
/// Expected behavior:
/// - the automation reads the settings, the list and the tag, and is refused the last collection, `not_permitted`;
/// - the reporter's laptop is refused each of the four, `not_permitted`;
/// - the owner reads all four.
#[tokio::test]
async fn an_automation_reads_what_its_credential_holds_and_a_reporters_laptop_nothing() {
    use Answered::{Read, Refused};
    let empty = tagged(PAUSED).await;
    let (store, access, mut judging) = (empty.store(), Granted::default(), judging(&["main"]));
    let reporter = ActorId::numbered(0xe002);
    judging.listed.insert(reporter, Role::Reporter);
    judging.roles.insert(reporter, Role::Reporter);
    let callers = [
        Caller::Automation {
            actor: ActorId::numbered(0xa001),
        },
        Caller::Laptop {
            actor: reporter,
            role: Role::Reporter,
        },
        owner(),
    ];

    let mut met = Vec::new();
    for caller in &callers {
        let [settings, list, paused] = reads_of(&store, &access, &judging, caller).await;
        let audited = page_by::<Audited, _>(&store, &access, &judging, caller, None, None).await;
        met.push([settings, list, paused, answered(&audited)]);
    }
    empty.remove().await.unwrap();

    assert_eq!(met, [[Read, Read, Read, Refused], [Refused; 4], [Read; 4]]);
}

/// The table of the endpoints publishes, of each collection of the configuration, the permission that its reads ask, so that the two, each written by hand, say one thing.
///
/// Scenario: each row of the table that reads, but the cards', the asks' and the feed's, which hold no configuration, a turn's, which its own attempt reads and which hold none either, the one whose path names no organisation, since it tells its caller of themselves alone, the policy's, which is read whole and as no object, that of how the organisation stands, which is the flow's and no configuration, and the tokens', which access reads, is read for its collection and for what it asks, and held to this test's list of the collections that are read as objects, each with the permission that its reads ask. A new collection is added to the list.
///
/// Expected behavior:
/// - the rows are of the collections of the list, in the table's order, and of no other;
/// - each row asks the permission that the reads of its collection ask.
#[test]
fn each_collections_rows_ask_what_its_reads_ask() {
    let read = [
        (SettingsSpec::COLLECTION, SettingsSpec::READ),
        (BoardSpec::COLLECTION, BoardSpec::READ),
        (Tag::COLLECTION, Tag::READ),
        (RepositorySpec::COLLECTION, RepositorySpec::READ),
    ];

    let mut rows: Vec<(&str, Asks)> = declared()
        .filter(|row| row.address.method == Method::Get)
        .filter(|row| row.names_its_organisation())
        .filter(|row| {
            let others = [
                "cards", "asks", "feed", "turns", "policy", "state", "tokens",
            ];
            !others.contains(&row.collection)
        })
        .map(|row| (row.collection, row.asks))
        .collect();
    // The rows of one collection stand together, and are one where they ask one thing.
    rows.dedup();

    assert_eq!(
        rows,
        read.map(|(collection, permission)| {
            let first = permission;
            (collection, Asks::Permissions { first, also: &[] })
        })
    );
}

/// A read whose store is gone is answered in a read's words, which name no command and no key, since it has none to send again; and a card named for a command in a command's.
///
/// Scenario: a policy is kept, and then its database is removed; the settings, a card by its key and a page of the feed are read, and the same key is named for a command.
///
/// Expected behavior:
/// - the four are refused `busy`;
/// - the three reads say to ask again, in one sentence;
/// - the last says to send the same command again under its key.
#[tokio::test]
async fn a_read_whose_store_is_gone_says_to_ask_again() {
    let empty = kept(&["main"]).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["main"]));
    let (organisation, caller) = (organisation(), owner());
    let sender = Sender {
        organisation: &organisation,
        caller: &caller,
    };
    empty.remove().await.unwrap();

    let reads = [
        settings_of(&store).await.map(|_| ()),
        view(&store, &access, &judging, &sender, "PA-1")
            .await
            .map(|_| ()),
        feed(&store, &access, &judging, &sender, None, None)
            .await
            .map(|_| ()),
    ];
    let named = card_addressed(&store, &access, &judging, &sender, "PA-1").await;

    let said = |refusal: Box<Refusal>| -> [Value; 2] {
        [json!(refusal.code()), json!(refusal.to_string())]
    };
    for read in reads {
        assert_eq!(
            said(read.unwrap_err()),
            [
                "busy",
                "The store was busy, or its connection went, before what was asked for was read. Ask for it again."
            ]
        );
    }
    let [code, sentence] = said(named.unwrap_err());
    assert_eq!(code, "busy");
    assert!(
        sentence
            .as_str()
            .unwrap()
            .ends_with("Send the same command again under its key."),
        "{sentence}"
    );
}
