// SPDX-License-Identifier: Apache-2.0
//! The file `limits.toml`: what it says, what an absent file or key means, and the one form in which it writes each amount of money, as flow's law 30 states.

use firstorder_wire::Sample;
use firstorder_wire::flow::UsdMicros;
use firstorder_wire::policy::{LeastToStart, Limits, Policy, TurnLimits};
use serde_json::{Value, json};

use crate::policy_check::{files, refused};

/// The two forms of an amount, as a refusal says them to a person.
const FORMS: &str = "write a whole number of US dollars with no point and no quotes, as `2`, or an amount with cents between quotes, with exactly two digits after its point, as `\"1.50\"`.";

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

/// Asserts that the least written as `written` is one problem of `limits.toml`, at line 2, column 17, where the value opens, whose message is `said`.
#[track_caller]
fn assert_refused(written: &str, said: &str) {
    assert_eq!(
        problem(&writes(written)),
        (json!(2), json!(17), said.to_owned()),
        "{written}"
    );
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

/// An amount of money is read exactly as written: a whole number of US dollars with no quotes, however TOML spells it, or an amount with cents between quotes, with exactly two digits after its point.
///
/// Scenario: the least is written as `1`, `2000`, `1_000`, `"1.50"`, `"0.05"`, `"0.01"`, `"0.29"`, `"10.10"`, and as the greatest whole number and the greatest amount with cents that are held.
///
/// Expected behavior:
/// - each is read as its whole number of millionths, `"0.29"`, which no binary fraction holds, among them.
#[test]
fn an_amount_of_money_is_read_exactly_as_written() {
    for (written, micros) in [
        ("1", 1_000_000),
        ("2000", 2_000_000_000),
        ("1_000", 1_000_000_000),
        ("\"1.50\"", 1_500_000),
        ("\"0.05\"", 50_000),
        ("\"0.01\"", 10_000),
        ("\"0.29\"", 290_000),
        ("\"10.10\"", 10_100_000),
        ("9007199254", 9_007_199_254_000_000),
        ("\"9007199254.74\"", 9_007_199_254_740_000),
    ] {
        assert_eq!(read(&writes(written)), least(micros), "{written}");
    }
    assert_eq!(read(&writes("\"1.50\"")), Limits::samples()[1]);
}

/// A whole number of dollars between quotes is refused, since its one form has none.
///
/// Scenario: the least is written as `"2"`, then as `"1000"`.
///
/// Expected behavior:
/// - each is a problem where the value opens, whose message says to write `2`, and `1000`.
#[test]
fn a_whole_number_between_quotes_is_refused() {
    assert_refused(
        "\"2\"",
        "`\"2\"` is not how this amount is written: write `2`.",
    );
    assert_refused(
        "\"1000\"",
        "`\"1000\"` is not how this amount is written: write `1000`.",
    );
}

/// An amount of no cents is refused between quotes, since it is a whole number of dollars.
///
/// Scenario: the least is written as `"2.0"`, `"2.00"` and `"1000.00"`.
///
/// Expected behavior:
/// - each is a problem where the value opens, whose message says to write the whole number: `2`, `2` and `1000`.
#[test]
fn an_amount_of_no_cents_is_refused_between_quotes() {
    assert_refused(
        "\"2.0\"",
        "`\"2.0\"` is not how this amount is written: write `2`.",
    );
    assert_refused(
        "\"2.00\"",
        "`\"2.00\"` is not how this amount is written: write `2`.",
    );
    assert_refused(
        "\"1000.00\"",
        "`\"1000.00\"` is not how this amount is written: write `1000`.",
    );
}

/// An amount with one digit after its point is refused, since its cents are two.
///
/// Scenario: the least is written as `"1.5"`.
///
/// Expected behavior:
/// - it is a problem where the value opens, whose message says to write `"1.50"`.
#[test]
fn an_amount_with_one_digit_of_cents_is_refused() {
    assert_refused(
        "\"1.5\"",
        "`\"1.5\"` is not how this amount is written: write `\"1.50\"`.",
    );
}

/// An amount whose dollars begin with a zero is refused, but for the one zero of an amount under a dollar.
///
/// Scenario: the least is written as `"01.50"`, then as `"00.50"`.
///
/// Expected behavior:
/// - each is a problem where the value opens, whose message says to write `"1.50"`, and `"0.50"`.
#[test]
fn an_amount_with_a_leading_zero_is_refused() {
    assert_refused(
        "\"01.50\"",
        "`\"01.50\"` is not how this amount is written: write `\"1.50\"`.",
    );
    assert_refused(
        "\"00.50\"",
        "`\"00.50\"` is not how this amount is written: write `\"0.50\"`.",
    );
}

/// A bare fraction is refused where it stands, and the refusal says how each amount is written.
///
/// Scenario: the least is written as `1.50`, as `2.0`, as `1e2` and as `-1.5`, each with no quotes.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, where the value opens, whose message says the two forms of an amount.
#[test]
fn a_bare_fraction_is_refused_with_how_to_write_it() {
    for written in ["1.50", "2.0", "1e2", "-1.5"] {
        assert_refused(written, &format!("A bare fraction is not exact: {FORMS}"));
    }
}

/// A text that is no amount of dollars and cents is refused where it stands, and never rounded.
///
/// Scenario: the least is written, between quotes, with a third decimal, with a sign, with no digit before or after its point, with two points, with a comma, with a mark of a currency, with a space, as a word, and as nothing.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, whose message names the text and says the two forms of an amount.
#[test]
fn a_text_that_is_no_decimal_of_cents_is_refused_and_never_rounded() {
    for text in [
        "1.505", "1.500", "-1.50", "+1.50", ".50", "1.", "1.5.0", "1,50", "$1.50", "1.50 ", "one",
        "",
    ] {
        assert_refused(
            &format!("\"{text}\""),
            &format!("`\"{text}\"` is no amount of money: {FORMS}"),
        );
    }
}

/// An amount past the greatest that is held is refused where it stands, with the greatest that may be written.
///
/// Scenario: the least is written as a whole number one past the greatest, as the greatest that TOML must read, as one past what 64 bits hold, as an amount one cent past the greatest, and as one of more digits than a number holds.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, which names the amount and says to write at most `"9007199254.74"`.
#[test]
fn an_amount_out_of_range_is_refused() {
    for written in [
        "9007199255",
        "9223372036854775807",
        "18446744073709551616",
        "\"9007199254.75\"",
        "\"99999999999999999999.01\"",
    ] {
        assert_refused(
            written,
            &format!("`{written}` is too great an amount: write at most `\"9007199254.74\"`."),
        );
    }
}

/// A value that is no amount at all is refused where it stands, with how an amount is written.
///
/// Scenario: the least is written as `true`, as a list of one number, as a table, and as a whole number of 40 digits, which the reader of TOML cannot hand over.
///
/// Expected behavior:
/// - each is one problem of `limits.toml`, at line 2, column 17, whose message says the two forms of an amount.
#[test]
fn a_value_that_is_no_amount_is_refused_with_how_to_write_one() {
    for written in [
        "true",
        "[1]",
        "{ dollars = 1 }",
        "9999999999999999999999999999999999999999",
    ] {
        assert_refused(
            written,
            &format!("This is no amount of money that a policy can hold: {FORMS}"),
        );
    }
}

/// The least that a turn may start with is more than nothing.
///
/// Scenario: the least is written as `0`, as `"0.00"` and as `-1`; and is made of no money.
///
/// Expected behavior:
/// - each file is one problem of `limits.toml`, at line 2, column 17, which names what was written and says to write at least one cent;
/// - no money makes no least.
#[test]
fn a_least_of_nothing_is_refused() {
    for written in ["0", "\"0.00\"", "-1"] {
        assert_refused(
            written,
            &format!(
                "`{written}` is no amount of money, which is more than nothing: write at least one cent, `\"0.01\"`."
            ),
        );
    }
    assert_eq!(LeastToStart::new(UsdMicros::new(0).unwrap()), None);
}

/// A value in the place of the table `[turn]` is refused, so that no limit is ever read by its position.
///
/// Scenario: `limits.toml` writes `turn` as a list of one number, as a list of nothing and as a number; then as a list of tables, `[[turn]]`, whose one table holds the least under its key.
///
/// Expected behavior:
/// - each of the first three is a problem at line 1, column 8, where the value opens, and the last at line 1, column 1;
/// - each says that the table was expected, with each limit under its key.
#[test]
fn a_value_in_the_place_of_the_table_is_refused() {
    let table =
        "expected the table `[turn]`, with each limit under its key, as `least_dollars = 2`.";

    for (text, column, value) in [
        ("turn = [1]\n", 8, "sequence"),
        ("turn = []\n", 8, "sequence"),
        ("turn = 1\n", 8, "integer `1`"),
        ("[[turn]]\nleast_dollars = 2\n", 1, "sequence"),
    ] {
        assert_eq!(
            problem(text),
            (
                json!(1),
                json!(column),
                format!("Invalid type: {value}, {table}")
            ),
            "{text}"
        );
    }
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
