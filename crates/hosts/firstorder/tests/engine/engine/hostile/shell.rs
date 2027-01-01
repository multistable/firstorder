// SPDX-License-Identifier: Apache-2.0
//! Hostile case 2, for a card's title: one that holds the characters that a shell reads as its own. The program keeps it as it was sent, and tells it so. A branch's name is no turn's to give yet, since no turn has a branch.

use serde_json::json;
use wire::board::{CardEdited, CardId};
use wire::log::Event;

use super::super::turn_endpoints::{claimed, token_of};

/// A title of the characters that a shell reads as its own: commands that it would run, a list, a pipe, a file to write, a variable, a glob, both quotes, a backslash and a comment.
const TITLE: &str =
    r#"Fix $(touch owned) `touch owned`; touch owned && touch owned | tee > owned $HOME * ' " \ #"#;

/// A title of a shell's own characters that a turn gives a card is kept as the turn sent it, and one that a person gives reaches a turn as they wrote it: nothing between them reads it as anything but words.
///
/// Scenario: a pool claims the attempt of a card's build. The turn splits its card into one piece, whose title holds a shell's own characters; a person gives the turn's card the same title; and the turn reads its card.
///
/// Expected behavior:
/// - the split is taken, and the piece's title is the one that was sent, character for character;
/// - the turn is told its card's title as the person wrote it, with no mark that it hides anything.
#[tokio::test]
async fn a_title_of_a_shells_own_characters_is_kept_and_told_as_it_was_written() {
    let (mut program, _, card, claim) = claimed().await;
    let piece = CardId::numbered(90);
    let args = json!({ "pieces": [{ "card": piece, "title": TITLE }] });
    let edited = CardEdited {
        title: Some(TITLE.to_owned()),
        body: None,
        r#type: None,
        priority: None,
    };

    // The card is past its gate once the engine took the claim, so that it may be split.
    program.takes(card).await;
    let split = vec![("split", "split-1".to_owned(), args)];
    let sent = program.sends(&claim, &token_of(&claim), split).await;
    program.writes(Event::CardEdited(edited), card).await;
    let (status, answer) = program.reads(&claim).await;
    let kept = program.both.read(piece).await.title;
    program.both.remove().await;

    assert_eq!(sent[0].0, 200, "{sent:?}");
    assert_eq!(kept, TITLE);
    let told = &answer["result"]["card"];
    assert_eq!((status, &told["title"]), (200, &json!(TITLE)));
    assert_eq!(told.get("title_hides"), None, "{told}");
}
