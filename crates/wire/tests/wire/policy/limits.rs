// SPDX-License-Identifier: Apache-2.0
//! The file `limits.toml`: what it says, what an absent file or key means, and how it writes an amount of money, as flow's law 30 states.

use firstorder_wire::Sample;
use firstorder_wire::flow::UsdMicros;
use firstorder_wire::policy::{LeastToStart, Limits, Policy, TurnLimits};
use serde_json::{Value, json};

use crate::policy_check::{files, refused};

/// Returns the limits whose least that a turn may start with is `micros` millionths of a US dollar.
fn least(micros: u64) -> Limits {
    let least = LeastToStart::new(UsdMicros::new(micros).unwrap()).unwrap();
    Limits {
        turn: TurnLimits { least },
    }
}

/// Returns the text of a file that writes the least as `written`, on its second line.
fn writes(written: &str) -> String {
    format!("[turn]\nleast_dollars = {written}\n")
}

/// Returns the limits of the sample policy with `text` as its `limits.toml`.
fn read(text: &str) -> Limits {
    Policy::read(&files(&[("limits.toml", text)], &[]))
        .unwrap()
        .limits
}

/// Returns the one problem of the sample policy with `text` as its `limits.toml`: the line, the column and the message, after asserting that it is of that file.
fn problem(text: &str) -> (Value, Value, String) {
    let (_, problems) = refused(&files(&[("limits.toml", text)], &[]));
    assert_eq!(problems.as_array().unwrap().len(), 1, "{problems}");
    assert_eq!(problems[0]["file"], json!("limits.toml"));
    (
        problems[0]["line"].clone(),
        problems[0]["column"].clone(),
        problems[0]["message"].as_str().unwrap().to_owned(),
    )
}

/// A limit that the policy does not say is its default, whether its file, its table or its key is absent, and the least that a turn may start with is then 1 US dollar.
///
/// Scenario: the policy is read from its three required files alone; then with an empty `limits.toml`; then with one whose table `[turn]` holds no key.
///
/// Expected behavior:
/// - each gives a least of 1,000,000 millionths of a US dollar.
#[test]
fn a_limit_that_the_policy_does_not_say_is_its_default() {
    let absent = Policy::read(&files(&[], &[])).unwrap().limits;

    assert_eq!(absent, least(1_000_000));
    assert_eq!(read(""), least(1_000_000));
    assert_eq!(read("[turn]\n"), least(1_000_000));
}

/// An amount of money is read exactly as written: a whole number of US dollars, or a decimal between quotes with one or two digits after its point.
///
/// Scenario: the least is written as `1`, `2000`, `"1.50"`, `"1.5"`, `"0.01"`, `"0.29"`, and as the greatest whole number and the greatest decimal that are held.
///
/// Expected behavior:
/// - each is read as its whole number of millionths, `"0.29"`, which no binary fraction holds, among them.
#[test]
fn an_amount_of_money_is_read_exactly_as_written() {
    for (written, micros) in [
        ("1", 1_000_000),
        ("2000", 2_000_000_000),
        ("\"1.50\"", 1_500_000),
        ("\"1.5\"", 1_500_000),
        ("\"0.01\"", 10_000),
        ("\"0.29\"", 290_000),
        ("9007199254", 9_007_199_254_000_000),
        ("\"9007199254.74\"", 9_007_199_254_740_000),
    ] {
        assert_eq!(read(&writes(written)), least(micros), "{written}");
    }
    assert_eq!(read(&writes("\"1.50\"")), Limits::samples()[1]);
}

/// A bare fraction is refused where it stands, and the refusal says to quote it.
///
/// Scenario: the least is written as `1.50`, then as `2.0`, each with no quotes.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, where the value opens, whose message says to write the amount between quotes.
#[test]
fn a_bare_fraction_is_refused_with_how_to_write_it() {
    for written in ["1.50", "2.0"] {
        assert_eq!(
            problem(&writes(written)),
            (
                json!(2),
                json!(17),
                "A bare fraction is not exact: write an amount with cents between quotes, as `\"1.50\"`.".to_owned()
            ),
            "{written}"
        );
    }
}

/// A text that is no decimal with one or two digits after its point is refused where it stands, and never rounded.
///
/// Scenario: the least is written, between quotes, with a third decimal, with a sign, with no digit before or after its point, with two points, with a comma, as a whole number, as a word, and as nothing.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, whose message names the text and says the two ways to write an amount.
#[test]
fn a_text_that_is_no_decimal_of_cents_is_refused_and_never_rounded() {
    for text in [
        "1.505", "1.500", "-1.50", "+1.50", ".50", "1.", "1.5.0", "1,50", "2", "one", "",
    ] {
        assert_eq!(
            problem(&writes(&format!("\"{text}\""))),
            (
                json!(2),
                json!(17),
                format!(
                    "`\"{text}\"` is no amount of money: write a whole number of US dollars without quotes, as `2`, or a decimal with one or two digits after its point between quotes, as `\"1.50\"`."
                )
            ),
            "{text}"
        );
    }
}

/// An amount under nothing and one past the greatest that is held are each refused where they stand.
///
/// Scenario: the least is written as `-1`; then as a whole number one past the greatest, as the greatest that TOML writes, as a decimal one cent past the greatest, and as a decimal of more digits than a number holds.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17;
/// - the first says that an amount is never under nothing, and each other names the amount and the greatest, `"9007199254.74"`.
#[test]
fn an_amount_out_of_range_is_refused() {
    let place = |(line, column, _): &(Value, Value, String)| (line.clone(), column.clone());
    let under = problem(&writes("-1"));

    assert_eq!(place(&under), (json!(2), json!(17)));
    assert_eq!(
        under.2,
        "`-1` is no amount of money: an amount is never under nothing."
    );
    for (written, said) in [
        ("9007199255", "9007199255"),
        ("9223372036854775807", "9223372036854775807"),
        ("\"9007199254.75\"", "9007199254.75"),
        ("\"99999999999999999999.00\"", "99999999999999999999.00"),
    ] {
        let past = problem(&writes(written));
        assert_eq!(place(&past), (json!(2), json!(17)), "{written}");
        assert_eq!(
            past.2,
            format!("`{said}` is too great an amount: the greatest is `\"9007199254.74\"`."),
        );
    }
}

/// The least that a turn may start with is more than nothing.
///
/// Scenario: the least is written as `0`, then as `"0.00"`; and is made of no money.
///
/// Expected behavior:
/// - each file is one problem of `limits.toml`, at line 2, column 17, whose message says that the least is more than nothing;
/// - no money makes no least.
#[test]
fn a_least_of_nothing_is_refused() {
    for written in ["0", "\"0.00\""] {
        assert_eq!(
            problem(&writes(written)),
            (
                json!(2),
                json!(17),
                "The least that a turn may start with is more than nothing: write at least one cent, `\"0.01\"`.".to_owned()
            ),
            "{written}"
        );
    }
    assert_eq!(LeastToStart::new(UsdMicros::new(0).unwrap()), None);
}

/// A key that no limit has is refused at its place, so that a misspelt limit never passes for its default.
///
/// Scenario: `limits.toml` misspells the key of the least, on its second line; then it misspells the table, on its first; then it writes the least outside its table.
///
/// Expected behavior:
/// - the first is a problem at line 2, column 1, which names the key and the one that is known;
/// - the second is a problem at line 1, column 2, and the third at line 1, column 1, each of which names what was written and the one table that is known.
#[test]
fn a_key_that_no_limit_has_is_refused_at_its_place() {
    assert_eq!(
        problem("[turn]\nleast_dolars = 2\n"),
        (
            json!(2),
            json!(1),
            "Unknown field `least_dolars`, expected `least_dollars`.".to_owned()
        )
    );
    assert_eq!(
        problem("[turns]\nleast_dollars = 2\n"),
        (
            json!(1),
            json!(2),
            "Unknown field `turns`, expected `turn`.".to_owned()
        )
    );
    assert_eq!(
        problem("least_dollars = 2\n"),
        (
            json!(1),
            json!(1),
            "Unknown field `least_dollars`, expected `turn`.".to_owned()
        )
    );
}
