// SPDX-License-Identifier: Apache-2.0
//! The one reader of words, held to the form that it is given.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use serde_json::{Value, json};

use super::{
    Choice, Flag, Form, Given, Place, Places, Takes, Unread, Values, closest, read, reading,
};

/// A form that takes one word by place and then `--key` and `--expect`, each with its value.
const ONE_AND_TWO_NAMES: Form = Form {
    places: Places::These(&[Place::any("card")]),
    flags: &[Flag::valued("--key"), Flag::valued("--expect")],
};

/// A form that takes one or more words by place and then `--key` with its value.
const SOME_AND_ONE_NAME: Form = Form {
    places: Places::OneOrMore(Place::any("pull")),
    flags: &[Flag::valued("--key")],
};

/// A form that takes one word by place, `--yes`, which stands alone, and `--key` with its value.
const ONE_AND_ALONE: Form = Form {
    places: Places::These(&[Place::any("card")]),
    flags: &[
        Flag {
            name: "--yes",
            takes: Takes::Nothing,
        },
        Flag::valued("--key"),
    ],
};

/// The sizes of a choice of the test's own, `low` and `high`.
fn sizes() -> Vec<String> {
    vec!["low".to_owned(), "high".to_owned()]
}

/// A choice of the test's own: `low` or `high`.
const SIZE: Choice = Choice { valid: sizes };

/// A form that takes one size by place, and `--level`, whose value is a size.
const SIZED: Form = Form {
    places: Places::These(&[Place::one_of("size", SIZE)]),
    flags: &[Flag {
        name: "--level",
        takes: Takes::Value(Values::OneOf(SIZE)),
    }],
};

/// Returns the words of `line`, parted by a space.
fn words(line: &str) -> Vec<OsString> {
    line.split_whitespace().map(OsString::from).collect()
}

/// Returns why `form` does not take `line`; none where it takes it.
fn why(form: &Form, line: &[OsString]) -> Option<Unread> {
    reading(form, line).err()
}

/// Returns what a reader gives of `places`, `named` and `alone`, as a line that its form takes.
fn given<'a>(places: &[&'a str], named: &[(&'a str, &'a str)], alone: &[&'a str]) -> Given<'a> {
    Given {
        places: places.to_vec(),
        named: named.iter().copied().collect::<BTreeMap<_, _>>(),
        alone: alone.iter().copied().collect::<BTreeSet<_>>(),
    }
}

/// A line is read as its form says: its words by place, and each flag of the form once with its value, in any order.
///
/// Scenario: lines are read by a form of one word by place and the flags `--key` and `--expect`, and by a form of one or more words by place and the flag `--key`.
///
/// Expected behavior:
/// - a line of one word, and one of a word with both flags in either order, give the word and each flag's value;
/// - a flag may stand before the word by place, and is read as after it;
/// - a value may itself open with `--`, as the word after a flag that takes a value is its value;
/// - with one or more words by place, every word that is no flag or a flag's value is by place.
#[test]
fn a_line_is_read_by_place_and_then_by_name() {
    let line = words("card");
    assert_eq!(
        read(&ONE_AND_TWO_NAMES, &line),
        Some(given(&["card"], &[], &[]))
    );
    let line = words("card --expect 3 --key k");
    let both = given(&["card"], &[("--key", "k"), ("--expect", "3")], &[]);
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(both.clone()));
    let line = words("--key k card --expect 3");
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(both));
    let line = words("card --key --expect");
    let odd = given(&["card"], &[("--key", "--expect")], &[]);
    assert_eq!(read(&ONE_AND_TWO_NAMES, &line), Some(odd));
    let line = words("one two --key k");
    let some = given(&["one", "two"], &[("--key", "k")], &[]);
    assert_eq!(read(&SOME_AND_ONE_NAME, &line), Some(some));
    let line = words("one --key k two three");
    let all = given(&["one", "two", "three"], &[("--key", "k")], &[]);
    assert_eq!(read(&SOME_AND_ONE_NAME, &line), Some(all));
}

/// A line that its form does not take is read as nothing.
///
/// Scenario: lines that give too few or too many words by place, a word that opens with `--` and is none of the form's flags, a flag twice, a flag with no value, no word where one or more are taken, and a word that is no UTF-8 text, are read by the forms above.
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

/// A flag that stands alone is read with the words after it and without them, and takes none of them as its value.
///
/// Scenario: a form of one word by place, `--yes`, which stands alone, and `--key` with its value, reads `--yes` after the word, before it, before another flag, and not at all; then twice, with a word after it that it would take were it a flag with a value, and joined to a value by `=`.
///
/// Expected behavior:
/// - after the word, before it and before `--key k`, `--yes` is given alone and the word is by place; with no `--yes`, none is given alone;
/// - twice, it is refused as given twice;
/// - the word after it is by place, so that a line of two words by place is refused for its places, 2;
/// - joined to a value, it is refused as joined, standing alone, and the refusal neither writes the value nor says that it takes one.
#[test]
fn a_flag_that_stands_alone_is_read_with_and_without_words_after_it() {
    let yes = given(&["card"], &[], &["--yes"]);
    for line in ["card --yes", "--yes card"] {
        assert_eq!(
            reading(&ONE_AND_ALONE, &words(line)),
            Ok(yes.clone()),
            "{line}"
        );
    }
    let keyed = given(&["card"], &[("--key", "k")], &["--yes"]);
    assert_eq!(
        reading(&ONE_AND_ALONE, &words("card --yes --key k")),
        Ok(keyed)
    );
    assert_eq!(
        reading(&ONE_AND_ALONE, &words("card")),
        Ok(given(&["card"], &[], &[]))
    );

    let twice = why(&ONE_AND_ALONE, &words("card --yes --yes"));
    let valued = why(&ONE_AND_ALONE, &words("card --yes other"));

    let joined = why(&ONE_AND_ALONE, &words("card --yes=no"));

    assert_eq!(twice, Some(Unread::Twice("--yes")));
    assert_eq!(valued, Some(Unread::Places(2)));
    let alone = Unread::Joined {
        flag: "--yes",
        alone: true,
    };
    assert_eq!(joined, Some(alone.clone()));
    assert_eq!(
        alone.message("dev planted"),
        "This line gives `--yes` a value after `=`, and `dev planted` takes it alone."
    );
}

/// A declared choice takes each value of its set, and refuses a value outside it with the set, whether the value is a word by place or a flag's.
///
/// Scenario: a form of one size by place, `low` or `high`, and `--level`, whose value is a size, reads each size by place and as the flag's value; then `middle` by place, and `middle` as the flag's value.
///
/// Expected behavior:
/// - each size is taken, by place and as the flag's value;
/// - `middle` by place is refused as no value of `size`, with the set `low`, `high` in its order;
/// - `middle` as the flag's value is refused as no value of `--level`, with the same set.
#[test]
fn a_declared_choice_refuses_a_value_outside_its_set_with_the_set() {
    for size in ["low", "high"] {
        let line = words(&format!("{size} --level {size}"));
        let taken = given(&[size], &[("--level", size)], &[]);
        assert_eq!(reading(&SIZED, &line), Ok(taken), "{size}");
    }

    let by_place = why(&SIZED, &words("middle"));
    let by_flag = why(&SIZED, &words("low --level middle"));

    let valid = vec!["low".to_owned(), "high".to_owned()];
    let outside = |what| Unread::NotOneOf {
        what,
        valid: valid.clone(),
    };
    assert_eq!(by_place, Some(outside("size")));
    assert_eq!(by_flag, Some(outside("--level")));
}

/// Each way in which a form does not take a line is read as its own reason, with the facts that its refusal gives.
///
/// Scenario: by the form of one word by place and `--key` and `--expect`, a word that is no UTF-8 text, no word, two words, `--kye` and `--zzz`, which are no flags of the form, `--kye=secret`, `--key=secret`, `--key` twice and `--key` with no value are read; and the details of each reason, and of a value outside a choice, are asked.
///
/// Expected behavior:
/// - each is refused with its own reason: no text; 0 and 2 words by place; `--kye` with `--key` as the closest, and `--zzz` with none close; `--kye=secret` as `--kye`, named up to its `=`; `--key=secret` as `--key` joined to its value; `--key` twice; `--key` with no value;
/// - the details name the count of words by place, the flag given with the closest under `closest`, the flag joined, given twice or with no value, and for a value outside a choice the argument and the set under `valid`; a word that is no text has none, and no reason holds `secret` or the value outside the choice.
#[test]
fn each_reason_is_read_with_its_facts() {
    let read = |line: &str| why(&ONE_AND_TWO_NAMES, &words(line));
    let flag = |given: &str, closest: &[&'static str]| Unread::NoSuchFlag {
        given: given.to_owned(),
        closest: closest.to_vec(),
    };
    let not_text = why(&ONE_AND_TWO_NAMES, &[OsString::from_vec(vec![0xff, 0xfe])]);
    let reasons = [
        (not_text, Unread::NotText, json!({})),
        (read(""), Unread::Places(0), json!({"places": 0})),
        (read("card other"), Unread::Places(2), json!({"places": 2})),
        (
            read("card --kye k"),
            flag("--kye", &["--key"]),
            json!({"flag": "--kye", "closest": ["--key"]}),
        ),
        (
            read("card --zzz k"),
            flag("--zzz", &[]),
            json!({"flag": "--zzz", "closest": []}),
        ),
        (
            read("card --kye=secret"),
            flag("--kye", &["--key"]),
            json!({"flag": "--kye", "closest": ["--key"]}),
        ),
        (
            read("card --key=secret"),
            Unread::Joined {
                flag: "--key",
                alone: false,
            },
            json!({"flag": "--key"}),
        ),
        (
            read("card --key k --key j"),
            Unread::Twice("--key"),
            json!({"flag": "--key"}),
        ),
        (
            read("card --key"),
            Unread::NoValue("--key"),
            json!({"flag": "--key"}),
        ),
    ];
    for (read, reason, details) in reasons {
        assert_eq!(read, Some(reason.clone()), "{reason:?}");
        assert_eq!(Value::Object(reason.details()), details, "{reason:?}");
        let said = format!("{} {details}", reason.message("dev planted"));
        assert!(!said.contains("secret"), "{said}");
    }
    let outside = why(&SIZED, &words("middle")).unwrap();
    let details = json!({"argument": "size", "valid": ["low", "high"]});
    assert_eq!(Value::Object(outside.details()), details);
    assert!(!outside.message("dev planted").contains("middle"));
}

/// The closest guesses are those alike enough to what was given, best first, at most three, and those as alike keep their order.
///
/// Scenario: `--bord` is set against `--body` and then `--board`; `abcde` against a guess two edits away and one three edits away, the bound at 0.6 on each side; and `aaaa` against itself and three guesses one edit away.
///
/// Expected behavior:
/// - `--board`, one edit away, comes before `--body`, two edits away, though listed after it;
/// - the guess two edits from five letters, 0.6, is given, and the one three edits away, 0.4, is not;
/// - of four guesses, the three closest are given: `aaaa`, then the first two of the three as alike, in their order.
#[test]
fn the_closest_are_alike_enough_best_first_and_at_most_three() {
    let best_first = closest([("--body", "--bord"), ("--board", "--bord")]);
    let bound = closest([("abxye", "abcde"), ("axyze", "abcde")]);
    let most = closest(["aaaa", "aaab", "aaba", "abaa"].map(|guess| (guess, "aaaa")));

    assert_eq!(best_first, ["--board", "--body"]);
    assert_eq!(bound, ["abxye"]);
    assert_eq!(most, ["aaaa", "aaab", "aaba"]);
}
