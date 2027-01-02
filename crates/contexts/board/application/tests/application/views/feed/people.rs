// SPDX-License-Identifier: Apache-2.0
//! Whom a page of the feed names: whoever acted in a line that it shows and has a name, and nobody of a line that it passed over.

use board_ports::Line;
use board_ports::suite::created_on;
use firstorder_board_application::Store;
use serde_json::{Value, json};
use wire::access::{At, Role};
use wire::board::{ActorId, Via};
use wire::log::Event;

use super::{BOARDS, ENGINEER, OTHER, REPORTER, WRITER, listing, note, on_page, read, told, words};
use crate::given::{Granted, board, card, kept};

/// Whoever acts in a line here and has no name, as an automation has none.
const NAMELESS: ActorId = ActorId::numbered(0xa7);

/// Writes `event` on the card numbered `n`, as `actor` does it.
async fn acts(store: &impl Store, actor: ActorId, n: u8, event: Event) {
    let line = Line {
        card: Some(card(n)),
        event,
        actor,
        via: Via::Page,
        policy: listing(&[]).policy,
        cause: None,
    };
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(n)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (unit, _) = store.append(unit, &[line]).await.unwrap();
    store.finish(unit).await.unwrap();
}

/// Returns whom the end of `page` names, where it names anybody.
fn named(page: &[Value]) -> Option<&Value> {
    page.last().unwrap()["end"].get("people")
}

/// A page names whoever acted in a line that it shows and has a name, each once, and nobody else: nobody who acted only in a line that was passed over for its reader, and nobody to whom the policy gives no name.
///
/// Scenario: a writer creates the card 1 on `main` and the card 2 on `other`; the cards' reporter writes a private comment on the card 1 and somebody without a name a note; and an engineer writes a note on the card 2. The policy names the writer, the reporter, the engineer and somebody who did nothing. The feed is read by a viewer of `main` alone, who reads no private word, and by an engineer of every board; and the viewer asks for the card 2 alone.
///
/// Expected behavior:
/// - the viewer is shown the three lines of the card 1, the comment's without its words, and is named the reporter and the writer, in the order of their ids, and not the engineer, nor whoever has no name;
/// - the engineer of every board is shown the five lines, and is named the engineer too;
/// - of the card 2 the viewer is shown no line, and the page's end names nobody and holds no `people`.
#[tokio::test]
async fn a_page_names_whoever_acted_in_a_line_that_it_shows_and_nobody_of_one_passed_over() {
    let empty = kept(&BOARDS).await;
    let store = empty.store();
    created_on(&store, &board("main"), card(1), 1, &[]).await;
    created_on(&store, &board("other"), card(2), 1, &[]).await;
    acts(&store, REPORTER, 1, words().remove(1)).await;
    acts(&store, NAMELESS, 1, note("noted")).await;
    acts(&store, ENGINEER, 2, note("elsewhere")).await;
    let mut judging = listing(&[WRITER]);
    judging.names = [
        (WRITER, "Wanda"),
        (REPORTER, "Rita"),
        (ENGINEER, "Enzo"),
        (OTHER, "Olga"),
    ]
    .map(|(actor, name)| (actor, name.to_owned()))
    .into();
    let granted = Granted::default();
    granted.give(OTHER, "viewer", At::Board(board("main")));
    let by = (&granted, &judging);
    let viewer = on_page(OTHER, Role::Guest);
    let engineer = on_page(WRITER, Role::Engineer);

    let some = read(&store, by, &viewer, None, None).await.unwrap();
    let every = read(&store, by, &engineer, None, None).await.unwrap();
    let hidden = read(&store, by, &viewer, None, Some(card(2)))
        .await
        .unwrap();
    empty.remove().await.unwrap();

    let [rita, enzo, wanda] = [(REPORTER, "Rita"), (ENGINEER, "Enzo"), (WRITER, "Wanda")]
        .map(|(actor, name)| json!({"actor": actor, "name": name}));
    assert_eq!(told(&some), (vec![1, 3, 4], "closed"));
    assert_eq!(some[1]["item"].get("payload"), None);
    assert_eq!(named(&some), Some(&json!([rita, wanda])));
    assert_eq!(told(&every), (vec![1, 2, 3, 4, 5], "closed"));
    assert_eq!(named(&every), Some(&json!([rita, enzo, wanda])));
    assert_eq!((told(&hidden), named(&hidden)), ((vec![], "closed"), None));
}
