// SPDX-License-Identifier: Apache-2.0
//! The endpoints of a turn host, as `up` serves them. `up` signs by a key that it draws as it starts and keeps nowhere, so a test that asks it by a token has the program sign one first, by a claim.

use std::fs;
use std::net::SocketAddr;

use pg::TestDatabase;
use serde_json::{Value, json};
use wire::AttemptText;
use wire::flow::SignedOrder;

use super::credentials::held;
use super::{Folder, empty};
use crate::calls::attempts::{FAR, claimed, order, signed};
use crate::calls::{CARD, by, create, http, pairs};
use crate::endpoints::runners::{pool, token};
use crate::launched::offered;
use crate::running::{Running, ended, program};
use crate::serve::{LOCAL, VARIABLE, local, started};

/// Runs `up` by `ada` in `folder` on an empty test database, keeps a pool `main` and its live token there by hand, offers an attempt to that pool for the lease of the engine that runs there, has a runner register and claim it over HTTP, and creates the card that it is of as `ada`. Returns the database, the program and where it listens, the claim and `ada`'s token.
async fn working(folder: &Folder) -> (TestDatabase, Running, SocketAddr, Value, String) {
    let test = empty().await;
    let mut command = folder.up("ada");
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let bound = local(&test);
    pool(&bound, "main").await;
    let pools = token(&bound, LOCAL, "main", 1).await;
    offered(&test, &order(LOCAL)).await;

    let claim = claimed(listen, LOCAL, &pools);
    let ada = held(folder).first.token;
    let created = create(listen, &ada, "create-1", CARD, "main", "Export the log");
    assert_eq!(created.0, 200, "{created:?}");
    (test, running, listen, claim, ada)
}

/// The token that a claim of `up`'s hands opens the read of its attempt's card there, though no line names a key to `up`; and a token of the same attempt that another key signed opens nothing.
///
/// Scenario: `ada` runs `up`, which runs both parts, on an empty test database. A pool `main` and its live token are kept there by hand, and an attempt is offered to that pool, for the lease of the engine that runs there. A runner registers and claims the attempt over HTTP, and `ada` creates the card that it is of. The card is then asked for by the claim's token, and by a token of the attempt that the key of the tests' fronts signed.
///
/// Expected behavior:
/// - the first is 200, with the card that the claim's work order names, by its title;
/// - the second is 401 `not_signed_in`.
#[tokio::test]
async fn the_token_of_a_claim_of_ups_opens_the_read_of_its_card_there() {
    let folder = Folder::repository("claimed");
    let (test, running, listen, claim, _) = working(&folder).await;

    let own = claim["attempt_token"].as_str().unwrap();
    let path = format!("/v1/orgs/{LOCAL}/turns/{CARD}/1/card");
    let read = |token: &str| http(listen, "GET", &path, &pairs(&by(token, None)), "");
    let (answered, refused) = (read(own), read(&signed(LOCAL, CARD, FAR)));
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(claim["work_order"]["card"], CARD, "{claim}");
    let (status, answer) = answered;
    let told = &answer["result"]["card"];
    assert_eq!((status, &answer["command"]), (200, &json!("card")));
    let named = (&told["id"], &told["title"]);
    assert_eq!(named, (&json!(CARD), &json!("Export the log")), "{answer}");
    assert_eq!(refused.0, 401, "{refused:?}");
    assert_eq!(refused.1["error"]["code"], "not_signed_in", "{refused:?}");
}

/// The two keys that `up` draws are two: the one that its engine signs a work order by is not the one that its front signs the attempt's token by, so that neither part is believed for the other.
///
/// Scenario: `ada` runs `up` on an empty test database. A pool `main` and its live token are kept there by hand, and she creates a card, for which the engine that runs there offers a turn by itself. A runner registers and claims it over HTTP.
///
/// Expected behavior:
/// - the claim is of that card, its order is signed, and its token reads as an attempt's;
/// - the key that the signed order names is not the one that the token names.
#[tokio::test]
async fn up_signs_a_work_order_and_an_attempts_token_by_two_keys() {
    let (test, folder) = (empty().await, Folder::repository("two-keys"));
    let mut command = folder.up("ada");
    test.hand_to(&mut command, VARIABLE);
    let (running, listen) = started(&mut command);
    let bound = local(&test);
    pool(&bound, "main").await;
    let pools = token(&bound, LOCAL, "main", 1).await;
    let ada = held(&folder).first.token;
    let created = create(listen, &ada, "create-1", CARD, "main", "Export the log");
    assert_eq!(created.0, 200, "{created:?}");

    let claim = claimed(listen, LOCAL, &pools);
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(claim["card"], CARD, "{claim}");
    let (order, _) = serde_json::from_value::<SignedOrder>(claim["signed_order"].clone())
        .unwrap()
        .signed_by()
        .unwrap();
    let (token, _) = AttemptText::read(claim["attempt_token"].as_str().unwrap()).unwrap();
    assert_ne!(order, token.key);
}

/// A turn runs the card commands of the program's, and the board writes what they change as the turn's: the whole way, from the line to the card, by the token that a claim handed. It reads its own card by `card show`, as a person does. A line that names another card is refused.
///
/// Scenario: `ada` runs `up`, a runner claims an attempt there, and `ada` creates the card that it is of. `card comment` and then `card show` run on that card, and on another, with the address of `up` in `FIRSTORDER_URL` and the claim's token in the file that `FIRSTORDER_TOKEN_FILE` names; and `card show` runs on the first as `ada`.
///
/// Expected behavior:
/// - the first comment is taken, and stands on the card, come through the door of a turn, by an actor who is not `ada`, who created the card;
/// - the card that the turn is shown is its own, and holds that comment;
/// - each line on the other card is `no_turn`.
#[tokio::test]
async fn a_turn_comments_by_the_program_and_the_comment_is_the_turns() {
    let folder = Folder::repository("commented");
    let (test, running, listen, claim, ada) = working(&folder).await;
    let file = folder.0.join("token");
    fs::write(&file, claim["attempt_token"].as_str().unwrap()).unwrap();
    let url = format!("http://{listen}");

    let run = |words: &[&str]| {
        let mut command = program(words);
        command
            .env("FIRSTORDER_URL", &url)
            .env("FIRSTORDER_TOKEN_FILE", &file);
        ended(&mut command).1
    };
    let other = "00000000-0000-0000-0000-00000000000b";
    let own = run(&["card", "comment", CARD, "--body", "Seen"]);
    let seen = run(&["card", "show", CARD]);
    let another = [
        run(&["card", "comment", other, "--body", "Seen"]),
        run(&["card", "show", other]),
    ];
    let mut show = program(&["card", "show", CARD]);
    show.env("FIRSTORDER_URL", &url)
        .env("FIRSTORDER_TOKEN", ada);
    let (_, shown) = ended(&mut show);
    drop(running);
    test.remove().await.unwrap();

    assert_eq!(own["ok"], json!(true), "{own}");
    let card = &shown["result"];
    let comment = &card["comments"][0];
    let said = (&comment["body"], &comment["via"]);
    assert_eq!(said, (&json!("Seen"), &json!("turn")), "{shown}");
    assert!(comment["author"].is_string(), "{shown}");
    assert_ne!(comment["author"], card["reporter"], "{shown}");
    let turns = (&seen["result"]["id"], &seen["result"]["comments"]);
    assert_eq!(turns, (&json!(CARD), &card["comments"]), "{seen}");
    for another in another {
        assert_eq!(another["error"]["code"], "no_turn", "{another}");
    }
}
