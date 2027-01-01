// SPDX-License-Identifier: Apache-2.0
//! The page that teaches an agent the board, as `skill show` gives it, held to the program: it says whom it is for, whether a person or a turn started the agent; it names no line that the program does not take, and none that is not the agent's to run; it says what is a person's to do; each refusal that the program publishes has its move; and it is short enough to be read whole.

use std::collections::BTreeSet;

use client::TOKEN_FILE_VARIABLE;
use serde_json::json;
use wire::{Code, Level};

use firstorder_cli::testing::{answered_json, program, words};

use crate::census::{command_of, taken};

/// The commands of a level that an agent at work meets by which a yes is given, a card is moved past one, or a card is ended, each with the words by which the page says, under `Never yours`, that it is a person's. The page never gives a line of them. The board refuses an agent at a laptop some of what they do, and the rest it takes, so that the page alone holds the agent back.
const A_PERSONS: [(&str, &str); 4] = [
    ("card answer", "answering an ask put to a person"),
    ("card close", "closing one"),
    ("card move", "moving a card"),
    ("card waive", "waiving its check"),
];

/// The command that sets a check, which is its setter's, so that the page never names it.
const ITS_SETTERS: &str = "card check";

/// What the page says, under which of its headings, so that an agent waits for its person's word, where the board refuses nothing: that a request to work on a card is no word to take one that nobody accepted, that an agent may be on or that was put aside, and that no card is moved or ended without one.
const WAITS: [(&str, &str); 2] = [
    ("Take it", "Being asked to work on it is not that word."),
    (
        "Say what you did",
        "moving one to another column, or closing it, waits for your person's word.",
    ),
];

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

/// Returns what `page` says under `heading`, up to its next heading; nothing where it has no such heading.
fn section<'a>(page: &'a str, heading: &str) -> &'a str {
    let (_, section) = page
        .split_once(&format!("\n## {heading}\n"))
        .unwrap_or_default();
    section
        .split_once("\n## ")
        .map_or(section, |(section, _)| section)
}

/// Returns the words by which the page owes an agent to say what is a person's, or where it waits for one's word, and which `page` lacks under their heading.
fn unsaid(page: &str) -> Vec<&'static str> {
    let persons = A_PERSONS.map(|(_, words)| ("Never yours", words));
    let owed = WAITS.into_iter().chain(persons);
    owed.filter(|(heading, words)| !section(page, heading).contains(words))
        .map(|(_, words)| words)
        .collect()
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
    let persons = A_PERSONS.iter().any(|(words, _)| *words == command.words);
    if persons || command.words == ITS_SETTERS {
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

/// Returns `value`, a class of refusals, as the published language writes it.
fn written(value: &impl serde::Serialize) -> String {
    json!(value).as_str().unwrap().to_owned()
}

/// Returns the class of each published code for which `page` gives no move, or more than one: a move is an item of the section on a refused command, and says before its colon whose it is.
fn moveless(page: &str) -> BTreeSet<String> {
    let section = section(page, "When a command is refused");
    let items = section.lines().filter_map(|line| line.strip_prefix("- "));
    let whose: Vec<&str> = items
        .filter_map(|item| item.split_once(": "))
        .map(|(whose, _)| whose)
        .collect();
    let owed = Code::ALL.iter().map(|code| written(&code.class()));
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
/// - the page holds `firstorder card take ABC-1` in a code block, and a line of `card proof` in another, and names `firstorder card comment` in a sentence, so that lines of both sorts were read.
#[test]
fn every_line_of_the_page_is_one_that_the_program_takes() {
    let page = page();

    assert_eq!(wrong_lines(&page), [""; 0]);
    assert!(page.contains("\n```\nfirstorder card take ABC-1\n```\n"));
    assert!(page.contains("\n```\nfirstorder card proof ABC-1 --entries '[{"));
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

/// The page says what is a person's to do, and where an agent waits for one's word, since the board refuses an agent at a laptop little of it.
///
/// Scenario: the page is read, under its headings, for the words on each command by which a yes is given, a card is moved past one, or a card is ended; for the sentence that a request to work on a card is no word to take it where the page has the agent wait; and for the one on moving a card and closing one.
///
/// Expected behavior:
/// - none of the words is missing, and each command that they are said of is one that the program has.
#[test]
fn the_page_says_what_is_a_persons() {
    assert_eq!(unsaid(&page()), [""; 0]);
    for (words, _) in A_PERSONS {
        assert_eq!(command_of(words).map(|command| command.words), Some(words));
    }
}

/// The page says, before its first heading, how an agent knows whether a person or a turn started it, and what each is told of whose act it makes: by the variable that the program itself reads.
///
/// Scenario: the page is read from its title to its first heading, and for its words on a card that the program holds no more.
///
/// Expected behavior:
/// - it says of an agent that a person started that the board keeps what it does as theirs;
/// - and then, where the variable that names the file of a turn's token is set, that a turn started it, that what it does is the turn's, that it takes no card and hands none back, and that it reads its card alone;
/// - and, where it has an agent look at who holds the card, that a turn whose card the program holds no more sends nothing more, since each of its commands is refused from then on.
#[test]
fn the_page_says_whom_it_is_for() {
    let page = page();
    let once_taken = "a turn, once it is not `program`, sends nothing more.";
    assert!(page.contains(once_taken), "{once_taken}");
    let (_, opens) = page.split_once("\n# Using the board\n").unwrap();
    let (opens, _) = opens.split_once("\n## ").unwrap();

    let (persons, turns) = opens
        .split_once(&format!("**Where `{TOKEN_FILE_VARIABLE}` is set"))
        .unwrap();
    assert!(persons.contains("the board keeps what you do as theirs"));
    for words in [
        "a turn started you instead,** and what you do is kept as the turn's.",
        "take none, hand none back, and for `ABC-1` write its id.",
        "`card show` is your one read.",
    ] {
        assert!(turns.contains(words), "{words}");
    }
}

/// Words that keep an agent from what is a person's are found missing, wherever else the page may say them.
///
/// Scenario: the page with each of those words taken out, one at a time; and the page with its last heading renamed, under which it says what is never an agent's.
///
/// Expected behavior:
/// - each time, the words that are gone are found, and no other;
/// - under the renamed heading, the words on every command are.
#[test]
fn planted_silence_on_what_is_a_persons_is_found() {
    let page = page();
    let persons = A_PERSONS.map(|(_, words)| words);

    for words in WAITS.map(|(_, words)| words).into_iter().chain(persons) {
        assert_eq!(unsaid(&planted(&page, words, "")), [words]);
    }

    let renamed = planted(&page, "\n## Never yours\n", "\n## Yours\n");
    assert_eq!(unsaid(&renamed), persons);
}

/// The page gives one move to every refusal that the program publishes, by its class.
///
/// Scenario: the class of each published code is looked for in the page's section on a refused command.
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
/// - each time, the classes of the item that is gone are found, and no other;
/// - `conflict`, which has two moves, is found.
#[test]
fn a_planted_gap_in_the_moves_is_found() {
    let page = page();
    let items: [(&str, &[&str]); 5] = [
        (
            "- `usage`, `invalid`, `not_found`: ",
            &["invalid", "not_found", "usage"],
        ),
        ("- `transient`: ", &["transient"]),
        ("- `conflict`: ", &["conflict"]),
        ("- `forbidden`: ", &["forbidden"]),
        (
            "- `unauthenticated`, `bug`, or the same refusal twice: ",
            &["bug", "unauthenticated"],
        ),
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
