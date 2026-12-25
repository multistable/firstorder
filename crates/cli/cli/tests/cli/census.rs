// SPDX-License-Identifier: Apache-2.0
//! The census: what each command of the list owes its callers, whatever it does. A command is held to it once it is listed.

use firstorder_cli::{COMMANDS, Effect, takes};
use serde_json::Value;

use firstorder_cli::testing::{self, program, words};

/// The most examples that a command gives: a pattern to copy, never a manual.
const MOST_EXAMPLES: usize = 3;

/// Answers the words of `line`, which follow the program's name, as the program would.
fn answered(line: &str) -> (u8, String) {
    testing::answered(&program(), line, std::io::empty()).unwrap()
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

/// Returns what is wrong with `examples`, the examples that the command of the words `own` gives of itself.
fn unexampled(own: &str, examples: &[&str]) -> Vec<&'static str> {
    let mut faults = Vec::new();
    if examples.is_empty() {
        faults.push("the command gives no example");
    }
    if examples.len() > MOST_EXAMPLES {
        faults.push("the command gives more than three examples");
    }
    for example in examples {
        if *example != own && !example.starts_with(&format!("{own} ")) {
            faults.push("an example runs another command");
        } else if !takes(&words(example)) {
            faults.push("an example is a line that the program does not take");
        }
    }
    faults
}

/// Each command of the list declares what it does: one to three examples, each a line of its own that the program takes, read by the tree's own reader of words.
///
/// Scenario: each command of the list is read for its examples.
///
/// Expected behavior:
/// - no command's examples have a fault.
#[test]
fn each_command_gives_examples_that_the_program_takes() {
    for command in COMMANDS {
        assert_eq!(
            unexampled(command.words, command.examples),
            [""; 0],
            "{}",
            command.words
        );
    }
}

/// The census refuses examples that break one of its rules.
///
/// Scenario: `card show`'s one good example, `card show ABC-1`, is planted with one fault at a time: none at all; four good ones; one of `describe`; one with no card.
///
/// Expected behavior:
/// - the good example has no fault;
/// - each plant is refused for its own fault alone.
#[test]
fn a_planted_example_is_refused() {
    let good = "card show ABC-1";
    assert_eq!(unexampled("card show", &[good]), [""; 0]);
    let planted: [(&[&str], &str); 4] = [
        (&[], "the command gives no example"),
        (
            &[good, good, good, good],
            "the command gives more than three examples",
        ),
        (&["describe"], "an example runs another command"),
        (
            &["card show"],
            "an example is a line that the program does not take",
        ),
    ];
    for (examples, why) in planted {
        assert_eq!(unexampled("card show", examples), [why], "{examples:?}");
    }
}

/// Whether a command can be undone is said by its effect alone: what reads changes nothing, what writes a later command puts back, and what destroys none does.
///
/// Scenario: each effect is asked whether it can be undone.
///
/// Expected behavior:
/// - `Reads` and `Writes` can be undone, and `Destroys` cannot.
#[test]
fn whether_a_command_can_be_undone_follows_from_its_effect() {
    let effects = [
        (Effect::Reads, true),
        (Effect::Writes, true),
        (Effect::Destroys, false),
    ];
    for (effect, undone) in effects {
        assert_eq!(effect.reversible(), undone, "{effect:?}");
    }
}

/// Each command of the list answers as every command must.
///
/// Scenario: each command is run by its words alone, and then with two words after them, more than any command of the list takes; and then a word is run that is no command.
///
/// Expected behavior:
/// - no answer has a fault, and the first names the command that ran;
/// - the line with two words more is refused as a wrong line, `usage` with exit 2, before anything is read, and so is the word that is no command.
#[test]
fn each_command_answers_as_every_command_must() {
    for command in COMMANDS {
        let (exit, output) = answered(command.words);
        assert_eq!(faults(exit, &output), [""; 0], "{}", command.words);
        let said: Value = serde_json::from_str(&output).unwrap();
        assert_eq!(said["command"], format!("firstorder {}", command.words));
        assert!(command.says.ends_with('.'), "{}", command.words);

        let (exit, output) = answered(&format!("{} no-such-word other-word", command.words));
        assert_eq!(faults(exit, &output), [""; 0], "{}", command.words);
        let said: Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            (exit, &said["error"]["code"]),
            (2, &Value::from("usage")),
            "{}",
            command.words
        );
    }
    let (exit, output) = answered("no-such-command");
    assert_eq!(faults(exit, &output), [""; 0]);
    let said: Value = serde_json::from_str(&output).unwrap();
    assert_eq!((exit, &said["error"]["code"]), (2, &Value::from("usage")));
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
