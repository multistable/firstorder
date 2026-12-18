// SPDX-License-Identifier: Apache-2.0
//! The census: what each command of the list owes its callers, whatever it does. A command is held to it once it is listed.

use firstorder_cli::{COMMANDS, Effect, run};
use serde_json::Value;

/// Answers the words of `line`, which follow the program's name, as the program would.
fn answered(line: &str) -> (u8, String) {
    let words: Vec<_> = line.split_whitespace().map(Into::into).collect();
    let mut output = Vec::new();
    let exit = run(&words, "1.2.3", &mut output).unwrap();
    (exit, String::from_utf8(output).unwrap())
}

/// Returns what is wrong with the answer `output` to a line that was run, which ended with `exit`.
fn faults(exit: u8, output: &str) -> Vec<&'static str> {
    let mut faults = Vec::new();
    if output.lines().count() != 1 || !output.ends_with('\n') {
        faults.push("the answer is not one whole line");
    }
    let Ok(said) = serde_json::from_str::<Value>(output) else {
        faults.push("the answer is no JSON");
        return faults;
    };
    let text = |at: &str| said.pointer(at).and_then(Value::as_str).unwrap_or_default();
    let ok = said["ok"] == true;
    if ok != (exit == 0) {
        faults.push("the exit does not say whether it was done");
    }
    if !text("/command").starts_with("firstorder") {
        faults.push("the answer does not say the command that ran");
    }
    if ok == said["result"].is_null() {
        faults.push("the answer has no result, or a refusal has one");
    }
    if !ok && (text("/error/code").is_empty() || text("/fix").is_empty()) {
        faults.push("the refusal does not say its code and what to do");
    }
    let next = said["next_actions"].as_array();
    if next.is_none() || !ok && next.is_some_and(Vec::is_empty) {
        faults.push("the answer does not say what can be run next");
    }
    for action in next.into_iter().flatten() {
        let line = action["command"].as_str().unwrap_or_default();
        let words = line.strip_prefix("firstorder ").unwrap_or_default();
        let listed = |words: &str| {
            let mut all = COMMANDS.iter().map(|command| command.words);
            all.any(|of| words == of || words.starts_with(&format!("{of} ")))
        };
        if !listed(words) {
            faults.push("what can be run next is no command");
        }
    }
    faults
}

/// Each command of the list answers as every command must.
///
/// Scenario: each command is run by its words alone, and then with a word that it does not take; and then a word is run that is no command.
///
/// Expected behavior:
/// - no answer has a fault, and the first names the command that ran;
/// - a word too many is refused, and so is the word that is no command.
#[test]
fn each_command_answers_as_every_command_must() {
    for command in COMMANDS {
        let (exit, output) = answered(command.words);
        assert_eq!(faults(exit, &output), [""; 0], "{}", command.words);
        let said: Value = serde_json::from_str(&output).unwrap();
        assert_eq!(said["command"], format!("firstorder {}", command.words));
        assert!(command.says.ends_with('.'), "{}", command.words);

        let (exit, output) = answered(&format!("{} no-such-word", command.words));
        assert_eq!(faults(exit, &output), [""; 0], "{}", command.words);
        assert_ne!(exit, 0, "{}", command.words);
    }
    let (exit, output) = answered("no-such-command");
    assert_eq!(faults(exit, &output), [""; 0]);
    assert_ne!(exit, 0);
}

/// A command that destroys asks for `--yes`.
///
/// Scenario: each command of the list that destroys is run by its words alone, and then with `--yes`.
///
/// Expected behavior:
/// - the first is refused, and its fix names `--yes`; the second is not refused for it.
#[test]
fn a_command_that_destroys_asks_for_yes() {
    let destroys = COMMANDS
        .iter()
        .filter(|command| command.effect == Effect::Destroys);
    for command in destroys {
        let (exit, output) = answered(command.words);
        assert!(exit != 0 && output.contains("--yes"), "{}", command.words);
        let (_, output) = answered(&format!("{} --yes", command.words));
        assert!(
            !output.contains("\"fix\":\"Give `--yes`"),
            "{}",
            command.words
        );
    }
}

/// The census refuses an answer that breaks one of its rules.
///
/// Scenario: a good answer and a good refusal are planted with one fault at a time.
///
/// Expected behavior:
/// - each is refused for its own fault alone.
#[test]
fn a_planted_answer_is_refused() {
    let (_, good) = answered("describe");
    let (refused, refusal) = answered("no-such-command");
    let without = |answer: &str, key: &str| {
        let mut said: Value = serde_json::from_str(answer).unwrap();
        assert!(said.as_object_mut().unwrap().remove(key).is_some(), "{key}");
        format!("{said}\n")
    };
    let planted = [
        (
            0,
            good.replace('\n', "\n\n"),
            "the answer is not one whole line",
        ),
        (0, "done\n".to_owned(), "the answer is no JSON"),
        (1, good.clone(), "the exit does not say whether it was done"),
        (
            0,
            without(&good, "command"),
            "the answer does not say the command that ran",
        ),
        (
            0,
            without(&good, "result"),
            "the answer has no result, or a refusal has one",
        ),
        (
            refused,
            without(&refusal, "fix"),
            "the refusal does not say its code and what to do",
        ),
        (
            refused,
            without(&refusal, "next_actions"),
            "the answer does not say what can be run next",
        ),
        (
            refused,
            refusal.replace("firstorder describe", "firstorder depict"),
            "what can be run next is no command",
        ),
    ];
    for (exit, output, why) in planted {
        assert_eq!(faults(exit, &output), [why], "{output}");
    }
}
