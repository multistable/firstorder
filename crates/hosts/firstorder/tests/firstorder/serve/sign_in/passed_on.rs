// SPDX-License-Identifier: Apache-2.0
//! Who passes an agent's held words on, over HTTP: an engineer of the card's board from a page that they signed in from, and nobody else, by whatever credential; and what whoever reads the card is told then. That a turn is refused it too is held with every other command that a turn sends, in the engine's `turn_endpoints/commands.rs`.

use serde_json::{Value, json};

use super::acts::{card, sends};
use super::browsers::{Browser, Cell};
use super::held::{COMMENT, WORDS, investigated, lists_alan, signs_alan_in, told};
use crate::calls::{CARD, automations_token, by, cards_of, http, kept_token_of, pairs};

/// The words that an engineer writes in the place of those that were held.
const CHANGED: &str = "One customer has no policy.";

/// Returns the comment `n` that passes the investigation's comment on with the words `body`, for whom it meant them.
fn pass(n: u32, body: &str) -> Value {
    let comment = format!("00000000-0000-4000-8000-0000000000d{n}");
    json!({ "comment": comment, "passes": COMMENT, "body": body })
}

/// Words of an investigation that are held are passed on by an engineer who is signed in from a browser, as their own, each time that one asks it, and by nobody else: not by a guest or a reporter at a page, though the card is their own; nor by a laptop, whoever its person is, since an agent speaks through it; nor by an automation. Whoever reads the card is told then which comment was passed on, and never what it said or that it was held.
///
/// Scenario: Grace, whom the policy of `acme` lists as an owner, and Alan, a member, are each signed in from a browser, and have a laptop's token each. Alan creates the card 1 from a page, and an investigation of it comments there for everyone. An automation and Grace's laptop pass the comment on; and so does Alan, from a page and by his laptop, as a guest, as a reporter and as an engineer, as the policy comes to list him. Grace passes it on from a page too, in the words that were held, and then Alan, a reporter again, reads the card.
///
/// Expected behavior:
/// - the automation, the guest and the reporter at a page are refused `not_permitted`, and each laptop `person_only`, the engineers' too; all 403;
/// - Alan, as an engineer at a page, and then Grace are each answered 200, that the ask is settled and no other waits;
/// - one ask waits for Grace before the first is passed on, and none after;
/// - the reporter is told Alan's comment and Grace's, each with its words and the comment that it passes on, and no more of that one than that it stands there.
#[tokio::test]
async fn an_engineer_at_a_page_passes_held_words_on_and_nobody_else_does() {
    let cell = Cell::of("passed on at a page").await;
    let (mut hers, mut his) = (Browser::default(), Browser::default());
    lists_alan(&cell, "passed on at a page", None).await;
    hers.signs_grace_in(&cell).await;
    signs_alan_in(&cell, &mut his).await;
    let bound = cell.bound();
    let her_laptop = kept_token_of(&bound, "acme", "grace@example.com", &[9; 32]).await;
    let his_laptop = kept_token_of(&bound, "acme", "alan@example.com", &[8; 32]).await;
    let automation = automations_token(cell.test.as_ref().unwrap(), "acme", 7).await;
    let one = card(CARD, "fo", &[]);
    let created = sends(&mut his, &cell, "1", &cards_of("acme"), &one);
    investigated(&cell).await;
    let path = format!("{}/{CARD}/pass", cards_of("acme"));
    let by_token = |token: &str, key: &str| {
        let shown = by(token, Some(key));
        let body = pass(1, CHANGED).to_string();
        http(cell.listen, "POST", &path, &pairs(&shown), &body)
    };

    let [_, before] = told(&cell, &mut hers);
    let mut met = vec![by_token(&automation, "a"), by_token(&her_laptop, "b")];
    for (role, keys) in [
        (None, ["c", "d"]),
        (Some("reporter"), ["e", "f"]),
        (Some("engineer"), ["g", "h"]),
    ] {
        lists_alan(&cell, "passed on at a page", role).await;
        met.push(by_token(&his_laptop, keys[0]));
        met.push(sends(&mut his, &cell, keys[1], &path, &pass(1, CHANGED)).json());
    }
    met.push(sends(&mut hers, &cell, "i", &path, &pass(2, WORDS)).json());
    let [_, after] = told(&cell, &mut hers);
    lists_alan(&cell, "passed on at a page", Some("reporter")).await;
    let [view, _] = told(&cell, &mut his);
    cell.told().await;

    assert_eq!(created.status(), 200, "{}", created.0);
    let code = |(status, answer): &(u16, Value)| (*status, answer["error"]["code"].clone());
    let (not_permitted, person_only) = (json!("not_permitted"), json!("person_only"));
    let refused = [
        &not_permitted,
        &person_only,
        &person_only,
        &not_permitted,
        &person_only,
        &not_permitted,
        &person_only,
    ];
    let codes: Vec<_> = met[..7].iter().map(code).collect();
    assert_eq!(codes, refused.map(|code| (403, code.clone())));
    let settled = "The ask to pass these words on is settled, and no other ask on the card waits. The card stays where it is until it is moved.";
    for (status, answer) in &met[7..] {
        assert_eq!(*status, 200, "{answer}");
        assert_eq!(answer["result"]["passed"], settled);
    }
    assert_eq!((&before["total"], &after["total"]), (&json!(1), &json!(0)));
    let comments = view["comments"].as_array().unwrap();
    let told: Vec<_> = comments
        .iter()
        .map(|comment| (&comment["passes"], &comment["body"]))
        .collect();
    let (passes, none) = (json!(COMMENT), Value::Null);
    assert_eq!(
        told,
        [
            (&none, &none),
            (&passes, &json!(CHANGED)),
            (&passes, &json!(WORDS)),
        ]
    );
    assert!(!view.to_string().contains("held"), "{view}");
}
