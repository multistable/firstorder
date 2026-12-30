// SPDX-License-Identifier: Apache-2.0
//! The first admin of an organisation that a command made, while the program serves: they own the cards there, by their grant alone, and act there no more once it is revoked.

use access_application::{Place, Store as _, revoke};
use board_application::{
    Addressed, Doing, Judging, Sender, Sent, Store, commit, judging, read_card,
};
use board_infrastructure::PostgresStore;
use serde_json::json;
use wire::Refusal;
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, CardId, Command, Committed};

use super::{ACME, ORG_CREATE, acme, answered, migrated};
use crate::calls::{CARD, OTHER, by, cards_of, http, kept_token, pairs, read_in, serving};
use crate::serve::fresh;

/// An organisation that `org create` made takes a card from its first admin, who owns it, though no policy names them, and with no `serve` started again.
///
/// Scenario: `serve` runs on a database that `migrate` brought to the tables with no organisation, and goes on serving; `org create acme` is then run with Grace's address, whose policy is the default one, which lists nobody; a laptop's token of Grace is kept through access's own store, as `org create` with no `--first-token` gives a first admin none; by it, a card is created on the board `main` of `acme`, and read.
///
/// Expected behavior:
/// - `org create` exits 0, and answers Grace's actor as the first admin;
/// - the create and the read are each answered 200;
/// - the card came through `direct`, and Grace's actor is its owner and its reporter.
#[tokio::test]
async fn an_organisation_that_a_command_made_takes_a_card_from_its_first_admin() {
    let test = fresh().await;
    migrated(&test);
    let (running, listen) = serving(&test, &[]);
    let organisation = acme();
    let org = organisation.as_str();

    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    let bound = access_infrastructure::bound(test.database().clone(), &organisation);
    let token = kept_token(&bound, org, "grace@example.com").await;
    let card = json!({ "id": CARD, "title": "Export the log", "board": "main", "tags": [] });
    let (created, answer) = http(
        listen,
        "POST",
        &cards_of(org),
        &pairs(&by(&token, Some("create-1"))),
        &card.to_string(),
    );
    let (read, view) = read_in(org, listen, &token, CARD);
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(exit, Some(0), "{made}");
    assert_eq!(created, 200, "{answer}");
    assert_eq!(read, 200, "{view}");
    let (admin, view) = (&made["result"]["admin"], &view["result"]);
    assert!(admin.is_string(), "{made}");
    assert_eq!(
        [&view["channel"], &view["owner"], &view["reporter"]],
        [&json!("direct"), admin, admin],
        "{view}"
    );
}

/// Sends, by `caller`, a create of the card `id` on the board `main` of `acme`, which its creator takes, judged by `judging`, on the grants that `access` reads in its unit.
async fn taken(
    (store, access): (&PostgresStore, &access_infrastructure::PostgresStore),
    judging: &Judging,
    caller: &Caller,
    id: &str,
) -> Result<Committed, Box<Refusal>> {
    let made =
        json!({ "id": id, "title": "Export the log", "board": "main", "tags": [], "take": true });
    let command: Command =
        serde_json::from_value(json!({ "command": "create", "args": made })).unwrap();
    let sender = Sender {
        organisation: &acme(),
        caller,
    };
    let sent = Sent {
        card: &Addressed::Id(id.parse().unwrap()),
        command: &command,
        key: &format!("create-{id}").parse().unwrap(),
        expect: None,
    };
    commit(store, access, judging, &sender, &sent).await
}

/// A first admin whose grant is revoked after the policy of their command was read, and before its unit, creates no card that they take: the unit reads the grants that are left, on the stores of the program, and no policy lists them.
///
/// Scenario: on a database that `migrate` brought to the tables with no organisation, `org create acme` is run with Grace's address, whose policy is the default one, which lists nobody; the policy in force is read, which holds her as an owner by her grant; she creates a card and takes it; her grant is revoked; then, judged by the policy as it was read, she creates another and takes it.
///
/// Expected behavior:
/// - the first create commits;
/// - the second is refused `not_permitted`, for want of `card.take`, and no card is made.
#[tokio::test]
async fn a_first_admin_whose_grant_is_revoked_creates_no_card() {
    let test = fresh().await;
    migrated(&test);
    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    let organisation = acme();
    let bound = access_infrastructure::bound(test.database().clone(), &organisation);
    let access = access_infrastructure::PostgresStore::new(bound.clone());
    let store = PostgresStore::new(bound);
    let admin: ActorId = serde_json::from_value(made["result"]["admin"].clone()).unwrap();
    let caller = Caller::Person {
        actor: admin,
        role: Role::Owner,
        surface: Surface::Page,
    };
    let judging = judging(&store, &access, Doing::Sending).await.unwrap();
    let stores = (&store, &access);

    let first = taken(stores, &judging, &caller, CARD).await;
    let unit = store.begin().await.unwrap();
    let (unit, grants) = access.grants(unit, admin).await.unwrap();
    let revoked = revoke(
        &access,
        unit,
        &caller,
        &organisation,
        grants[0].grant,
        &Place::Organisation,
    )
    .await
    .unwrap();
    let (unit, _) = revoked.unwrap();
    store.finish(unit).await.unwrap();
    let second = taken(stores, &judging, &caller, OTHER).await;
    let other: CardId = OTHER.parse().unwrap();
    let read = read_card(&store, other).await.unwrap();
    test.remove().await.unwrap();

    assert_eq!(exit, Some(0), "{made}");
    assert!(first.is_ok(), "{first:?}");
    let refused = json!(second.unwrap_err());
    assert_eq!(refused["code"], "not_permitted", "{refused}");
    assert_eq!(refused["details"]["permission"], "card.take", "{refused}");
    assert!(read.is_none(), "{read:?}");
}
