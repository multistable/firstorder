// SPDX-License-Identifier: Apache-2.0
//! `card show`: what it prints of a card's view as it stands, and what it adds where it is asked in full. What a turn is shown is held beside this, in `turns.rs`.

use serde_json::{Map, Value, json};
use wire::Sample;
use wire::board::CardView;

use super::{answered, answering, recording};

/// `card show` prints a card with the people whom it names and without what its reader may do on it, which `--detail full` adds.
///
/// The plain form has no `may`, since its permissions are words that a newcomer has not met, and whoever reads the line learns what may be done next from what it offers and from a refusal. A page needs `may`, to draw each act as on or off before anybody tries it, and what a page reads a command reads too, where it is asked.
///
/// Scenario: `card show ABC-1`, and then the same with `--detail full`, run against a server that answers each with a sample of a card's view that says both whom it names and what its reader may do, with a field `newer` that a newer server wrote.
///
/// Expected behavior:
/// - each makes the one call, for the card, and exits 0;
/// - in full, the card is printed as the server wrote it, `may`, `people` and `newer` with it, and `detail` is among the arguments;
/// - else, it is the same but for `may`, each other field in its place, and the same lines are offered next.
#[test]
fn card_show_says_what_its_reader_may_do_only_where_it_is_asked_in_full() {
    let mut view = json!(CardView::samples().remove(0));
    view["newer"] = json!({"what": "a field of a newer server"});
    assert!(
        view["may"].is_object() && view["people"].is_array(),
        "{view}"
    );
    let server = recording(vec![Ok(answering(&view)), Ok(answering(&view))]);

    let (exit, plain) = answered("card show ABC-1", &server);
    let (full_exit, full) = answered("card show ABC-1 --detail full", &server);

    assert_eq!(server.calls(), vec![json!({"read": "ABC-1"}); 2]);
    assert_eq!((exit, full_exit), (0, 0));
    assert_eq!(full["result"].to_string(), view.to_string());
    assert_eq!(full["args"], json!({"card": "ABC-1", "detail": "full"}));
    let but_may: Map<String, Value> = view
        .as_object()
        .unwrap()
        .iter()
        .filter(|(name, _)| *name != "may")
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    assert_eq!(plain["result"].to_string(), json!(but_may).to_string());
    assert_eq!(plain["args"], json!({"card": "ABC-1"}));
    assert_eq!(plain["next_actions"], full["next_actions"]);
}
