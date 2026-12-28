// SPDX-License-Identifier: Apache-2.0
//! The one reader of words, held to the form that it is given.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

use serde_json::{Value, json};

use super::{
    Choice, Chosen, Either, Flag, Form, Given, Place, Places, Unread, Values, Written, closest,
    reading,
};
use crate::testing::words;

/// A form that takes one word by place and then `--key` and `--expect`, each with its value.
const ONE_AND_TWO_NAMES: Form = Form {
    places: Places::These(&[Place::any("card")]),
    flags: &[Flag::valued("--key"), Flag::valued("--expect")],
    either: None,
};

/// A form that takes one or more words by place and then `--key` with its value.
const SOME_AND_ONE_NAME: Form = Form {
    places: Places::OneOrMore(Place::any("pull")),
    flags: &[Flag::valued("--key")],
    either: None,
};

/// A form that takes one word by place, `--yes`, which stands alone, and `--key` with its value.
const ONE_AND_ALONE: Form = Form {
    places: Places::These(&[Place::any("card")]),
    flags: &[Flag::alone("--yes"), Flag::valued("--key")],
    either: None,
};

/// A form that takes nothing by place, and `--to` and `--token`, the first of which opens the second, each with its value.
const ONE_OPENS_ANOTHER: Form = Form {
    places: Places::These(&[]),
    flags: &[Flag::valued("--to"), Flag::valued("--token")],
    either: None,
};

/// The two flags of which [`REQUIRED_AND_EITHER`] takes one.
const TARGET: Either = Either {
    name: "target",
    one: "--card",
    other: "--address",
};

/// A form that takes one word by place, `--kind`, which a line must give, and one of `--card` and `--address`, each with its value.
const REQUIRED_AND_EITHER: Form = Form {
    places: Places::These(&[Place::any("card")]),
    flags: &[
        Flag::valued("--kind").required(),
        Flag::valued("--card"),
        Flag::valued("--address"),
    ],
    either: Some(TARGET),
};

/// A word written as a number of digits, of the test's own.
const DIGITS: Written = Written {
    as_written: "digits",
    reads: |word| !word.is_empty() && word.bytes().all(|byte| byte.is_ascii_digit()),
};

/// A form that takes one or more words by place, each written as digits, and `--count`, whose value is written so too.
const WRITTEN: Form = Form {
    places: Places::OneOrMore(Place::written("number", DIGITS)),
    flags: &[Flag::written("--count", DIGITS)],
    either: None,
};

/// Returns what `form` reads of `words`; none where it does not take them.
fn read<'a>(form: &Form, words: &'a [OsString]) -> Option<Given<'a>> {
    reading(form, words).ok()
}

/// The sizes of a choice of the test's own, `low` and `high`.
fn sizes() -> Vec<String> {
    vec!["low".to_owned(), "high".to_owned()]
}

/// A choice of the test's own: `low` or `high`.
const SIZE: Choice = Choice { valid: sizes };

/// A form that takes one size by place, and `--level`, whose value is a size.
const SIZED: Form = Form {
    places: Places::These(&[Place::one_of("size", SIZE)]),
    flags: &[Flag::one_of("--level", SIZE)],
    either: None,
};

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
        "This line gives `--yes` a value in one word with it, and `dev planted` takes it alone."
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

/// A value in one word with a flag that another flag of the form opens is refused as the longer flag's, so that no part of the flag is taken for the value.
///
/// Scenario: a form that takes `--to` and `--token` reads `--token=secret`, and then `--to=secret`.
///
/// Expected behavior:
/// - the first is refused as `--token` joined to its value, and the second as `--to`.
#[test]
fn a_joined_value_is_the_longest_flags_that_opens_the_word() {
    let joined = |flag| Unread::Joined { flag, alone: false };

    let longer = why(&ONE_OPENS_ANOTHER, &words("--token=secret"));
    let shorter = why(&ONE_OPENS_ANOTHER, &words("--to=secret"));

    assert_eq!(longer, Some(joined("--token")));
    assert_eq!(shorter, Some(joined("--to")));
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

/// A flag that the form requires is read where the line gives it, and a line that leaves it out is refused naming it.
///
/// Scenario: a form that takes a card, `--kind`, which it requires, and one of `--card` and `--address` reads a line with `--kind` before the card and one without it.
///
/// Expected behavior:
/// - the first gives the card, `--kind`'s value and `--card`'s;
/// - the second is refused as missing `--kind`, with the flag under `flag`.
#[test]
fn a_required_flag_is_read_where_given_and_refused_where_left_out() {
    let given = words("--kind pull ABC-1 --card XYZ-2");
    let left_out = why(&REQUIRED_AND_EITHER, &words("ABC-1 --card XYZ-2"));

    let read = read(&REQUIRED_AND_EITHER, &given).unwrap();

    assert_eq!(read.places, ["ABC-1"]);
    assert_eq!(read.value("--kind"), Some("pull"));
    assert_eq!(read.either(TARGET), Some(Chosen::One("XYZ-2")));
    assert_eq!(left_out, Some(Unread::Missing("--kind")));
    let details = json!({"flag": "--kind"});
    assert_eq!(Value::Object(Unread::Missing("--kind").details()), details);
}

/// Of the two flags of a form's either, a line gives one: each is read as the one given, and neither and both are refused naming the two.
///
/// Scenario: the form that takes a card, `--kind` and one of `--card` and `--address` reads a line with `--address`, one with neither, and one with both.
///
/// Expected behavior:
/// - the first gives `--address`'s value as the other of the two;
/// - neither and both are each refused with their own reason, and the two flags, in the either's order, under `flags`.
#[test]
fn of_a_pair_a_line_gives_one_and_never_neither_nor_both() {
    let other = words("ABC-1 --kind pull --address example/widgets#12");
    let neither = why(&REQUIRED_AND_EITHER, &words("ABC-1 --kind pull"));
    let both = why(
        &REQUIRED_AND_EITHER,
        &words("ABC-1 --kind pull --card XYZ-2 --address example/widgets#12"),
    );

    let read = read(&REQUIRED_AND_EITHER, &other).unwrap();

    assert_eq!(
        read.either(TARGET),
        Some(Chosen::Other("example/widgets#12"))
    );
    assert_eq!(neither, Some(Unread::Neither(TARGET)));
    assert_eq!(both, Some(Unread::Both(TARGET)));
    let details = json!({"flags": ["--card", "--address"]});
    for reason in [Unread::Neither(TARGET), Unread::Both(TARGET)] {
        assert_eq!(Value::Object(reason.details()), details, "{reason:?}");
    }
}

/// A word held to the way that it is written is taken where it is written so, and refused otherwise, saying how it is written and never the word.
///
/// Scenario: a form of one or more numbers, each written as digits, reads `12 34`, then `12 x9`.
///
/// Expected behavior:
/// - the first gives both words;
/// - the second is refused as a `number` not written `digits`, with the argument and the way under `argument` and `written`, and neither its message nor its details hold `x9`.
#[test]
fn a_word_not_written_as_its_form_says_is_refused_with_how_it_is_written() {
    let taken = words("12 34");
    let refused = why(&WRITTEN, &words("12 x9")).unwrap();

    assert_eq!(
        read(&WRITTEN, &taken).map(|given| given.places),
        Some(vec!["12", "34"])
    );
    assert_eq!(
        refused,
        Unread::NotWritten {
            what: "number",
            written: "digits"
        }
    );
    let details = json!({"argument": "number", "written": "digits"});
    assert_eq!(Value::Object(refused.details()), details);
    let said = format!("{} {details}", refused.message("dev planted"));
    assert!(!said.contains("x9"), "{said}");
}

/// A line whose flag has a value that the form does not take, and whose words by place it does not take either, is refused for the flag, whether the flag is held to a choice or to how its value is written.
///
/// Scenario: the form of one or more numbers and `--count`, each written as digits, reads a line whose number and whose count are written otherwise, one that gives such a count and no number, and one whose number alone is wrong; and the form of one size and `--level`, whose value is a size, reads a line whose two values are no sizes.
///
/// Expected behavior:
/// - the first two are refused for `--count`, as not written `digits`, and the third for `number`;
/// - the last is refused for `--level`, as none of `low` and `high`.
#[test]
fn a_line_with_two_faults_is_refused_for_its_flag_first() {
    let unwritten = |what| Unread::NotWritten {
        what,
        written: "digits",
    };
    let outside = Unread::NotOneOf {
        what: "--level",
        valid: vec!["low".to_owned(), "high".to_owned()],
    };
    let lines = [
        (WRITTEN, "x9 --count y8", unwritten("--count")),
        (WRITTEN, "--count y8", unwritten("--count")),
        (WRITTEN, "x9 --count 8", unwritten("number")),
        (SIZED, "middle --level middle", outside),
    ];

    for (form, line, reason) in lines {
        assert_eq!(why(&form, &words(line)), Some(reason), "{line}");
    }
}

/// A value that the program never says back stays unsaid whatever prints it: one that is withheld always is, and one that is read, by the leaf or as the form holds it to be written, is where it does not read.
///
/// Scenario: `12`, which is written as digits, and `x9`, which is not, are each given as a value of any text, as one withheld, as one that a leaf reads, and as one held to be written as digits.
///
/// Expected behavior:
/// - of any text, both are said back; withheld, neither is;
/// - read by a leaf, and held to how it is written, `12` is said back and `x9` is not.
#[test]
fn a_value_that_does_not_read_is_not_said_back() {
    let given = [
        (Values::Any, [true, true]),
        (Values::Withheld, [false, false]),
        (Values::Read(DIGITS.reads), [true, false]),
        (Values::Written(DIGITS), [true, false]),
    ];

    for (values, said) in given {
        assert_eq!(
            ["12", "x9"].map(|word| values.says_back(word)),
            said,
            "{values:?}"
        );
    }
}
