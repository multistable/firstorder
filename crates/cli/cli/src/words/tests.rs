// SPDX-License-Identifier: Apache-2.0
//! The one reader of words, held to the form that it is given.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use super::{Form, Given, Places, read};

/// A form that takes one word by place and then `--key` and `--expect`, each with its value.
const ONE_AND_TWO_NAMES: Form = Form {
    places: Places::Exactly(1),
    names: &["--key", "--expect"],
};

/// A form that takes one or more words by place and then `--key` with its value.
const SOME_AND_ONE_NAME: Form = Form {
    places: Places::OneOrMore,
    names: &["--key"],
};

/// Returns the words of `line`, parted by a space.
fn words(line: &str) -> Vec<OsString> {
    line.split_whitespace().map(OsString::from).collect()
}

/// Returns what a reader gives of `places` and `named`, as a line that its form takes.
fn given<'a>(places: &[&'a str], named: &[(&'a str, &'a str)]) -> Given<'a> {
    Given {
        places: places.to_vec(),
        named: named.iter().copied().collect::<BTreeMap<_, _>>(),
    }
}

/// A line is read as its form says: its words by place first, then each name of the form once with its value, in any order.
///
/// Scenario: lines are read by a form of one word by place and the names `--key` and `--expect`, and by a form of one or more words by place and the name `--key`.
///
/// Expected behavior:
/// - a line of one word, and one of a word with both names in either order, give the word and each name's value;
/// - a value may itself open with `--`, as a name's place alone is read for a name;
/// - with one or more words by place, every word up to the first name is by place, and every word where the form has no name given.
#[test]
fn a_line_is_read_by_place_and_then_by_name() {
    let line = words("card");
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(given(&["card"], &[])));
    let line = words("card --expect 3 --key k");
    let both = given(&["card"], &[("--key", "k"), ("--expect", "3")]);
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(both));
    let line = words("card --key --expect");
    let odd = given(&["card"], &[("--key", "--expect")]);
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(odd));
    let line = words("one two --key k");
    let some = given(&["one", "two"], &[("--key", "k")]);
    assert_eq!(read(&SOME_AND_ONE_NAME, &line), Some(some));
    let line = words("one two three");
    let all = given(&["one", "two", "three"], &[]);
    assert_eq!(read(&SOME_AND_ONE_NAME, &line), Some(all));
}

/// A line that its form does not take is read as nothing.
///
/// Scenario: lines that give too few or too many words by place, a word in a name's place that is none of the form's names, a name twice, a name with no value, no word where one or more are taken, and a word that is no UTF-8 text, are read by the forms above.
///
/// Expected behavior:
/// - each is read as nothing.
#[test]
fn a_line_that_its_form_does_not_take_is_read_as_nothing() {
    let refused = [
        (ONE_AND_TWO_NAMES, words("")),
        (ONE_AND_TWO_NAMES, words("card other")),
        (ONE_AND_TWO_NAMES, words("card --title t")),
        (ONE_AND_TWO_NAMES, words("card --key k --key j")),
        (ONE_AND_TWO_NAMES, words("card --key")),
        (SOME_AND_ONE_NAME, words("--key k")),
        (Form::NOTHING, words("more")),
        (
            ONE_AND_TWO_NAMES,
            vec![OsString::from_vec(vec![0xff, 0xfe])],
        ),
    ];
    for (form, line) in &refused {
        assert_eq!(read(form, line), None, "{line:?}");
    }
}
