// SPDX-License-Identifier: Apache-2.0
//! The census: what each command of the list owes its callers, whatever it does. A command is held to it once it is listed.

use firstorder_cli::{COMMANDS, Command, run, takes};
use serde_json::{Value, json};
use wire::Listing;

use firstorder_cli::testing::{program, shell_words};

mod declarations;
mod found;
mod offers;

/// The most examples that a command gives: a pattern to copy, never a manual.
const MOST_EXAMPLES: usize = 3;

/// Answers the words of `line`, which follow the program's name, parted as a shell parts them, as the program would: the status to exit with, and what it printed, as it came.
fn answered(line: &str) -> (u8, String) {
    let words = shell_words(line).unwrap();
    let mut printed = Vec::new();
    let exit = run(&program(), &words, std::io::empty(), &mut printed).unwrap();
    (exit, String::from_utf8(printed).unwrap())
}

/// Returns the command of the list that `asked`, the words after the program's name, runs: the one whose words it is, or opens with before a space.
pub(crate) fn command_of(asked: &str) -> Option<&'static Command> {
    COMMANDS
        .iter()
        .find(|command| asked == command.words || asked.starts_with(&format!("{} ", command.words)))
}

/// Returns whether the program takes `line`, the words after its name, parted as a shell parts them.
pub(crate) fn taken(line: &str) -> bool {
    shell_words(line).is_some_and(|words| takes(&words))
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
        let asked = if line == "firstorder" {
            Some("")
        } else {
            line.strip_prefix("firstorder ")
        };
        if !asked.is_some_and(|asked| command_of(asked).is_some() || taken(asked)) {
            faults.push("what can be run next is no command");
        }
    }
    faults
}

/// Returns the levels of the entries of the listing `said`, in their order.
fn levels(said: &Value) -> Vec<u64> {
    let entries = said["result"]["listed"].as_array().into_iter().flatten();
    entries
        .map(|entry| entry["level"].as_u64().unwrap_or(u64::MAX))
        .collect()
}

/// Returns what is wrong with `short` and `full`, what one listing answers without `--detail full` and with it.
fn misordered(short: &Value, full: &Value) -> Vec<&'static str> {
    let mut faults = Vec::new();
    let (shown, all) = (levels(short), levels(full));
    if shown.len() > Listing::MOST {
        faults.push("the listing holds more entries than its most");
    }
    if !shown.is_sorted() || !all.is_sorted() {
        faults.push("a level is listed before a lower one");
    }
    let entries = |said: &Value| said["result"]["listed"].as_array().cloned();
    let (first, every) = (
        entries(short).unwrap_or_default(),
        entries(full).unwrap_or_default(),
    );
    let next = all.get(shown.len());
    let left_out = all.get(shown.len()..).unwrap_or_default();
    let first_left_out = left_out.iter().take_while(|level| Some(*level) == next);
    let fits = shown.len() + first_left_out.count() <= Listing::MOST;
    if every.get(..first.len()) != Some(first.as_slice()) {
        faults.push("the listing is not the first of what `--detail full` lists");
    } else if shown.is_empty() && !all.is_empty() {
        faults.push("the listing leaves out the lowest level");
    } else if shown.last().is_some() && shown.last() == next {
        faults.push("a level is listed in part");
    } else if next.is_some() && fits {
        faults.push("the listing leaves out a level that would fit");
    }
    let more = |said: &Value| said["result"]["more"].as_u64();
    let left = u64::try_from(all.len().saturating_sub(shown.len())).ok();
    if more(short) != left || more(full) != Some(0) {
        faults.push("the listing miscounts what `--detail full` adds");
    }
    faults
}

/// One listing of the program, as it was run: its line, and what the program answers it with without `--detail full` and with it, each as its exit and what it printed.
struct Run {
    /// The words after the program's name: none for the program's own listing, else a group's.
    line: String,
    /// What it answers without `--detail full`.
    short: (u8, String),
    /// What it answers with `--detail full`.
    full: (u8, String),
}

/// Returns each listing of the program, the program's own first, then each group's that a listing names, as it was run.
fn listings() -> Vec<Run> {
    let mut asked = vec![String::new()];
    let mut found = Vec::new();
    while let Some(line) = asked.pop() {
        let short = answered(&line);
        let full = answered(&format!("{line} --detail full"));
        let said: Value = serde_json::from_str(&full.1).unwrap_or_default();
        let entries = said["result"]["listed"].as_array().into_iter().flatten();
        let groups = entries.filter(|entry| entry.get("commands").is_some());
        asked.extend(groups.filter_map(|entry| entry["words"].as_str().map(str::to_owned)));
        found.push(Run { line, short, full });
    }
    found
}

/// Returns what is wrong with `listed`, the words of each command that a listing lists: a command of the list that none lists, or a command listed that the list lacks.
fn unlisted(listed: &[&str]) -> Vec<&'static str> {
    let mut faults = Vec::new();
    if COMMANDS
        .iter()
        .any(|command| !listed.contains(&command.words))
    {
        faults.push("a command is listed by no listing");
    }
    if listed
        .iter()
        .any(|words| COMMANDS.iter().all(|command| command.words != *words))
    {
        faults.push("a listing lists what is no command");
    }
    faults
}

/// Returns the words of each command that the `--detail full` of each listing of `listings` lists.
fn commands_listed(listings: &[Run]) -> Vec<String> {
    let mut listed = Vec::new();
    for run in listings {
        let said: Value = serde_json::from_str(&run.full.1).unwrap_or_default();
        let entries = said["result"]["listed"].as_array().into_iter().flatten();
        let commands = entries.filter(|entry| entry.get("says").is_some());
        listed.extend(commands.filter_map(|entry| entry["words"].as_str().map(str::to_owned)));
    }
    listed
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
        } else if !taken(example) {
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

/// An example is read as a shell reads it, so that a value of more than one word is given in quotes.
///
/// Scenario: `search`, which takes one word, gives an example of two words in double quotes, in single quotes, in none, and after a quote that is never closed.
///
/// Expected behavior:
/// - the two quoted have no fault;
/// - the other two are lines that the program does not take.
#[test]
fn an_example_is_parted_as_a_shell_parts_it() {
    let untaken = "an example is a line that the program does not take";

    for good in ["search \"open pulls\"", "search 'open pulls'"] {
        assert_eq!(unexampled("search", &[good]), [""; 0], "{good}");
    }
    for wrong in ["search open pulls", "search \"open pulls"] {
        assert_eq!(unexampled("search", &[wrong]), [untaken], "{wrong}");
    }
}

/// Each command of the list answers as every command must.
///
/// Scenario: each command is run by its words alone, and then with two words after them, which it refuses by how many they are, or, where it takes as many, by what they are: neither is a role or a pull, and the two name no command; and then a word is run that is no command.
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

/// The program's listing and each group's list whole levels, the lowest first: the lowest always, and each above it while they fit in `Listing::MOST` entries; and count what `--detail full` adds, and each answers as every command must.
///
/// Scenario: the program is run with no word, and each group that a listing names with its words, each without `--detail full` and with it.
///
/// Expected behavior:
/// - the program's own listing is the first, and each exits 0;
/// - no answer has a fault, and no listing is misordered.
#[test]
fn each_listing_lists_whole_levels_lowest_first_in_twelve() {
    let listings = listings();

    assert_eq!(listings.first().map(|run| run.line.as_str()), Some(""));
    for Run { line, short, full } in &listings {
        assert_eq!((short.0, full.0), (0, 0), "{line}");
        assert_eq!(faults(short.0, &short.1), [""; 0], "{line}");
        assert_eq!(faults(full.0, &full.1), [""; 0], "{line}");
        let short: Value = serde_json::from_str(&short.1).unwrap();
        let full: Value = serde_json::from_str(&full.1).unwrap();
        assert_eq!(misordered(&short, &full), [""; 0], "{line}");
    }
}

/// Returns a listing of `entries`, each its words and its level, a group of one command, that says that `--detail full` adds `more`.
fn planted(entries: &[(&str, u64)], more: u64) -> Value {
    let entries: Vec<Value> = entries
        .iter()
        .map(|(words, level)| json!({"words": words, "level": level, "commands": 1}))
        .collect();
    json!({"ok": true, "result": {"listed": entries, "more": more}})
}

/// The census refuses a listing that breaks one of its rules.
///
/// Scenario: a good pair of listings, `a` and `b` of level 0 and `c` of level 1 without `--detail full`, which adds ten entries `d` of level 2 that would pass twelve, is planted with one fault at a time: thirteen entries of level 0; `c` before the two; no entry at all; `a` alone, which lists level 0 in part; `a` and `b` alone, which leave out the level 1 that would fit; `b` before `a`; and `more` that says 2.
///
/// Expected behavior:
/// - the good pair has no fault;
/// - each plant is refused for its own fault alone.
#[test]
fn a_planted_listing_is_refused() {
    let all: Vec<(&str, u64)> = [("a", 0), ("b", 0), ("c", 1)]
        .into_iter()
        .chain([("d", 2); 10])
        .collect();
    let full = planted(&all, 0);
    assert_eq!(misordered(&planted(&all[..3], 10), &full), [""; 0]);
    let thirteen = planted(&[("a", 0); 13], 0);
    let backwards: Vec<(&str, u64)> = [("c", 1), ("a", 0), ("b", 0)]
        .into_iter()
        .chain([("d", 2); 10])
        .collect();
    let plants = [
        (
            thirteen.clone(),
            thirteen,
            "the listing holds more entries than its most",
        ),
        (
            planted(&backwards[..3], 10),
            planted(&backwards, 0),
            "a level is listed before a lower one",
        ),
        (
            planted(&[], 13),
            full.clone(),
            "the listing leaves out the lowest level",
        ),
        (
            planted(&all[..1], 12),
            full.clone(),
            "a level is listed in part",
        ),
        (
            planted(&all[..2], 11),
            full.clone(),
            "the listing leaves out a level that would fit",
        ),
        (
            planted(&[("b", 0), ("a", 0), ("c", 1)], 10),
            full.clone(),
            "the listing is not the first of what `--detail full` lists",
        ),
        (
            planted(&all[..3], 2),
            full,
            "the listing miscounts what `--detail full` adds",
        ),
    ];
    for (short, full, why) in plants {
        assert_eq!(misordered(&short, &full), [why], "{short}");
    }
}

/// Each command of the list is listed by a listing, a group's or the program's own, and nothing else is listed as a command.
///
/// Scenario: every listing is run with `--detail full`, and the words of each command that it lists are gathered.
///
/// Expected behavior:
/// - the words gathered have no fault.
#[test]
fn each_command_is_listed() {
    let listed = commands_listed(&listings());
    let listed: Vec<&str> = listed.iter().map(String::as_str).collect();

    assert_eq!(unlisted(&listed), [""; 0], "{listed:?}");
}

/// The census refuses a gathering of what the listings list that leaves out a command, or that lists what is no command.
///
/// Scenario: the words gathered from every listing are planted with one fault at a time: the first left out, and `depict` added.
///
/// Expected behavior:
/// - each plant is refused for its own fault alone.
#[test]
fn a_command_that_no_listing_lists_is_refused() {
    let listed = commands_listed(&listings());
    let listed: Vec<&str> = listed.iter().map(String::as_str).collect();
    let planted = [
        (
            listed.get(1..).unwrap_or_default().to_vec(),
            "a command is listed by no listing",
        ),
        (
            [listed.as_slice(), &["depict"]].concat(),
            "a listing lists what is no command",
        ),
    ];
    for (words, why) in planted {
        assert_eq!(unlisted(&words), [why], "{words:?}");
    }
}

/// `--help` after each command's words answers what `describe` with them answers, byte for byte, and each answers as every command must.
///
/// Scenario: each command of the list is asked about by `describe` and its words, and by its words and `--help`.
///
/// Expected behavior:
/// - each exits 0, with no fault, and holds the command asked about;
/// - the two lines printed are the same bytes.
#[test]
fn each_commands_help_is_what_describe_says_of_it() {
    for command in COMMANDS {
        let described = answered(&format!("describe {}", command.words));
        let helped = answered(&format!("{} --help", command.words));

        assert_eq!(described.0, 0, "{}", command.words);
        assert_eq!(faults(described.0, &described.1), [""; 0]);
        let said: Value = serde_json::from_str(&described.1).unwrap();
        assert_eq!(said["result"]["command"]["words"], command.words);
        assert_eq!(helped, described, "{}", command.words);
    }
}
