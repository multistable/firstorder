// SPDX-License-Identifier: Apache-2.0
//! One command, whole, held to the command's entry and to its form, which only the crate reads.

use serde_json::{Value, json};

use super::whole;
use crate::commands::{COMMANDS, Command, SERVE};
use crate::words::{Form, Need, Places, Takes};

/// Returns what `said`, a command whole as JSON, leaves out of `form` or says against it.
fn misdescribed(form: &Form, said: &Value) -> Vec<&'static str> {
    let mut faults = Vec::new();
    let of = |key: &str, fields: &[&str]| -> Vec<Value> {
        let parts = said[key].as_array().into_iter().flatten();
        let read = |part: &Value| fields.iter().map(|field| part[*field].clone()).collect();
        parts.map(read).collect()
    };
    let places = match form.places {
        Places::These(places) => places
            .iter()
            .map(|place| json!([place.name, true, false]))
            .collect(),
        Places::OneOrMore(place) => vec![json!([place.name, true, true])],
        Places::Command(place, _) => vec![json!([place.name, false, true])],
    };
    if of("places", &["name", "required", "repeated"]) != places {
        faults.push("its places are not the form's");
    }
    let flags = form.flags.iter().map(|flag| {
        let valued = match flag.takes {
            Takes::Nothing => false,
            Takes::Value(_) => true,
        };
        json!([flag.name, valued, flag.need == Need::Required])
    });
    if of("flags", &["name", "takes_value", "required"]) != flags.collect::<Vec<_>>() {
        faults.push("its flags are not the form's");
    }
    let either = form
        .either
        .map(|either| json!({"name": either.name, "one": either.one, "other": either.other}));
    if said.get("either") != either.as_ref() {
        faults.push("its either is not the form's");
    }
    faults
}

/// Returns `command`, whole, as JSON.
fn told(command: &Command) -> Value {
    serde_json::to_value(whole(command)).unwrap()
}

/// Each command of the list is told as its entry says it: each word by place, each flag and the either of its form, and what it declares.
///
/// Scenario: each command of the list is told whole.
///
/// Expected behavior:
/// - nothing that its form takes is left out or said otherwise;
/// - its words, its sentence and what it takes, in a phrase, are the entry's; so is what it declares, and each example is a line that opens with the program's name.
#[test]
fn each_command_is_told_as_its_entry_and_its_form_say_it() {
    for command in COMMANDS {
        let said = told(command);

        assert_eq!(misdescribed(&command.form, &said), [""; 0], "{said}");
        let own = [
            ("words", json!(command.words)),
            ("says", json!(command.says)),
            ("given", json!(command.given)),
            ("effect", json!(command.effect)),
            ("reversible", json!(command.reversible)),
            ("external", json!(command.external)),
            ("level", json!(command.level)),
        ];
        for (key, value) in own {
            assert_eq!(said[key], value, "{key} of {}", command.words);
        }
        let examples = command.examples.iter();
        let examples: Vec<String> = examples.map(|line| format!("firstorder {line}")).collect();
        assert_eq!(said["examples"], json!(examples), "{}", command.words);
    }
}

/// The test refuses a command told otherwise than its form reads it.
///
/// Scenario: `serve`, told whole, is planted with one fault at a time: its last flag left out; `--policy` said to be one that a line may leave out; a word by place that it does not take; and an either that it does not have.
///
/// Expected behavior:
/// - each is refused for its own fault alone.
#[test]
fn a_command_told_otherwise_than_its_form_is_refused() {
    let good = told(&SERVE);
    let with = |key: &str, value: Value| {
        let mut said = good.clone();
        said[key] = value;
        said
    };
    let mut short = good["flags"].as_array().unwrap().clone();
    short.pop();
    let mut optional = good["flags"].clone();
    optional[0]["required"] = json!(false);
    let place = json!([{"name": "folder", "required": true, "repeated": false}]);
    let either = json!({"name": "target", "one": "--policy", "other": "--listen"});
    let planted = [
        (with("flags", json!(short)), "its flags are not the form's"),
        (with("flags", optional), "its flags are not the form's"),
        (with("places", place), "its places are not the form's"),
        (with("either", either), "its either is not the form's"),
    ];

    assert_eq!(misdescribed(&SERVE.form, &good), [""; 0]);
    for (said, why) in planted {
        assert_eq!(misdescribed(&SERVE.form, &said), [why], "{said}");
    }
}

/// A word that is held to a choice, or to a way of writing, is told with it.
///
/// Scenario: `card move`, whose role is one of a choice, and `dev read`, whose pulls are written one way, are told whole.
///
/// Expected behavior:
/// - the role holds each of the roles under `valid`, and the card holds none;
/// - the pull holds `owner/name#number` under `written`.
#[test]
fn a_choice_and_a_way_of_writing_are_told() {
    let of = |words: &str| {
        let command = COMMANDS.iter().find(|command| command.words == words);
        told(command.unwrap())
    };

    let moved = of("card move");
    let read = of("dev read");

    assert_eq!(moved["places"][1]["name"], "to");
    let roles = moved["places"][1]["valid"].as_array().unwrap();
    assert!(roles.contains(&json!("working")), "{roles:?}");
    assert_eq!(moved["places"][0].get("valid"), None);
    assert_eq!(read["places"][0]["written"], "owner/name#number");
}
