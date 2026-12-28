// SPDX-License-Identifier: Apache-2.0
//! The first admin of an organisation that a command made, while the program serves: they own the cards there, by their grant alone.

use serde_json::json;

use super::{ACME, ORG_CREATE, acme, answered, empty};
use crate::calls::{CARD, First, by, cards_of, http, kept_token, pairs, read_in, served};
use crate::serve::organisation::unowned;

/// An organisation that `org create` made takes a card from its first admin, who owns it, though no policy names them, and with no `serve` started again.
///
/// Scenario: `serve` runs on an empty database, on a policy that names no owner, and goes on serving; `org create acme` is then run with Grace's address, whose policy is the default one, which lists nobody; a laptop's token of Grace is kept through access's own store, as `org create` with no `--first-token` gives a first admin none; by it, a card is created on the board `main` of `acme`, and read.
///
/// Expected behavior:
/// - `org create` exits 0, and answers Grace's actor as the first admin;
/// - the create and the read are each answered 200;
/// - the card came through `direct`, and Grace's actor is its owner and its reporter.
#[tokio::test]
async fn an_organisation_that_a_command_made_takes_a_card_from_its_first_admin() {
    let test = empty().await;
    let policy = unowned("organisations first admin");
    let server = served(
        &test,
        &policy,
        "organisations first admin",
        First::Nothing,
        &[],
    );
    let organisation = acme();
    let org = organisation.as_str();

    let (exit, made) = answered(&test, &ACME, ORG_CREATE);
    let bound = access_infrastructure::bound(test.database().clone(), &organisation);
    let token = kept_token(&bound, org, "grace@example.com").await;
    let card = json!({ "id": CARD, "title": "Export the log", "board": "main", "tags": [] });
    let (created, answer) = http(
        server.listen,
        "POST",
        &cards_of(org),
        &pairs(&by(&token, Some("create-1"))),
        &card.to_string(),
    );
    let (read, view) = read_in(org, server.listen, &token, CARD);
    drop(server);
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
