// SPDX-License-Identifier: Apache-2.0
//! `card split`, of the built program, against a served program: the cards that it makes of a card past the gate, and what the board refuses of it.

use serde_json::{Value, json};

use super::served::commanded;
use crate::calls::served;
use crate::policy::folder;
use crate::serve::fresh;

/// A split by its command makes a new card of each piece of its line, under the ids that its run printed, once for one key; and the board refuses one of a card that waits for a yes, and one of a piece with an empty title.
///
/// Scenario: the program serves the organisation `local`, made on an empty test database with its first admin's first token, a laptop's; `card create` makes a card, which stands in intake; `card split` splits it into two; `card close` closes it as answered and `card reopen` opens it into working; `card split` splits it into a piece whose title is empty, then into two, twice under the key `split-1`. `card show` reads the card after them, and each card that they printed.
///
/// Expected behavior:
/// - the split in intake is refused `before_acceptance`, exit 4, and offers `card show` of the card first; the one with the empty title is refused `empty_words`, exit 6;
/// - each split under the one key exits 0, with one result and the same two ids under `cards`;
/// - the card stands open in working and holds those two ids as its pieces, in the order of the line;
/// - each of the two is a card in working that grew out of the card, with its piece's title;
/// - no answer to a split holds a piece's title.
#[tokio::test]
async fn a_split_makes_a_card_of_each_piece_on_a_served_board() {
    let test = fresh().await;
    let policy = folder("commands split", "OPS", "grace@example.com");
    let server = served(&test, &policy, "commands split", &[]);
    let (_, created) = commanded(&server, &["card", "create", "Export", "--board", "fo"]);
    let card = created["args"]["card"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let sent = |command: &str, more: &[&str]| {
        let line = [&["card", command, card.as_str()], more].concat();
        commanded(&server, &line)
    };
    let two = r#"[{"title":"Read the export"},{"title":"Write the export"}]"#;
    let under_one_key = ["--pieces", two, "--key", "split-1"];

    let waiting = sent("split", &["--pieces", two]);
    let closed = sent("close", &["--how", "answer", "--words", "Read the page."]);
    let reopened = sent("reopen", &["--reason", "The page is gone."]);
    let untitled = sent("split", &["--pieces", r#"[{"title":""}]"#]);
    let split = sent("split", &under_one_key);
    let split_again = sent("split", &under_one_key);
    let shown = sent("show", &[]).1["result"].clone();
    let cards = split.1["args"]["cards"].clone();
    let pieces: Vec<Value> = cards
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(|piece| commanded(&server, &["card", "show", piece]).1["result"].clone())
        .collect();
    drop(server);
    test.remove().await.unwrap();

    for (exit, said) in [&closed, &reopened, &split, &split_again] {
        assert_eq!(*exit, Some(0), "{said}");
    }
    let show = format!("firstorder card show {card}");
    let code = |(exit, said): &(Option<i32>, Value)| (*exit, said["error"]["code"].clone());
    assert_eq!(code(&waiting), (Some(4), json!("before_acceptance")));
    assert_eq!(code(&untitled), (Some(6), json!("empty_words")));
    assert_eq!(waiting.1["next_actions"][0]["command"], show);
    assert_eq!(split.1["result"], split_again.1["result"]);
    assert_eq!(split_again.1["args"]["cards"], cards);
    assert_eq!(
        json!([shown["role"], shown["pieces"]]),
        json!(["working", cards])
    );
    let grown: Vec<Value> = pieces
        .iter()
        .map(|view| json!([view["title"], view["role"], view["from"]]))
        .collect();
    assert_eq!(
        grown,
        [
            json!(["Read the export", "working", card]),
            json!(["Write the export", "working", card]),
        ]
    );
    for (_, said) in [&waiting, &split, &split_again] {
        assert!(!said.to_string().contains("the export"), "{said}");
    }
}
