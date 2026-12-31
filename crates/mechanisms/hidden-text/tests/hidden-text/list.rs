// SPDX-License-Identifier: Apache-2.0
//! The list of the characters that hide text, held to the characters that the crate's hub names.

use firstorder_hidden_text::{hides, without};

/// The characters that hide text are those that the hub names, and no other character of Unicode is one.
///
/// Scenario: every character of Unicode is asked, alone, whether it hides text, and those that do are gathered into runs of neighbours.
///
/// Expected behavior:
/// - the runs are the Arabic letter mark; the zero-width space and non-joiner; the two direction marks; the five embeddings and overrides; the word joiner; the four isolates; the byte-order mark; the tag characters; and the supplementary variation selectors, each from its first character to its last.
#[test]
fn the_characters_that_hide_text_are_those_named_and_no_other() {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for letter in ('\0'..=char::MAX).filter(|letter| hides(letter.encode_utf8(&mut [0; 4]))) {
        let at = u32::from(letter);
        match runs.last_mut() {
            Some((_, last)) if *last + 1 == at => *last = at,
            Some(_) | None => runs.push((at, at)),
        }
    }

    assert_eq!(
        runs,
        [
            (0x061c, 0x061c),
            (0x200b, 0x200c),
            (0x200e, 0x200f),
            (0x202a, 0x202e),
            (0x2060, 0x2060),
            (0x2066, 0x2069),
            (0xfeff, 0xfeff),
            (0xe_0000, 0xe_007f),
            (0xe_0100, 0xe_01ef),
        ]
    );
}

/// A text hides something wherever in it such a character stands, and an empty text and ordinary text hide nothing.
///
/// Scenario: a tag character and a right-to-left override are each asked alone, at the beginning, in the middle and at the very end of a word; then an empty text, a word, words in Arabic and in Hebrew letters, and a family of emoji held together by joiners beside a heart with its selector.
///
/// Expected behavior:
/// - each text that holds one of the two hides something;
/// - each of the others hides nothing.
#[test]
fn a_text_hides_something_wherever_such_a_character_stands() {
    for letter in ['\u{e0041}', '\u{202e}'] {
        for text in [
            format!("{letter}"),
            format!("{letter}word"),
            format!("wo{letter}rd"),
            format!("word{letter}"),
        ] {
            assert!(hides(&text), "{text:?}");
        }
    }
    for text in [
        "",
        "word",
        "\u{645}\u{631}\u{62d}\u{628}\u{627}",
        "\u{5e9}\u{5dc}\u{5d5}\u{5dd}",
        "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467} \u{2764}\u{fe0f}",
    ] {
        assert!(!hides(text), "{text:?}");
    }
}

/// A text without its hidden text holds every other character as it stood, in its order, and nothing where it held no other.
///
/// Scenario: every character of Unicode is left out of a text that is that character alone, where it hides text; then a word that holds a tag character at its beginning, an override in its middle and a byte-order mark at its end, a tag character alone, and a family of emoji held together by joiners are each given without their hidden text.
///
/// Expected behavior:
/// - each character is left out where it hides text, and stands where it does not;
/// - the word stands alone, and nothing stands of the tag character;
/// - the family stands as it was.
#[test]
fn a_text_without_its_hidden_text_holds_every_other_character() {
    let left_otherwise = ('\0'..=char::MAX).find(|letter| {
        let alone = letter.to_string();
        without(&alone) != if hides(&alone) { "" } else { &alone }
    });

    assert_eq!(left_otherwise, None);
    for (text, left) in [
        ("\u{e0041}wo\u{202e}rd\u{feff}", "word"),
        ("\u{e0041}", ""),
        (
            "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
            "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
        ),
    ] {
        assert_eq!(without(text), left);
    }
}
