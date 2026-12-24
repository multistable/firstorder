// SPDX-License-Identifier: Apache-2.0
//! A key, which a bound database splices into the statement that sets it.

use firstorder_pg::{Key, NoKey};

/// A key is a lower-case letter, then lower-case letters, digits and hyphens, 63 characters at most, so that no text spliced as one can end the statement that sets it or say anything else.
///
/// Scenario: a key is read from one letter, from `acme`, from `a-1`, and from 63 characters; then from 64 characters, the empty text, a digit, a hyphen or a capital first, and texts that hold a capital after the first letter, a quote, a backslash, a line feed, a NUL, a space, an underscore, a dot, a semicolon or a letter of another script.
///
/// Expected behavior:
/// - each of the first four is read, and written back as it came;
/// - each other text is refused.
#[test]
fn a_key_is_a_letter_then_letters_digits_or_hyphens_and_63_characters_at_most() {
    let longest = format!("a{}", "b".repeat(62));
    let past = format!("a{}", "b".repeat(63));

    for text in ["a", "acme", "a-1", longest.as_str()] {
        let key = Key::read(text).unwrap();

        assert_eq!(key.as_str(), text);
        assert_eq!(key.to_string(), text);
    }
    for text in [
        past.as_str(),
        "",
        "1acme",
        "-acme",
        "Acme",
        "aCme",
        "ac'me",
        "acme'; RESET ALL; --",
        "ac\\me",
        "acme\n",
        "ac\0me",
        "ac me",
        "ac_me",
        "ac.me",
        "acme;",
        "acm\u{e9}",
    ] {
        assert_eq!(Key::read(text), Err(NoKey), "{text:?}");
    }
}
