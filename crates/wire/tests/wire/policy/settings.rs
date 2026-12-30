// SPDX-License-Identifier: Apache-2.0
//! The file `settings.toml`: what it says of an organisation's settings, what its absence means, and what it refuses; and the program's own settings.

use firstorder_wire::Sample;
use firstorder_wire::object::SettingsSpec;
use firstorder_wire::policy::{Policy, Settings, Weekday};
use serde_json::{Value, json};

use super::SETTINGS;
use crate::policy_check::{files, refused};

/// A policy says of the settings what its file says, and nothing where the file is absent, so that what the program gives is never read as what the organisation wrote.
///
/// Scenario: the policy is read from its three required files alone; then with an empty `settings.toml`; then with one that gives the working days and the hours of an ask.
///
/// Expected behavior:
/// - with no file, and with an empty one, the policy says no setting;
/// - with the third it says those two, and neither a name nor a zone.
#[test]
fn a_policy_says_of_the_settings_what_its_file_says() {
    let read = |changed: &[(&str, &str)]| Policy::read(&files(changed, &[])).unwrap().settings;

    assert_eq!(read(&[]), SettingsSpec::default());
    assert_eq!(read(&[("settings.toml", "")]), SettingsSpec::default());
    assert_eq!(
        read(&[("settings.toml", SETTINGS)]),
        SettingsSpec::samples()[1]
    );
}

/// The program's own settings are those of an organisation that writes none: its id as its name, a week of Monday to Friday in UTC, and 24 hours for an ask that nobody was shown.
///
/// Scenario: the program is asked its own settings for the organisation `acme`.
///
/// Expected behavior:
/// - they are the name `acme`, the days Monday to Friday, the zone `UTC` and 24 hours.
#[test]
fn the_programs_own_settings_are_a_week_of_five_days_in_utc_and_a_day_for_an_ask() {
    let program = Settings::of_the_program(&"acme".parse().unwrap());

    assert_eq!(program.name, "acme");
    assert_eq!(
        program.working_days.days(),
        [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
        ]
    );
    assert_eq!(program.zone, "UTC");
    assert_eq!(program.unseen_ask_after_hours.get(), 24);
}

/// A setting that no organisation may have is one problem of its file, where its value opens.
///
/// Scenario: `settings.toml` gives, on its second line, in turn: no working day; a day twice; a day that is none; and an ask that is passed on after no hour.
///
/// Expected behavior:
/// - each is one problem of `settings.toml` at line 2: the days' at column 16, the day that is none at its own, 17, and the hours' at column 26;
/// - no day, and a day twice, are each told what the working days are.
#[test]
fn a_setting_that_does_not_hold_is_a_problem_where_it_stands() {
    let problem = |line: &str| {
        let (_, problems) = refused(&files(&[("settings.toml", &format!("\n{line}\n"))], &[]));
        assert_eq!(problems.as_array().unwrap().len(), 1, "{problems}");
        problems[0].clone()
    };
    let at = |problem: &Value| {
        json!([
            problem["file"],
            problem["location"],
            problem["line"],
            problem["column"]
        ])
    };

    let none = problem("working_days = []");
    let twice = problem(r#"working_days = ["monday", "monday"]"#);
    let another = problem(r#"working_days = ["someday"]"#);
    let hours = problem("unseen_ask_after_hours = 0");

    for days in [&none, &twice] {
        assert_eq!(at(days), json!(["settings.toml", "text", 2, 16]));
        assert_eq!(
            days["message"],
            "The working days are one day of the week at least, and each once."
        );
    }
    assert_eq!(at(&another), json!(["settings.toml", "text", 2, 17]));
    assert_eq!(at(&hours), json!(["settings.toml", "text", 2, 26]));
}

/// The text that the settings are written as is a `settings.toml` that says the same settings.
///
/// Scenario: each sample of the settings, and settings whose name holds a quote, a backslash, a line's end and letters past ASCII, are written as text, and the policy is read with that text as its `settings.toml`.
///
/// Expected behavior:
/// - each reads back as the settings that were written;
/// - settings that give nothing are the empty text, and the second sample is its two lines.
#[test]
fn settings_read_back_from_their_own_text() {
    let named = SettingsSpec {
        name: Some("\"Ação\" \\ 日本\n#".to_owned()),
        ..SettingsSpec::default()
    };
    let mut specs = SettingsSpec::samples();
    specs.push(named);

    let texts: Vec<String> = specs.iter().map(|spec| spec.text().unwrap()).collect();

    for (spec, text) in specs.iter().zip(&texts) {
        let policy = Policy::read(&files(&[("settings.toml", text)], &[])).unwrap();
        assert_eq!(&policy.settings, spec, "{text}");
    }
    assert_eq!(texts[0], "");
    assert_eq!(
        texts[1],
        "working_days = [\"monday\", \"tuesday\"]\nunseen_ask_after_hours = 4\n"
    );
}
