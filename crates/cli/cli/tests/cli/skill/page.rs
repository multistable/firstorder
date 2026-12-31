// SPDX-License-Identifier: Apache-2.0
//! The page that teaches an agent the board, as `skill show` gives it, held to the program: it names no line that the program does not take, and none that is not the agent's to run; each refusal that the program publishes has its move; and it is short enough to be read whole.

use std::collections::BTreeSet;

use serde_json::json;
use wire::{Code, Level};

use firstorder_cli::testing::{answered_json, program, words};

use crate::census::{command_of, taken};

/// The commands that the page never names, though an agent at work meets their level: those that give a yes, or that end a card, which are a person's, and the one that sets a check, which is its setter's.
const NOT_ITS_OWN: [&str; 5] = [
    "card answer",
    "card check",
    "card close",
    "card move",
    "card waive",
];

/// The codes whose move is not their class's, so that the page names each by itself.
const BY_NAME: [Code; 2] = [Code::Taken, Code::NotLive];

/// The most words that the page holds, its opening lines among them: an agent reads it whole before it works.
const MOST_WORDS: usize = 900;

/// Returns the page as `skill show` gives it.
fn page() -> String {
    let line = words("skill show using-the-board");
    let (_, said) = answered_json(&program(), &line, std::io::empty()).unwrap();
    said["result"]["text"].as_str().unwrap().to_owned()
}

/// Returns `page` with `from`, which it holds, changed to `to`, once.
fn planted(page: &str, from: &str, to: &str) -> String {
    assert!(page.contains(from), "the page holds {from:?}");
    page.replacen(from, to, 1)
}

/// Where a page says a line.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Said {
    /// In a code block, for an agent to run as it stands, with its own words in the place of the example's.
    InABlock,
    /// In a sentence, between backticks, where a command may be named by its words alone.
    InASentence,
}

/// Returns what is wrong with `line`, which a page says where `said` says: none where the program takes it, or a sentence names a command by its words alone, and the command is the agent's own to run and of a level that an agent at work meets.
fn wrong(line: &str, said: Said) -> Option<String> {
    let Some(line) = line.strip_prefix("firstorder ") else {
        return Some(format!("`{line}` runs another program"));
    };
    let Some(command) = command_of(line) else {
        return Some(format!("`{line}` names no command"));
    };
    let named = said == Said::InASentence && line == command.words;
    if !(named || taken(line)) {
        return Some(format!("`{line}` is no line that the program takes"));
    }
    if NOT_ITS_OWN.contains(&command.words) {
        return Some(format!("`{line}` is not the agent's to run"));
    }
    match command.level {
        Level::Zero | Level::One => None,
        Level::Two | Level::Three => Some(format!("`{line}` is of no level of an agent at work")),
    }
}

/// Returns what is wrong with each line that `page` holds in a code block, and with each that it says in a sentence, between backticks, and that begins with the program's name.
fn wrong_lines(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (index, part) in page.split("```").enumerate() {
        if index % 2 == 1 {
            let lines = part.lines().filter(|line| !line.is_empty());
            found.extend(lines.filter_map(|line| wrong(line, Said::InABlock)));
        } else {
            let spans = part.split('`').skip(1).step_by(2);
            let lines = spans.filter(|span| span.starts_with("firstorder "));
            found.extend(lines.filter_map(|line| wrong(line, Said::InASentence)));
        }
    }
    found
}

/// Returns `value`, a code or a class, as the published language writes it.
fn written(value: &impl serde::Serialize) -> String {
    json!(value).as_str().unwrap().to_owned()
}

/// Returns the class of each published code, or the code itself where its move is its own, for which `page` gives no move, or more than one: a move is an item of the section on a refused command, and says before its colon whose it is.
fn moveless(page: &str) -> BTreeSet<String> {
    let (_, section) = page
        .split_once("\n## When a command is refused\n")
        .unwrap_or_default();
    let section = section
        .split_once("\n## ")
        .map_or(section, |(section, _)| section);
    let items = section.lines().filter_map(|line| line.strip_prefix("- "));
    let whose: Vec<&str> = items
        .filter_map(|item| item.split_once(": "))
        .map(|(whose, _)| whose)
        .collect();
    let owed = Code::ALL.iter().map(|code| {
        if BY_NAME.contains(code) {
            written(code)
        } else {
            written(&code.class())
        }
    });
    owed.filter(|owed| {
        let named = format!("`{owed}`");
        whose.iter().filter(|whose| whose.contains(&named)).count() != 1
    })
    .collect()
}

/// Returns whether `page` is short enough to be read whole.
fn fits(page: &str) -> bool {
    page.split_whitespace().count() <= MOST_WORDS
}

/// Every line that the page tells an agent to run is one that the program takes, and is the agent's own to run.
///
/// Scenario: the page is read for the lines of its code blocks, and for the commands that its sentences name.
///
/// Expected behavior:
/// - nothing is wrong with any of them;
/// - the page holds `firstorder card take ABC-1` in a code block and names `firstorder card comment` in a sentence, so that lines of both sorts were read.
#[test]
fn every_line_of_the_page_is_one_that_the_program_takes() {
    let page = page();

    assert_eq!(wrong_lines(&page), [""; 0]);
    assert!(page.contains("\n```\nfirstorder card take ABC-1\n```\n"));
    assert!(page.contains(" `firstorder card comment` is"));
}

/// A line that an agent cannot run, or that is not its own to run, is found in the page.
///
/// Scenario: seven pages, each the page with one line changed: in a code block, a command misspelt, one without the card that it takes, one that moves a card, one that reads the feed, whose level is 2, and a line of another program; and in a sentence, a command misspelt and one that waives a check.
///
/// Expected behavior:
/// - each page has the one fault that was planted in it, named by its line.
#[test]
fn a_planted_line_that_an_agent_cannot_or_may_not_run_is_found() {
    let page = page();
    let take = "\nfirstorder card take ABC-1\n";
    let comment = "`firstorder card comment`";
    let plants = [
        (
            take,
            "\nfirstorder card tke ABC-1\n",
            "`card tke ABC-1` names no command",
        ),
        (
            take,
            "\nfirstorder card take\n",
            "`card take` is no line that the program takes",
        ),
        (
            take,
            "\nfirstorder card move ABC-1 working\n",
            "`card move ABC-1 working` is not the agent's to run",
        ),
        (
            take,
            "\nfirstorder feed\n",
            "`feed` is of no level of an agent at work",
        ),
        (take, "\ngit push\n", "`git push` runs another program"),
        (
            comment,
            "`firstorder card coment`",
            "`card coment` names no command",
        ),
        (
            comment,
            "`firstorder card waive`",
            "`card waive` is not the agent's to run",
        ),
    ];

    for (from, to, wrong) in plants {
        assert_eq!(wrong_lines(&planted(&page, from, to)), [wrong]);
    }
}

/// The page gives one move to every refusal that the program publishes: its class's, or its own where the page names it by its code.
///
/// Scenario: each published code is looked for in the page's section on a refused command: `taken` and `not_live` by themselves, and every other by its class.
///
/// Expected behavior:
/// - none lacks a move, and none has two.
#[test]
fn every_published_refusal_has_its_move() {
    assert_eq!(moveless(&page()), BTreeSet::new());
}

/// A class of refusal whose move is gone from the page, or that has two, is found.
///
/// Scenario: the page with each item of its section on a refused command taken out, one at a time; then the page whose item of `transient` names `conflict` too, which has an item of its own.
///
/// Expected behavior:
/// - each time, the classes and the codes of the item that is gone are found, and no other;
/// - `conflict`, which has two moves, is found.
#[test]
fn a_planted_gap_in_the_moves_is_found() {
    let page = page();
    let items: [(&str, &[&str]); 6] = [
        (
            "- `usage`, `invalid`, `not_found`: ",
            &["invalid", "not_found", "usage"],
        ),
        ("- `transient`: ", &["transient"]),
        ("- `conflict`: ", &["conflict"]),
        ("- `forbidden`: ", &["forbidden"]),
        (
            "- `unauthenticated`, and the codes `taken` and `not_live`: ",
            &["not_live", "taken", "unauthenticated"],
        ),
        ("- `bug`, or the same refusal twice: ", &["bug"]),
    ];

    for (item, owed) in items {
        let kept = page.lines().filter(|line| !line.starts_with(item));
        let without = kept.collect::<Vec<_>>().join("\n");
        let owed = owed.iter().map(|owed| (*owed).to_owned()).collect();
        assert_eq!(moveless(&without), owed, "{item}");
    }

    let twice = planted(&page, "- `transient`: ", "- `transient`, `conflict`: ");
    assert_eq!(moveless(&twice), BTreeSet::from(["conflict".to_owned()]));
}

/// The page is short enough for an agent to read whole before it works.
///
/// Scenario: the page is counted in words, its opening lines among them; then the page with words added up to 900, and with one more.
///
/// Expected behavior:
/// - the page fits, and so does the one of 900 words;
/// - the one of 901 does not.
#[test]
fn the_page_holds_nine_hundred_words_at_most() {
    let page = page();
    let room = MOST_WORDS.saturating_sub(page.split_whitespace().count());
    let full = format!("{page}{}", "word ".repeat(room));

    assert!(fits(&page), "{} words", page.split_whitespace().count());
    assert!(fits(&full));
    assert!(!fits(&format!("{full}word")));
}
