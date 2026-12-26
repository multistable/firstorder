// SPDX-License-Identifier: Apache-2.0
//! An organisation's settings as an object, against `contracts/settings.json`: each value in force that the organisation left out and where it comes from, and never one that it wrote.

use firstorder_wire::Sample;
use firstorder_wire::object::{Object, SettingsSpec, Write};
use firstorder_wire::policy::{Settings, Weekday};
use serde_json::{Value, json};

use crate::contracts::{SETTINGS, admits, definition, schema};

/// Returns the program's own settings for the organisation `acme`.
fn program() -> Settings {
    Settings::of_the_program(&"acme".parse().unwrap())
}

/// An organisation that wrote nothing has each setting from the program, and each is said with where it comes from.
///
/// Scenario: an empty spec is put in force beside the program's own settings for the organisation `acme`.
///
/// Expected behavior:
/// - the settings in force are the name `acme`, the days Monday to Friday, the zone `UTC` and 24 hours;
/// - the defaults are each of the four fields, each from `binary`, with the value in force.
#[test]
fn an_organisation_that_wrote_nothing_has_each_setting_from_the_program() {
    let (settings, defaults) = SettingsSpec::default().in_force(&program());

    assert_eq!(settings.name, "acme");
    assert_eq!(
        settings.working_days.days(),
        [
            Weekday::Monday,
            Weekday::Tuesday,
            Weekday::Wednesday,
            Weekday::Thursday,
            Weekday::Friday,
        ]
    );
    assert_eq!(settings.zone, "UTC");
    assert_eq!(settings.unseen_ask_after_hours.get(), 24);
    assert_eq!(
        serde_json::to_value(defaults).unwrap(),
        json!({
            "name": {"value": "acme", "from": "binary"},
            "unseen_ask_after_hours": {"value": 24, "from": "binary"},
            "working_days": {"value": ["monday", "tuesday", "wednesday", "thursday", "friday"], "from": "binary"},
            "zone": {"value": "UTC", "from": "binary"},
        })
    );
}

/// A setting that the organisation wrote is in force as it is, and is never among the defaults, though it be the program's own.
///
/// Scenario: a spec that gives every field, its zone the program's own, and then one that gives its name and its hours alone, are each put in force beside the program's own settings.
///
/// Expected behavior:
/// - the first settings in force are the spec's, field by field, and have no defaults;
/// - the second take the name and the hours from the spec, and their defaults are the working days and the zone alone.
#[test]
fn a_setting_that_the_organisation_wrote_is_in_force_and_never_a_default() {
    let whole: SettingsSpec = serde_json::from_value(json!({
        "name": "Acme",
        "working_days": ["sunday", "monday"],
        "zone": "UTC",
        "unseen_ask_after_hours": 2,
    }))
    .unwrap();
    let some: SettingsSpec =
        serde_json::from_value(json!({"name": "Acme", "unseen_ask_after_hours": 1})).unwrap();

    let (settings, defaults) = whole.in_force(&program());
    let (other, others) = some.in_force(&program());

    assert_eq!(
        (
            settings.name.as_str(),
            settings.working_days.days(),
            settings.zone.as_str(),
            settings.unseen_ask_after_hours.get()
        ),
        (
            "Acme",
            [Weekday::Sunday, Weekday::Monday].as_slice(),
            "UTC",
            2
        )
    );
    assert!(defaults.is_empty(), "{defaults:?}");
    assert_eq!(
        (other.name.as_str(), other.unseen_ask_after_hours.get()),
        ("Acme", 1)
    );
    assert_eq!(
        others.keys().map(String::as_str).collect::<Vec<_>>(),
        ["working_days", "zone"]
    );
}

/// The contract of the settings admits each sample, and each reads back as it was written.
///
/// Scenario: the two samples, the settings of an organisation that wrote nothing and of one that wrote its working days and its hours, are each written, checked against the object that `contracts/settings.json` defines and read again; the first is read whole.
///
/// Expected behavior:
/// - each is admitted by the contract, and reads as the one that was written;
/// - the first is what this test writes out: the id `settings`, its etag, generation 1, no manager, an empty spec, the four defaults, and a status that observed generation 1 and waits on nothing;
/// - the second's defaults are its name and its zone.
#[test]
fn the_contract_admits_each_sample_of_the_settings_and_each_reads_back() {
    let root = schema(SETTINGS);
    let object = root["$defs"]["Answered"]["properties"]["result"]["$ref"]
        .as_str()
        .and_then(|reference| reference.strip_prefix("#/$defs/"))
        .unwrap();
    let contract = definition(&root, object);
    let samples = Object::<SettingsSpec>::samples();
    let written: Vec<Value> = samples
        .iter()
        .map(|object| serde_json::to_value(object).unwrap())
        .collect();

    for (value, object) in written.iter().zip(&samples) {
        assert!(admits(&contract, value), "{value}");
        assert_eq!(
            &serde_json::from_value::<Object<SettingsSpec>>(value.clone()).unwrap(),
            object
        );
    }
    assert_eq!(
        written[0],
        json!({
            "id": "settings",
            "etag": "5c3e90",
            "generation": 1,
            "spec": {},
            "defaults": {
                "name": {"value": "acme", "from": "binary"},
                "unseen_ask_after_hours": {"value": 24, "from": "binary"},
                "working_days": {"value": ["monday", "tuesday", "wednesday", "thursday", "friday"], "from": "binary"},
                "zone": {"value": "UTC", "from": "binary"},
            },
            "status": {"observed": 1, "conditions": []},
        })
    );
    assert_eq!(
        written[1]["defaults"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        ["name", "zone"]
    );
}

/// The contract says of each field that an organisation may leave out that its value then comes from the program, by the name that the defaults give that source.
///
/// Scenario: the fields of the spec are read in `contracts/settings.json`, each with its `x-default-from`.
///
/// Expected behavior:
/// - they are the four, each from `binary`, and none is required.
#[test]
fn the_contract_says_where_each_setting_left_out_comes_from() {
    let root = schema(SETTINGS);
    let spec = &root["$defs"]["SettingsSpec"];

    let sources: Vec<(&str, &Value)> = spec["properties"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, field)| (name.as_str(), &field["x-default-from"]))
        .collect();

    let binary = json!("binary");
    assert_eq!(
        sources,
        [
            ("name", &binary),
            ("working_days", &binary),
            ("zone", &binary),
            ("unseen_ask_after_hours", &binary),
        ]
    );
    assert_eq!(spec.get("required"), None);
}

/// The working days are one at least, and each once: the contract says so, and a write that breaks it is refused at the field.
///
/// Scenario: lists of days are given to the contract's definition of the working days, and written in a spec: one day, all seven, none, and one day twice with another between.
///
/// Expected behavior:
/// - one day and all seven are admitted and read;
/// - none, and a day twice, are not admitted, and a write of each is refused with one problem, at `/spec/working_days`, that says what the working days are.
#[test]
fn the_working_days_are_one_at_least_and_each_once() {
    let contract = definition(&schema(SETTINGS), "WorkingDays");
    let write = |days: &Value| {
        Write::<SettingsSpec>::read(
            &SettingsSpec::id(),
            &json!({"spec": {"working_days": days}}),
        )
    };
    let week = json!([
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday"
    ]);

    for good in [&json!(["sunday"]), &week] {
        assert!(admits(&contract, good), "{good}");
        assert!(write(good).is_ok(), "{good}");
    }
    for bad in [json!([]), json!(["monday", "tuesday", "monday"])] {
        let refused = serde_json::to_value(write(&bad).unwrap_err()).unwrap();
        assert!(!admits(&contract, &bad), "{bad}");
        assert_eq!(
            refused["details"]["problems"],
            json!([{
                "location": "value",
                "pointer": "/spec/working_days",
                "message": "The working days are one day of the week at least, and each once.",
            }]),
            "{bad}"
        );
    }
}
