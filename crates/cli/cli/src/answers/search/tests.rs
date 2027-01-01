// SPDX-License-Identifier: Apache-2.0
//! The ranking of the commands, over the program's list and over lists of the tests' own.

use wire::{Level, Listing};

use super::{ASKING, OURS, Said, found, nearest};
use crate::commands::{COMMANDS, Command, DEV_CASES};

/// Returns the words of the commands of the program's list that fit `intent`, the best first.
fn fitting(intent: &str) -> Vec<String> {
    let listing = found(&OURS, intent);
    listing
        .listed
        .into_iter()
        .map(|entry| entry.words)
        .collect()
}

/// A search gives first the command that does what the caller wants, a letter wrong or not, in capitals or not, whatever other words the intent holds, and nothing where no command fits.
///
/// Scenario: the program's list is searched for twenty-three intents: twenty in a command's words or its sentence's, two of them the same with a letter wrong, one the same in capitals, and one, `edit a card`, that another command, `card edit-comment`, fits as well; and three that name a card's command by both its words, beside words that another command's sentence alone holds, as `another` and `pull` or `want`. Then it is searched for a word that is close to none, and for no word at all.
///
/// Expected behavior:
/// - `move a card`, `moev a card` and `MOVE A CARD` give `card move` first; `read the policy` and `read the polcy` give `policy check` first; `serve the API` gives `serve` first; `set the owner of a card` gives `card assign` first; `comment on a card` gives `card comment` first, and `withdraw a comment` `card withdraw-comment`; and `edit a card` gives `card edit` first, which the list tells before `card edit-comment`; `tag a card`, `untag a card`, `pause a card`, `resume a card` and `unlink a card` each give the command of that word first, near as two of them are to another's; and `ask a person on a card` gives `card ask` first, `answer an ask` `card answer`, `withdraw an ask` `card withdraw-ask`, `split a card into pieces` `card split`, and `why does a card wait` `card why`;
/// - `link a card to another card` and `link a card to a pull request` give `card link` first, and `I want to show a card` gives `card show` first;
/// - the word that is close to none, and no word, give nothing, and leave nothing out.
#[test]
fn a_search_gives_first_what_the_caller_wants() {
    for (intent, first) in [
        ("move a card", "card move"),
        ("moev a card", "card move"),
        ("MOVE A CARD", "card move"),
        ("read the policy", "policy check"),
        ("read the polcy", "policy check"),
        ("serve the API", "serve"),
        ("set the owner of a card", "card assign"),
        ("comment on a card", "card comment"),
        ("withdraw a comment", "card withdraw-comment"),
        ("edit a card", "card edit"),
        ("tag a card", "card tag"),
        ("untag a card", "card untag"),
        ("pause a card", "card pause"),
        ("resume a card", "card resume"),
        ("unlink a card", "card unlink"),
        ("ask a person on a card", "card ask"),
        ("answer an ask", "card answer"),
        ("withdraw an ask", "card withdraw-ask"),
        ("split a card into pieces", "card split"),
        ("why does a card wait", "card why"),
        ("link a card to another card", "card link"),
        ("link a card to a pull request", "card link"),
        ("I want to show a card", "card show"),
    ] {
        let fitting = fitting(intent);
        assert_eq!(
            fitting.first().map(String::as_str),
            Some(first),
            "{intent}: {fitting:?}"
        );
    }
    for intent in ["xyzzyxyzzy", ""] {
        let listing = found(&OURS, intent);
        assert_eq!((listing.listed.len(), listing.more), (0, 0), "{intent}");
    }
}

/// A word by which a caller asks, as `want`, weighs nothing, and is no word that a caller may mean a command by: no command of the program has it, or one close to it, among its own words.
///
/// Scenario: the program's list is searched for each word of the short list alone, and for `I want to close a card` and `to close a card`; and each word is weighed against the list as any other would be.
///
/// Expected behavior:
/// - none of them alone finds a command, though the sentence of `search` says `want`;
/// - the two intents find the same commands, in one order;
/// - none is close to a command's own word.
#[test]
fn a_word_by_which_a_caller_asks_weighs_nothing() {
    for word in ASKING {
        let named: Vec<&str> = OURS
            .weighed(word)
            .into_iter()
            .filter(|(_, (named, _))| *named)
            .map(|(place, _)| COMMANDS[place].words)
            .collect();
        assert_eq!(fitting(word), [""; 0], "{word}");
        assert_eq!(named, [""; 0], "{word}");
    }
    assert!(ASKING.contains(&"want") && !OURS.weighed("want").is_empty());
    assert_eq!(
        fitting("I want to close a card"),
        fitting("to close a card")
    );
}

/// A search lists twelve commands at most, whatever their levels, and counts the others that fit.
///
/// Scenario: a list of the test's own holds thirteen commands of level 3 whose sentences say `gather`, one whose own word it is, listed last and of level 0, and one that says nothing of it; the list is searched for `gather`.
///
/// Expected behavior:
/// - twelve are listed, the one whose own word it is first, and `more` is 2: the one that says nothing of it is not counted.
#[test]
fn a_search_lists_twelve_at_most_and_counts_the_rest() {
    let of = |words, says, level| Command {
        words,
        says,
        level,
        ..DEV_CASES
    };
    let mut list = vec![of("silent", "Say nothing.", Level::Zero)];
    list.extend((0..13).map(|_| of("planted", "Gather nothing.", Level::Three)));
    list.push(of("gather", "Answer nothing.", Level::Zero));

    let listing = found(&Said::by(&list), "gather");

    assert_eq!(listing.listed.len(), Listing::MOST);
    assert_eq!(listing.listed[0].words, "gather");
    assert_eq!(listing.more, 2);
}

/// A word that every command says tells them apart by little, though it is a command's own: a word that one command alone says outweighs it.
///
/// Scenario: a list of the test's own holds `common`, whose own word it is, two commands whose sentences say `common`, and, last, one whose sentence says both `common` and `rare`; the list is searched for `common rare`.
///
/// Expected behavior:
/// - the last, which alone says `rare`, is listed first, and `common` after it.
#[test]
fn a_word_that_every_command_says_tells_them_apart_by_little() {
    let of = |words, says| Command {
        words,
        says,
        ..DEV_CASES
    };
    let list = [
        of("common", "Say nothing."),
        of("one", "Say what is common."),
        of("two", "Say what is common."),
        of("three", "Say what is common and rare."),
    ];

    let listing = found(&Said::by(&list), "common rare");

    let first: Vec<&str> = listing
        .listed
        .iter()
        .take(2)
        .map(|entry| entry.words.as_str())
        .collect();
    assert_eq!(first, ["three", "common"]);
}

/// The closest commands of a line that names none are found by the words that should name one, so that a misspelt group finds its commands, and so does a command typed with no space; and nothing else of the line is weighed.
///
/// Scenario: the closest commands are asked of `crd`, alone and before the flag `--policy`, of `crad shwo`, of `cardshow`, `cardlink`, `policycheck` and `devread`, of `card shwo policy`, of `docter --replay`, of a line whose body says `policy`, and of a word that only a sentence holds, `forge`.
///
/// Expected behavior:
/// - `crd` finds three commands of `card`, and the same three before `--policy`, since a flag names no command; `crad shwo` finds `card show` first;
/// - each of the four typed with no space finds its command first;
/// - `card shwo policy` finds what `card shwo` finds, since no command has a third word;
/// - `docter --replay` finds none, though `dev replay` is a command, since a flag names none;
/// - `card crate --body policy` finds `card create` first, and nothing of `policy`;
/// - `forge` finds none, since no command's own word is more alike to it than the bound, and `org` stands exactly at it.
#[test]
fn a_misspelt_group_finds_its_commands() {
    let group = nearest(COMMANDS, &["crd"]);
    let created = nearest(COMMANDS, &["card", "crate", "--body", "policy"]);

    assert_eq!(nearest(COMMANDS, &["crd", "--policy"]), group);
    assert_eq!(
        nearest(COMMANDS, &["card", "shwo", "policy"]),
        nearest(COMMANDS, &["card", "shwo"])
    );

    assert_eq!(group.len(), 3);
    assert!(
        group.iter().all(|words| words.starts_with("card ")),
        "{group:?}"
    );
    assert_eq!(nearest(COMMANDS, &["crad", "shwo"])[0], "card show");
    for (joined, words) in [
        ("cardshow", "card show"),
        ("cardlink", "card link"),
        ("policycheck", "policy check"),
        ("devread", "dev read"),
    ] {
        let close = nearest(COMMANDS, &[joined]);
        assert_eq!(close.first(), Some(&words), "{joined}: {close:?}");
    }
    assert_eq!(
        nearest(COMMANDS, &["docter", "--replay"]),
        Vec::<&str>::new()
    );
    assert_eq!(created[0], "card create");
    assert!(!created.contains(&"policy check"), "{created:?}");
    assert_eq!(nearest(COMMANDS, &["forge"]), Vec::<&str>::new());
}
