// SPDX-License-Identifier: Apache-2.0
//! The commands of the words on a card, of the built program, against a served program: what each does to the card's comments, what of it an edit back and a withdrawal do not put back, and what the board refuses of them.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::served;
use crate::policy::folder;
use crate::serve::fresh;

/// Each command of the words on a card acts on a served card as its sentence says; an edit back does not put the comment back whole, and a comment withdrawn stands on the card, its words with it, as withdrawn, and is changed no more.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a policy that lists an owner and no engineer, and with its first admin's first token; `card create` makes a card, which the first admin reports; `card comment` puts `First` on it, and then `Second`, for the reporter alone, in reply to the first; `card edit-comment` writes the first again as `Third`, and then as `First`, twice; `card withdraw-comment` takes it back, twice; `card edit-comment` writes it again; and each of the three is sent of a comment that the card does not hold. `card show` reads the card after each step that writes.
///
/// Expected behavior:
/// - the first comment stands at the revision 1, for everyone, and the reply is private, for the reporter, and answers the first, by the ids that the two runs printed;
/// - the edit writes `Third` at the comment's revision 2, and the edit back `First` at 3, not 1;
/// - the same edit again, the second withdrawal and the edit of the withdrawn comment are refused `duplicate`, exit 4;
/// - the comment withdrawn is on the card as withdrawn, with `First`, and the reply still stands;
/// - a reply to a comment that the card does not hold, its edit and its withdrawal are refused `no_comment`, and offer `card show` of the card first.
#[tokio::test]
async fn each_command_of_the_words_on_a_card_changes_a_served_card() {
    let test = fresh().await;
    let policy = folder("commands words", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands words", &[]);
    let create = ["card", "create", "Export", "--board", "fo"];
    let (_, created) = commanded(&server, &create);
    let made = |said: &Value, what: &str| {
        let id = said["args"][what].as_str();
        id.unwrap_or_default().to_owned()
    };
    let card = made(&created, "card");
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card.as_str()], more].concat();
        commanded(&server, &line)
    };
    let changed = |command: &str, more: &[&str]| {
        let (exit, said) = sent(command, more);
        (
            exit,
            said,
            sent("show", &[]).1["result"]["comments"].clone(),
        )
    };

    let commented = changed("comment", &["--body", "First"]);
    let one = made(&commented.1, "comment");
    let mine = ["--to", "reporter", "--private", "--reply-to", &one];
    let replied = changed("comment", &[&["--body", "Second"], &mine[..]].concat());
    let writing = |body| ["--comment", one.as_str(), "--body", body];
    let edited = changed("edit-comment", &writing("Third"));
    let edited_back = changed("edit-comment", &writing("First"));
    let edited_again = sent("edit-comment", &writing("First"));
    let withdrawn = changed("withdraw-comment", &["--comment", &one]);
    let withdrawn_again = sent("withdraw-comment", &["--comment", &one]);
    let edited_late = sent("edit-comment", &writing("Fourth"));
    let none = "00000000-0000-4000-8000-000000000099";
    let absent = [
        sent("comment", &["--body", "Fifth", "--reply-to", none]),
        sent("edit-comment", &["--comment", none, "--body", "Fifth"]),
        sent("withdraw-comment", &["--comment", none]),
    ];
    drop(server);
    test.remove().await.unwrap();

    for (exit, said, _) in [&commented, &replied, &edited, &edited_back, &withdrawn] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let two = made(&replied.1, "comment");
    let found = |comments: &Value, id: &str| {
        let mut comments = comments.as_array().unwrap().iter();
        comments.find(|view| view["comment"] == id).unwrap().clone()
    };
    let stands = |comments: &Value, id: &str| {
        let comment = found(comments, id);
        json!([comment["body"], comment["revision"], comment["standing"]])
    };
    assert_eq!(stands(&commented.2, &one), json!(["First", 1, "stands"]));
    let reply = found(&replied.2, &two);
    assert_eq!(
        json!([
            reply["to"],
            reply["private"],
            reply["reply_to"],
            reply["body"]
        ]),
        json!(["reporter", true, one, "Second"])
    );
    assert_eq!(stands(&edited.2, &one), json!(["Third", 2, "stands"]));
    assert_eq!(stands(&edited_back.2, &one), json!(["First", 3, "stands"]));
    assert_eq!(stands(&withdrawn.2, &one), json!(["First", 3, "withdrawn"]));
    assert_eq!(stands(&withdrawn.2, &two), json!(["Second", 1, "stands"]));
    for (exit, said) in [&edited_again, &withdrawn_again, &edited_late] {
        assert_eq!(
            (*exit, &said["error"]["code"]),
            (Some(4), &json!("duplicate")),
            "{said}"
        );
    }
    let show = format!("firstorder card show {card}");
    for (_, said) in &absent {
        assert_eq!(said["error"]["code"], "no_comment", "{said}");
        assert_eq!(said["next_actions"][0]["command"], show, "{said}");
    }
}
