// SPDX-License-Identifier: Apache-2.0
//! What a line gave, where a form lets it give one flag again.

use crate::testing::words;
use crate::words::{Choice, Flag, Form, Places, Unread, reading};

/// A choice of the test's own: `low` or `high`.
const SIZE: Choice = Choice {
    valid: || vec!["low".to_owned(), "high".to_owned()],
};

/// A form that takes nothing by place, `--size`, whose value is a size, and `--again`, which a line may give again, and which `--size high` bars.
const AGAIN: Form = Form {
    places: Places::These(&[]),
    flags: &[
        Flag::one_of("--size", SIZE),
        Flag::valued("--again")
            .repeated()
            .not_with("--size", "high"),
    ],
    either: None,
};

/// A flag that a line may give again is read once for each value that it is given, in their order, and is held to every other rule of a flag.
///
/// Scenario: a form of `--size` and `--again` reads lines that give `--again` not at all, once, and three times with `--size low` between, one value given twice; then one whose last word is `--again`, one that gives it beside `--size high`, and one that gives `--size` twice.
///
/// Expected behavior:
/// - the first three give none, the one, and each of the three as it was given;
/// - each is said by its values, and by no one value of the flag;
/// - the others are refused: no value after `--again`, `--again` barred by `--size high`, and `--size` given twice.
#[test]
fn a_flag_that_a_line_may_give_again_keeps_each_of_its_values() {
    let lines = [
        "--size low",
        "--again a",
        "--again b --size low --again a --again b",
    ]
    .map(words);
    let kept = lines.each_ref().map(|line| {
        let given = reading(&AGAIN, line).unwrap();
        assert_eq!(given.value("--again"), None);
        given.values("--again").to_vec()
    });

    let refused = [
        "--again a --again",
        "--again a --size high",
        "--size low --size low",
    ]
    .map(|line| reading(&AGAIN, &words(line)).unwrap_err());

    assert_eq!(kept, [vec![], vec!["a"], vec!["b", "a", "b"]]);
    let barred = Unread::Barred {
        flag: "--again",
        other: "--size",
        value: "high",
    };
    let expected = [Unread::NoValue("--again"), barred, Unread::Twice("--size")];
    assert_eq!(refused, expected);
}
