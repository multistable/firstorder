// SPDX-License-Identifier: Apache-2.0
//! Which policy judges a command whose body comes later than its head: asked of the built program, which is sent the head alone, and the body once it has asked for it and another policy was kept.

use serde_json::{Value, json};

use crate::calls::{ASKED_FOR, CARD, Headed, by, cards_of, feed_of, pairs, parsed, served};
use crate::organisations::policy_kept;
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// A command is judged by the policy that the store holds once its body has come, and not by the one that it held as its head came, so that a caller who holds the body back is judged by nothing that has passed meanwhile: a create, and a command on a card.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token and a policy whose board `ops` has the prefix `OPS`; the head of a create of the card 1 on `ops` is sent, which says that its body waits to be asked for, and once the program has asked for it, a policy whose board has the prefix `OPX` is kept, and only then is the body sent; the same is done of a comment on the card, with a policy whose board has the prefix `OPY`; last, the card's lines are read from the feed.
///
/// Expected behavior:
/// - each is answered 200, once the program asked for its body: neither is `busy`, as a command is that was judged by a policy which another followed;
/// - each wrote one line, which carries the number of the policy that was kept before its body came.
#[tokio::test]
async fn a_command_is_judged_by_the_policy_in_force_once_its_body_has_come() {
    let test = fresh().await;
    let first = folder("judged OPS", "OPS", "grace@example.com");
    let server = served(&test, &first, "judged", &[]);
    let cards = cards_of(LOCAL);
    let create = json!({ "id": CARD, "title": "Export the log", "board": "ops", "tags": [] });
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    let commands = [
        (cards.clone(), create, "OPX"),
        (format!("{cards}/{CARD}/comment"), comment, "OPY"),
    ];

    let (mut answers, mut kept) = (Vec::new(), Vec::new());
    for (path, args, prefix) in commands {
        let (signed, body) = (by(&server.token, Some(prefix)), args.to_string());
        let length = format!("Content-Length: {}", body.len());
        let headed = Headed::sent(server.listen, ("POST", &path), &pairs(&signed), &length);
        let policy = folder(&format!("judged {prefix}"), prefix, "grace@example.com");
        kept.push(json!(policy_kept(&test, &policy).await));
        answers.push(headed.answered(&body));
    }
    let query = format!("?card={CARD}");
    let (_, lines) = feed_of(LOCAL, server.listen, &server.token, &query);
    drop(server);
    test.remove().await.unwrap();

    for answer in &answers {
        let asked = answer.strip_prefix(ASKED_FOR);
        let (status, answer) = parsed(asked.unwrap_or_else(|| panic!("{answer}")));
        assert_eq!(status, 200, "{answer}");
    }
    let items = lines.as_array().unwrap().iter();
    let judged = items.filter_map(|line| line.get("item"));
    let judged: Vec<Value> = judged.map(|item| item["policy"].clone()).collect();
    assert_eq!(judged, kept, "{lines}");
}
