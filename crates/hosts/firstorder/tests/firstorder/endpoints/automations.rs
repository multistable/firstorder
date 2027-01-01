// SPDX-License-Identifier: Apache-2.0
//! What an automation's live token opens over HTTP, as `serve` answers it: the endpoints that a laptop's opens but the one that makes a pool, by which it reads the organisation's settings, its tags, its boards and its repositories as they are configured and its policy whole, acts on no card and reads neither a card nor the feed. The token is one that `automation create` made, read from the file that it wrote.

use serde_json::{Value, json};

use crate::calls::{
    CARD, OTHER, by, cards_of, create, feed_of, http, pairs, place, read, served, settings_of,
    tags_of,
};
use crate::organisations::automation_made;
use crate::policy::folder;
use crate::serve::{LOCAL, fresh};

/// An automation acts on no card, and reads none, nor the feed: its token is taken where a laptop's is, and what it holds is refused by the check (of a permission) and never as no token; it reads the organisation's settings and its tags.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with a first token, and the card 1 is created on the board `fo`; `automation create` makes an automation there. By the token that it wrote the card 2 is created on `fo`, and on a board that the policy does not state; the card 1 is commented on, edited, and told that its ask was shown; a card that no one created is commented on; the card 1 and the feed are read; and then the settings, and the tag `paused`. Last, the first token reads the cards 1 and 2.
///
/// Expected behavior:
/// - the create on `fo`, the comment and the edit are 403 `not_permitted`, each naming its own permission, the step `ceiling` and no role to ask for;
/// - the create on no board of the policy's is 422 `bad_ref`, the word that an ask was shown 403 `not_yours`, and the comment on a card that is not there 404 `no_card`, as any caller's who sees every board;
/// - the read of the card 1 is 404 `no_card`, and that of the feed 403 `not_permitted`, with no line of it, and with a fix that leaves it to a person and asks for no key;
/// - the settings and the tag are read, 200;
/// - the card 1 stands at its revision 1, and there is no card 2.
#[tokio::test]
async fn an_automation_acts_on_no_card() {
    let test = fresh().await;
    let policy = folder("endpoints automations", "OPS", "grace@example.com");
    let server = served(&test, &policy, "automations", &[]);
    let (listen, laptop) = (server.listen, server.token.clone());
    create(listen, &laptop, "create-1", CARD, "fo", "Export the log");
    let token = automation_made(&test, LOCAL, &place("automations-token").join("token"));
    let send = |card: &str, command: &str, args: Value| {
        http(
            listen,
            "POST",
            &format!("{}/{card}/{command}", cards_of(LOCAL)),
            &pairs(&by(&token, Some(&format!("{command}-{card}")))),
            &args.to_string(),
        )
    };
    let comment = json!({ "comment": "00000000-0000-4000-8000-0000000000c1", "body": "Words." });
    let shown = json!({ "ask": "00000000-0000-4000-8000-0000000000a5", "where": "laptop" });

    let judged = [
        create(listen, &token, "create-2", OTHER, "fo", "By an automation"),
        send(CARD, "comment", comment.clone()),
        send(CARD, "edit", json!({ "title": "Export the whole log" })),
        feed_of(LOCAL, listen, &token, ""),
    ];
    let told_first = [
        create(listen, &token, "create-3", OTHER, "nowhere", "By one"),
        send(CARD, "confirm-shown", shown),
        send(OTHER, "comment", comment),
        read(listen, &token, CARD),
    ];
    let (settings, _) = settings_of(LOCAL, listen, &token);
    let (paused, _) = tags_of(LOCAL, listen, &token, "/paused");
    let (_, first) = read(listen, &laptop, CARD);
    let (_, second) = read(listen, &laptop, OTHER);
    drop(server);
    test.remove().await.unwrap();

    let refusals = judged.each_ref().map(|(status, answer)| {
        let details = &answer["error"]["details"];
        (
            *status,
            &answer["error"]["code"],
            &details["permission"],
            &details["step"],
            &details["ask"],
        )
    });
    let at_the_ceiling = |permission: &str| json!([permission, "ceiling", []]);
    let (code, asks) = (
        json!("not_permitted"),
        ["card.create", "card.comment", "card.edit"].map(at_the_ceiling),
    );
    for ((status, met, permission, step, ask), expected) in refusals.iter().zip(&asks) {
        assert_eq!((*status, *met), (403, &code), "{expected}");
        assert_eq!(json!([permission, step, ask]), *expected);
    }
    let [_, _, _, (feed, read)] = &judged;
    assert_eq!((*feed, &read["error"]["code"]), (403, &code), "{read}");
    assert_eq!(
        read["fix"],
        "Leave it to a person. Where the refusal has `details`, leave it to one whom the policy in force lists, in its people file, in a role that holds the `permission` that they name, as an `owner` holds each and an `engineer` most, or who holds `admin` at the organisation; once the policy lists this caller so, ask again, but where `ask` in them is empty: no role would allow it to this caller. Where the refusal has none, a person reads it themselves or by their laptop's token, and this caller never does, whatever it is granted."
    );
    assert_eq!(
        told_first.each_ref().map(|(status, answer)| (
            *status,
            answer["error"]["code"].as_str().unwrap_or_default()
        )),
        [
            (422, "bad_ref"),
            (403, "not_yours"),
            (404, "no_card"),
            (404, "no_card"),
        ]
    );
    assert_eq!([settings, paused], [200; 2]);
    assert_eq!(first["result"]["revision"], 1, "{first}");
    assert_eq!(second["error"]["code"], "no_card", "{second}");
}
