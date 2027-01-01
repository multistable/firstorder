// SPDX-License-Identifier: Apache-2.0
//! The commands that change the card itself, of the built program, against a served program: what each does to the card, and what of it an edit back and a reopen do not put back.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::served;
use crate::policy::folder;
use crate::serve::fresh;

/// Each command that changes the card itself acts on a served card as its sentence says, and an edit back and a reopen do not put the card back whole.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that lists an owner and no engineer, and with its first admin's first token; `card create` makes a card; `card edit` gives it a title, a type and a priority, and then its first title and priority again; `card take` takes it and `card hand-back` gives it back; `card assign` names as its engineer somebody whom the organisation does not have, and then the caller as its owner, which they are; `card close` closes it as answered, and `card reopen` opens it again. `card show` reads the card after each step that writes.
///
/// Expected behavior:
/// - the edit writes the three fields, and the second edit leaves the type;
/// - the card taken is held by the caller, and the card handed back by the program;
/// - the engineer is refused `not_an_engineer` and the owner `duplicate`, each with exit 4, so that each flag reaches its own command;
/// - the card closed from intake is done, closed as an answer, and the card reopened stands open in working, and not in intake.
#[tokio::test]
async fn each_command_to_the_card_itself_changes_a_served_card() {
    let test = fresh().await;
    let policy = folder("commands itself", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands itself", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let (_, created) = commanded(&server, &create);
    let card = created["args"]["card"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card.as_str()], more].concat();
        commanded(&server, &line)
    };
    let changed = |command: &str, more: &[&str]| {
        let (exit, said) = sent(command, more);
        (exit, said, sent("show", &[]).1["result"].clone())
    };

    let made = sent("show", &[]).1["result"].clone();
    let caller = made["reporter"].as_str().unwrap_or_default().to_owned();
    let every = ["--title", "Read", "--type", "bug", "--priority", "1"];
    let edited = changed("edit", &every);
    let edited_back = changed("edit", &["--title", "Export", "--priority", "0"]);
    let taken = changed("take", &[]);
    let handed_back = changed("hand-back", &[]);
    let engineer = sent("assign", &["--engineer", &card]);
    let owner = sent("assign", &["--owner", &caller]);
    let closed = changed("close", &["--how", "answer", "--words", "Read the page."]);
    let reopened = changed("reopen", &["--reason", "The page is gone."]);
    drop(server);
    test.remove().await.unwrap();

    for (exit, said, _) in [
        &edited,
        &edited_back,
        &taken,
        &handed_back,
        &closed,
        &reopened,
    ] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let fields = |view: &Value| json!([view["title"], view["type"], view["priority"]]);
    assert_eq!(fields(&made), json!(["Export", null, 0]), "{made}");
    assert_eq!(fields(&edited.2), json!(["Read", "bug", 1]));
    assert_eq!(fields(&edited_back.2), json!(["Export", "bug", 0]));
    let held = json!({"who": "person", "actor": caller});
    assert_eq!(taken.2["holder"], held);
    assert_eq!(handed_back.2["holder"], json!({"who": "program"}));
    let refused = |(exit, said): &(Option<i32>, Value)| (*exit, said["error"]["code"].clone());
    assert_eq!(refused(&engineer), (Some(4), json!("not_an_engineer")));
    assert_eq!(refused(&owner), (Some(4), json!("duplicate")));
    let stands = |view: &Value| json!([view["role"], view["closed"]["how"]]);
    assert_eq!(stands(&made), json!(["intake", null]));
    assert_eq!(stands(&closed.2), json!(["done", "answer"]));
    assert_eq!(stands(&reopened.2), json!(["working", null]));
}
