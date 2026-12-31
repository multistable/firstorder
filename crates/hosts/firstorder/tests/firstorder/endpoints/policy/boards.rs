// SPDX-License-Identifier: Apache-2.0
//! The reads of the boards that an organisation's policy states, as `serve` answers them: a page of them and one, to the tokens of their own organisation alone, a laptop's and an automation's. What a member is told of a board that is closed to them is in `closed`.

use serde_json::{Value, json};

use crate::calls::{beta, boards_of, place, served};
use crate::endpoints::closed::stating;
use crate::endpoints::runners::defined;
use crate::organisations::automation_made;
use crate::serve::{LOCAL, fresh};

/// The definitions of what the reads of the boards answer, as the repository holds them.
const BOARDS: &str = include_str!("../../../../../../../contracts/boards.json");

/// Returns the id of each board that `answer`, a page of them, lists, with the name that its spec gives it.
fn named(answer: &Value) -> Vec<(&str, Option<&str>)> {
    let items = answer["result"]["items"].as_array().unwrap();
    items
        .iter()
        .map(|board| {
            (
                board["id"].as_str().unwrap(),
                board["spec"]["name"].as_str(),
            )
        })
        .collect()
}

/// The first admin of an organisation lists its boards by a laptop's live token of it, each with its name where it has one, a page at a time, and reads one as the list gives it; an automation of the organisation's is answered the same; and a token of another organisation reads none.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy that states the board `fo`, and the board `ops` under the name `Operations`; `automation create` makes an automation there, and the organisation `beta` is made with a live token of its own. `local`'s token lists the boards with no query, and then one at a time, the second page by the first's `after`; it reads `ops`, and `missing`, which no board is; the automation's lists them and reads `ops`; and `beta`'s lists the boards of `local`.
///
/// Expected behavior:
/// - the whole list is 200, and holds `fo`, which has no name of its own and whose id is in force as its name, and `ops`, named `Operations`;
/// - the first page of one holds `fo`, whose id is its `after`, and the page after that id holds `ops`;
/// - `ops` is 200, and is the object that the list gives; `missing` is 404 `no_object`, with its fix; `beta`'s is 404 `no_organisation`;
/// - the automation's two answers are the admin's, word for word;
/// - each answer is one that the contract defines for it.
#[tokio::test]
async fn an_organisations_boards_are_listed_and_read_by_its_own_tokens_alone() {
    let test = fresh().await;
    let policy = stating("boards read", "name = \"Operations\"");
    let server = served(&test, &policy, "boards", &[]);
    let (listen, token) = (server.listen, server.token.clone());
    let automation = automation_made(&test, LOCAL, &place("boards-token").join("token"));
    let theirs = beta(&test, &policy).await;

    let ours = |rest: &str| boards_of(LOCAL, listen, &token, rest);
    let (whole, first) = (ours(""), ours("?limit=1"));
    let after = first.1["result"]["after"].as_str().unwrap();
    let second = ours(&format!("?limit=1&after={after}"));
    let (ops, missing) = (ours("/ops"), ours("/missing"));
    let by_it = ["", "/ops"].map(|rest| boards_of(LOCAL, listen, &automation, rest));
    let others = boards_of(LOCAL, listen, &theirs, "");
    drop(server);
    test.remove().await.unwrap();

    for ((status, answer), expected, definition) in [
        (&whole, 200, "ListAnswered"),
        (&first, 200, "ListAnswered"),
        (&second, 200, "ListAnswered"),
        (&ops, 200, "ReadAnswered"),
        (&missing, 404, "Refused"),
        (&others, 404, "Refused"),
    ] {
        assert_eq!(*status, expected, "{answer}");
        assert!(defined(BOARDS, definition, answer), "{answer}");
    }
    let (fo, operations) = (("fo", None), ("ops", Some("Operations")));
    assert_eq!(named(&whole.1), [fo, operations]);
    let defaults = &whole.1["result"]["items"][0]["defaults"];
    assert_eq!(defaults["name"], json!({"value": "fo", "from": "binary"}));
    assert_eq!(named(&first.1), [fo]);
    assert_eq!(first.1["result"]["after"], "fo");
    assert_eq!(named(&second.1), [operations]);
    assert_eq!(ops.1["result"], whole.1["result"]["items"][1]);
    assert_eq!(by_it, [whole, ops]);
    assert_eq!(
        (&missing.1["error"]["code"], &missing.1["fix"]),
        (
            &json!("no_object"),
            &json!("Name an object that the list of its collection holds, by its id.")
        )
    );
    assert_eq!(others.1["error"]["code"], "no_organisation");
}
