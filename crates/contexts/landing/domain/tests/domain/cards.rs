// SPDX-License-Identifier: Apache-2.0
//! Law 11: the cards that a pull is for, which the card lines of its text name.

use firstorder_landing_domain::cards;
use wire::board::CardKey;

/// Returns the card whose key is `text`.
fn key(text: &str) -> CardKey {
    text.parse().unwrap()
}

/// A pull is for the cards that its card lines name, wherever they stand in its text, in the order written, each once: a card line holds `Card:`, then a card's key, and nothing else but white space, and a line that holds anything else names no card. White space is Unicode's, and a line ends at a line feed, with or without a carriage return.
///
/// Scenario: a pull's text, whose lines end in a carriage return and a line feed, opens with words and an empty line, then holds card lines for `FO-12`, for `OPS-3` with white space before, between and after, for `FO-7` with none after the colon, and for `FO-12` again; then lines that hold `card:` in small letters, a key in small letters, two keys, words before `Card:`, a quote's mark before it, `Cards:`, a number of 0, no key at all, and a key before `Card:`. Then a text whose lines end in a line feed alone, which holds a card line for `FO-21`, words, an empty line, a card line for `FO-22` within no-break spaces, words, a card line for `OPS-23`, and `Card: FO-12.` with a full stop; then two card lines parted by a carriage return alone, two parted by U+2028, the line separator, and two parted by U+0085, the next line; then a card line for `FO-34` inside a fenced block of code. Then a text with words alone, and the empty text.
///
/// Expected behavior:
/// - the first pull is for `FO-12`, `OPS-3` and `FO-7`, in that order, and for `FO-12` once;
/// - no other line names a card;
/// - the second pull is for `FO-21`, `FO-22`, `OPS-23` and `FO-34`: a card line after words or after an empty line names its card, as one within no-break spaces does, and one with a full stop after the key names none; a carriage return alone, U+2028 and U+0085 end no line, so each of those three lines holds two keys and names no card; and a card line inside a fence names its card, as one anywhere does;
/// - the text of words alone and the empty text name none.
#[test]
fn a_pull_is_for_the_cards_that_its_card_lines_name() {
    let text = [
        "Mends the reminder.",
        "",
        "Card: FO-12",
        " \tCard:  OPS-3 \t",
        "Card:FO-7",
        "Card: FO-12",
        "card: FO-1",
        "Card: fo-2",
        "Card: FO-4 FO-5",
        "See Card: FO-6",
        "> Card: FO-8",
        "Cards: FO-9",
        "Card: FO-0",
        "Card:",
        "FO-10 Card:",
    ]
    .join("\r\n");

    assert_eq!(cards(&text), [key("FO-12"), key("OPS-3"), key("FO-7")]);
    let lines = [
        "Card: FO-21",
        "Mends the reminder.",
        "",
        "Card:\u{a0}FO-22\u{a0}",
        "And the notice.",
        "Card: OPS-23",
        "Card: FO-12.",
        "Card: FO-30\rCard: FO-31",
        "Card: FO-32\u{2028}Card: FO-33",
        "Card: FO-35\u{85}Card: FO-36",
        "```",
        "Card: FO-34",
        "```",
    ]
    .join("\n");
    assert_eq!(
        cards(&lines),
        [key("FO-21"), key("FO-22"), key("OPS-23"), key("FO-34")]
    );
    assert_eq!(cards("Mends the reminder.\nNo card here."), []);
    assert_eq!(cards(""), []);
}
