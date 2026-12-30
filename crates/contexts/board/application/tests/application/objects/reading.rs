// SPDX-License-Identifier: Apache-2.0
//! Who reads an organisation's configuration, by the role that they hold at the organisation, and what a read that a store failed is answered.

use firstorder_board_application::{Judging, Sender, Store, card_addressed, feed, settings, view};
use serde_json::{Value, json};
use wire::access::{At, Caller, Role};
use wire::board::ActorId;
use wire::object::{Object, SettingsSpec};
use wire::{Code, Open, Refusal};

use crate::given::{Granted, judging, kept};
use crate::objects::written::{organisation, owner};

/// Returns the settings of the tests' organisation, as `caller` reads them from `store` under `judging`, where `access` holds the grants.
async fn read_by<S: Store>(
    store: &S,
    access: &Granted,
    judging: &Judging,
    caller: &Caller,
) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    let sender = Sender {
        organisation: &organisation(),
        caller,
    };
    settings(store, access, judging, &sender).await
}

/// Returns the settings of the tests' organisation, as the policy's first owner reads them from `store`.
pub(crate) async fn settings_of<S: Store>(store: &S) -> Result<Object<SettingsSpec>, Box<Refusal>> {
    read_by(store, &Granted::default(), &judging(&["main"]), &owner()).await
}

/// Returns the laptop of a person whom the policy does not list.
fn stranger() -> Caller {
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
/// Scenario: the laptop of a person whom the policy does not list, and who holds no grant, reads the settings.
///
/// Expected behavior:
/// - it is refused `not_permitted` for want of a grant of `settings.read`, which an `admin` can give, in a sentence that says nothing of the settings.
#[tokio::test]
async fn a_guest_reads_no_configuration() {
    let empty = kept(&["main"]).await;
    let (store, access, judging) = (empty.store(), Granted::default(), judging(&["main"]));

    let settings = read_by(&store, &access, &judging, &stranger()).await;
    empty.remove().await.unwrap();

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

/// Each default role reads the collections of the configuration that this test's own table says, and no other, whether it is given at the organisation or a board's people hold it.
///
/// Scenario: a person whom the policy does not list reads the settings, on their laptop, once for each default role, which they are given alone at the organisation.
///
/// Expected behavior:
/// - `admin` alone reads the settings.
#[tokio::test]
async fn each_default_role_reads_what_the_table_says() {
    use Answered::{Read, Refused};
    let table = [
        ("admin", Read),
        ("member", Refused),
        ("maintainer", Refused),
        ("engineer", Refused),
        ("reporter", Refused),
        ("viewer", Refused),
        ("guest", Refused),
    ];
    let empty = kept(&["main"]).await;
    let (store, judging) = (empty.store(), judging(&["main"]));

    let mut met = Vec::new();
    for (role, _) in table {
        let access = Granted::default();
        access.give(*stranger().actor(), role, At::Organisation);
        let settings = read_by(&store, &access, &judging, &stranger()).await;
        met.push((role, answered(&settings)));
    }
    empty.remove().await.unwrap();

    assert_eq!(met, table);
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
