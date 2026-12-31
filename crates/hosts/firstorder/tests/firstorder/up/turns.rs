// SPDX-License-Identifier: Apache-2.0
//! An endpoint of a turn host, as `up` serves it. `up` signs by a key that it draws as it starts and keeps nowhere, so a test that asks it by a token has the program sign one first, by a claim.

use serde_json::json;

use super::credentials::held;
use super::{Folder, empty};
use crate::calls::attempts::{FAR, claimed, order, signed};
use crate::calls::{CARD, by, create, http, pairs};
use crate::endpoints::runners::{pool, token};
use crate::launched::offered;
use crate::serve::{LOCAL, VARIABLE, local, started};

/// The token that a claim of `up`'s hands opens the read of its attempt's card there, though no line names a key to `up`; and a token of the same attempt that another key signed opens nothing.
///
/// Scenario: `ada` runs `up`, which runs both parts, on an empty test database. A pool `main` and its live token are kept there by hand, and an attempt is offered to that pool, for the lease of the engine that runs there. A runner registers and claims the attempt over HTTP, and `ada` creates the card that it is of. The card is then asked for by the claim's token, and by a token of the attempt that the key of the tests' fronts signed.
///
/// Expected behavior:
/// - the first is 200, with the card that the claim's work order names, by its title;
/// - the second is 401 `not_signed_in`.
#[tokio::test]
async fn the_token_of_a_claim_of_ups_opens_the_read_of_its_card_there() {
    let test = empty().await;
    let folder = Folder::repository("claimed");
    let mut command = folder.up("ada");
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let bound = local(&test);
    pool(&bound, "main").await;
    let pools = token(&bound, LOCAL, "main", 1).await;
    offered(&test, &order(LOCAL)).await;

    let claim = claimed(listen, LOCAL, &pools);
    let ada = held(&folder).first.token;
    let created = create(listen, &ada, "create-1", CARD, "main", "Export the log");
    let own = claim["attempt_token"].as_str().unwrap();
    let path = format!("/v1/orgs/{LOCAL}/turns/{CARD}/1/card");
    let read = |token: &str| http(listen, "GET", &path, &pairs(&by(token, None)), "");
    let (answered, refused) = (read(own), read(&signed(LOCAL, CARD, FAR)));
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(created.0, 200, "{created:?}");
    assert_eq!(claim["work_order"]["card"], CARD, "{claim}");
    let (status, answer) = answered;
    let told = &answer["result"]["card"];
    assert_eq!((status, &answer["command"]), (200, &json!("card")));
    let named = (&told["id"], &told["title"]);
    assert_eq!(named, (&json!(CARD), &json!("Export the log")), "{answer}");
    assert_eq!(refused.0, 401, "{refused:?}");
    assert_eq!(refused.1["error"]["code"], "not_signed_in", "{refused:?}");
}
