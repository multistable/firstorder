// SPDX-License-Identifier: Apache-2.0
//! The canonical text and the digest of a line: against three lines that other programs wrote and digested, in `chain.txt`; in each part of the form that RFC 8785 gives a text; and against what has none.

use std::collections::BTreeSet;

use firstorder_board_domain::chain::{
    KeptLine, LineDigest, NoCanonicalText, canonical_text, digest, verify,
};

use wire::board::Spot;

use super::{changed, kept, run, spot, whole, written};
use crate::fixtures::id;

/// Returns the canonical text of `payload`, as the first example's with it in place shows it.
fn canonical(payload: &str) -> Result<String, NoCanonicalText> {
    let line = KeptLine {
        payload,
        ..kept()[0]
    };
    let text = canonical_text(&line, None)?;
    let (_, text) = text.split_once(r#""payload":"#).unwrap();
    let (text, _) = text.rsplit_once(r#","policy":1,"#).unwrap();
    Ok(text.to_owned())
}

/// Each of three lines has the canonical text and the digest that other programs than this one gave it, and the three are a chain that holds.
///
/// Scenario: an organisation's first three lines, as a store keeps them, each after the one before: a card's creation, a comment on it, and a line of a kind that this program does not know, which names no card, by an actor whose id holds letters. Their texts and digests are read from `chain.txt`, whose head says which programs made them.
///
/// Expected behavior:
/// - each line's canonical text is the one in the file, to the byte;
/// - each line's digest is the one in the file;
/// - the run holds, up to the third line's number and digest, with no line redacted.
#[test]
fn each_example_has_the_text_and_the_digest_that_other_programs_gave_it() {
    let run = run();

    for (chained, (text, digested)) in run.iter().zip(written()) {
        let prev = chained.prev.as_ref();
        assert_eq!(canonical_text(&chained.line, prev).as_deref(), Ok(text));
        assert_eq!(digest(&chained.line, prev), Ok(digested));
    }
    assert_eq!(verify(None, &run, &BTreeSet::new()), Ok(whole(&run[2], 0)));
}

/// An id is written in lower case, a card's as an actor's.
///
/// Scenario: the first example, on a card and by an actor whose ids each hold every letter of a hexadecimal digit.
///
/// Expected behavior:
/// - the canonical text names each with its letters in lower case.
#[test]
fn an_id_is_written_in_lower_case() {
    let line = KeptLine {
        spot: Some(Spot {
            card: id(0x00fe_dcba),
            ..spot(1)
        }),
        actor: id(0x00ab_cdef),
        ..kept()[0]
    };

    let text = canonical_text(&line, None).unwrap();

    assert!(
        text.contains(r#""card":"00000000-0000-0000-0000-000000fedcba""#),
        "{text}"
    );
    assert!(
        text.contains(r#""actor":"00000000-0000-0000-0000-000000abcdef""#),
        "{text}"
    );
}

/// A payload has one canonical text, however a store wrote its JSON.
///
/// Scenario: one payload, written with its names in two orders, at its top and inside a list; with spaces and newlines; and with a character as itself and as an escape.
///
/// Expected behavior:
/// - each is the one text whose names are in order, with no space, and with the character as itself.
#[test]
fn a_payload_has_one_text_however_its_json_was_written() {
    let written = [
        r#"{"a":[{"c":1,"d":2}],"b":"é"}"#,
        r#"{"b":"é","a":[{"d":2,"c":1}]}"#,
        "\n{ \"b\" : \"\\u00E9\",\n\t\"a\" : [ { \"d\" : 2, \"c\" : 1 } ] }\n",
    ];

    for payload in written {
        assert_eq!(
            canonical(payload).as_deref(),
            Ok(r#"{"a":[{"c":1,"d":2}],"b":"é"}"#),
            "{payload}"
        );
    }
}

/// Names are ordered by their UTF-16 code units, as RFC 8785 orders them, and not by their bytes.
///
/// Scenario: the object that section 3.2.3 of RFC 8785 gives as its example, whose names are a control character, a digit, and characters of one, two, three and four bytes, among them a face past U+FFFF and a letter near U+FFFF, which the two orders place each before the other.
///
/// Expected behavior:
/// - the names come in the order that the section gives, the face before the letter.
#[test]
fn names_are_ordered_by_their_utf_16_units() {
    let example = r#"{"\u20ac":"Euro Sign","\r":"Carriage Return","\ufb33":"Hebrew Letter Dalet With Dagesh","1":"One","\ud83d\ude00":"Emoji: Grinning Face","\u0080":"Control","\u00f6":"Latin Small Letter O With Diaeresis"}"#;

    assert_eq!(
        canonical(example).as_deref(),
        Ok(concat!(
            r#"{"\r":"Carriage Return","1":"One",""#,
            "\u{80}",
            r#"":"Control","ö":"Latin Small Letter O With Diaeresis","€":"Euro Sign","😀":"Emoji: Grinning Face",""#,
            "\u{fb33}",
            r#"":"Hebrew Letter Dalet With Dagesh"}"#
        ))
    );
}

/// A text is written with the escapes of RFC 8785 and no other.
///
/// Scenario: a text of every control character below a space, a quote, a backslash, a slash, the delete character and the line separator U+2028, each written as an escape.
///
/// Expected behavior:
/// - a control character that JSON has a short escape for is written with it, and each other as `\u00` and two lower-case digits;
/// - the quote and the backslash are escaped by a backslash;
/// - the slash, the delete character and the line separator are written as themselves.
#[test]
fn a_text_is_written_with_the_escapes_of_the_standard_alone() {
    let every: Vec<String> = (0..0x20).map(|code| format!("\\u{code:04X}")).collect();
    let payload = format!(r#""{}\u0022\u005C\u002F\u007F\u2028""#, every.concat());

    assert_eq!(
        canonical(&payload).as_deref(),
        Ok(concat!(
            r#""\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\b\t\n\u000b\f\r\u000e\u000f"#,
            r"\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001a\u001b\u001c\u001d\u001e\u001f",
            r#"\"\\/"#,
            "\u{7f}\u{2028}\""
        ))
    );
}

/// A payload that has no canonical text is refused, and never rounded, cut or guessed at.
///
/// Scenario: payloads that are not JSON; that hold half a surrogate pair; that hold a number with a point or an exponent, the zero `-0`, or a number one further from 0 than 2^53 − 1, or past what 64 bits hold; that write a name twice in one object, at the top, deeper down or once as an escape; and one nested 128 deep. Beside them, payloads that are next to those and have a text: the numbers at the bound, one name in two objects, a member that is null, and one nested 127 deep.
///
/// Expected behavior:
/// - each of the first has no canonical text;
/// - each of the second has itself for its text.
#[test]
fn a_payload_with_no_canonical_text_is_refused() {
    let nested = |depth| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
    let deepest = nested(127);
    let deeper = nested(128);
    let refused = [
        "",
        "{",
        "{} {}",
        "NaN",
        r#""\ud800""#,
        r#"{"a":1.5}"#,
        "1.0",
        "1e2",
        "-0",
        "9007199254740992",
        "-9007199254740992",
        "18446744073709551615",
        "18446744073709551616",
        r#"{"a":1,"a":1}"#,
        r#"[{"b":{"a":1,"a":2}}]"#,
        r#"{"a":1,"\u0061":2}"#,
        &deeper,
    ];
    let taken = [
        "0",
        "9007199254740991",
        "-9007199254740991",
        r#"{"a":{"a":1},"b":[{"a":2}]}"#,
        r#"{"a":null}"#,
        &deepest,
    ];

    for payload in refused {
        assert_eq!(canonical(payload), Err(NoCanonicalText), "{payload}");
    }
    for payload in taken {
        assert_eq!(canonical(payload).as_deref(), Ok(payload));
    }
}

/// A line's time has a canonical text up to 2^53 − 1 microseconds before or after 1970, and past that the line has no digest.
///
/// Scenario: the first example at each of the two times, and a microsecond past each.
///
/// Expected behavior:
/// - at each of the two the line has a digest;
/// - past each it has none.
#[test]
fn a_time_past_the_numbers_held_exactly_has_no_digest() {
    let at = |at_micros| {
        let line = KeptLine {
            at_micros,
            ..kept()[0]
        };
        digest(&line, None).is_ok()
    };

    assert_eq!(
        [9_007_199_254_740_991, -9_007_199_254_740_991].map(at),
        [true, true]
    );
    assert_eq!(
        [9_007_199_254_740_992, -9_007_199_254_740_992].map(at),
        [false, false]
    );
}

/// A digest covers each value of its line, and the digest of the line before.
///
/// Scenario: the second example, with each value that its digest covers changed alone; and the line as it is, after another digest than the first's, and after none.
///
/// Expected behavior:
/// - each has another digest than the line in the file, and no two have the same.
#[test]
fn a_digest_covers_each_value_of_its_line_and_the_digest_before() {
    let [first, second, third] = run();
    let mut digests: Vec<LineDigest> = changed()
        .iter()
        .map(|(_, line)| digest(line, Some(&first.digest)).unwrap())
        .collect();
    digests.push(digest(&second.line, Some(&third.digest)).unwrap());
    digests.push(digest(&second.line, None).unwrap());
    digests.push(second.digest);

    let distinct: BTreeSet<&str> = digests.iter().map(LineDigest::as_str).collect();

    assert_eq!((digests.len(), distinct.len()), (16, 16));
}

/// A digest is read from 64 lower-case hexadecimal digits and nothing else.
///
/// Scenario: a digest of each digit; the same with a digit less, with one more, with an upper-case digit, and with a letter that is no digit.
///
/// Expected behavior:
/// - the first is read, and is written as it was;
/// - no other is read.
#[test]
fn a_digest_is_read_from_64_lower_case_digits_alone() {
    let digits = "0123456789abcdef".repeat(4);
    let read = |text: &str| LineDigest::read(text).map(|digest| digest.as_str().to_owned());

    assert_eq!(read(&digits), Some(digits.clone()));
    for text in [
        digits.replacen('0', "", 1),
        format!("{digits}0"),
        digits.replacen('a', "A", 1),
        digits.replacen('f', "g", 1),
    ] {
        assert_eq!(read(&text), None, "{text}");
    }
}
