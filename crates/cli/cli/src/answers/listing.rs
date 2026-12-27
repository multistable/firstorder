// SPDX-License-Identifier: Apache-2.0
//! The listing that a line answers where it names a group (of commands), or no word at all: the groups and the commands that open with the line's words, read from the list of commands, the lowest level first.
//!
//! A group is no entry of the list: it is the commands whose words open with the same words and go on with a word that is no flag, and it is told by those words. A command whose words go on with a flag after one word, as `doctor --replay`, stands beside the groups.

use std::ffi::OsString;

use wire::{Envelope, Listed, Listing, NextAction};

use crate::answers::{PROGRAM, unread_by};
use crate::commands::Command;
use crate::words::{Choice, Flag, Form, Given, Places, asks_help, reading};

/// The one value of `--detail`: every entry of the listing.
const FULL: &str = "full";

/// The values of `--detail`.
const DETAIL: Choice = Choice {
    valid: || vec![FULL.to_owned()],
};

/// What a listing takes after its group's words: `--detail full`, or nothing.
const FORM: Form = Form {
    places: Places::These(&[]),
    flags: &[Flag::one_of("--detail", DETAIL)],
    either: None,
};

/// What a listing takes after its group's words, as the fix of a line that its form does not take says it.
const GIVEN: &str = "and at most `--detail full`";

/// A line that asks for a listing: the words of its group, none for the program's own, and the words after them.
pub(crate) struct Asked<'a> {
    /// The group's words, in their order; none where the line asks for the program's.
    group: Vec<&'a str>,
    /// The words after the group's.
    rest: &'a [OsString],
}

/// Returns the listing that `words` ask of `list`: where its words before the first flag are none, or the words of a group of `list`; none where they are some other words, or one of them is no UTF-8 text. The words after them are left to the listing's form, which refuses one that is no text as a command's form does.
pub(crate) fn asked<'a>(list: &[Command], words: &'a [OsString]) -> Option<Asked<'a>> {
    let count = words
        .iter()
        .take_while(|word| !word.as_encoded_bytes().starts_with(b"--"))
        .count();
    let (group, rest) = words.split_at(count);
    let group: Vec<&str> = group
        .iter()
        .map(|word| word.to_str())
        .collect::<Option<_>>()?;
    (group.is_empty() || !entries(list, &group).is_empty()).then_some(Asked { group, rest })
}

/// Returns whether the form of a listing takes the words after `asked`'s group, or they ask for help, as [`asks_help`] says.
pub(crate) fn takes(asked: &Asked<'_>) -> bool {
    reading(&FORM, asked.rest).is_ok() || asks_help(&FORM, asked.rest)
}

/// Answers the listing that `asked` asks of `list`: its entries, every level whole or not at all, the lowest first, and each level above the lowest while they fit in [`Listing::MOST`]; all where `--detail full` is given, and how many it leaves out where it is not. It offers to run each group listed, and `--detail full` where it leaves any out. A line whose words after the group's the listing does not take is refused `usage`, as a command's are; but where they ask for help, as [`asks_help`] says, it is answered as the group's words alone are.
pub(crate) fn answer(list: &[Command], asked: &Asked<'_>) -> Envelope<Listing> {
    let words = asked.group.join(" ");
    let line = if words.is_empty() {
        PROGRAM.to_owned()
    } else {
        format!("{PROGRAM} {words}")
    };
    let named = if words.is_empty() {
        PROGRAM
    } else {
        words.as_str()
    };
    let given = match reading(&FORM, asked.rest) {
        Ok(given) => given,
        Err(_) if asks_help(&FORM, asked.rest) => Given::default(),
        Err(unread) => return unread_by(&line, named, GIVEN, &FORM, &unread),
    };
    let all = entries(list, &asked.group);
    let (listed, more) = if given.value("--detail") == Some(FULL) {
        (all, 0)
    } else {
        shown(all)
    };
    let mut next: Vec<NextAction> = listed
        .iter()
        .filter(|entry| entry.commands.is_some())
        .map(|group| of(&group.words))
        .collect();
    if more > 0 {
        next.push(NextAction::literal(
            &format!("{line} --detail full"),
            "List every one, with those that this listing leaves out.",
        ));
    }
    let listing = Listing {
        listed,
        more: u32::try_from(more).unwrap_or(u32::MAX),
    };
    Envelope::answered(&line, listing, next)
}

/// Returns the program run with no word, as a next action: the one way that a refusal offers its listing.
pub(crate) fn program() -> NextAction {
    NextAction::literal(
        PROGRAM,
        "List the program's groups and commands, the lowest level first.",
    )
}

/// Returns whether `words` are a group's of `list`.
pub(crate) fn holds(list: &[Command], words: &[&str]) -> bool {
    !words.is_empty() && !entries(list, words).is_empty()
}

/// Returns the group of `list` that holds `command`, listed, as a next action; none where the command stands beside the groups.
pub(crate) fn group_of(list: &[Command], command: &Command) -> Option<NextAction> {
    let mut words: Vec<&str> = command.words.split(' ').collect();
    words.pop();
    holds(list, &words).then(|| of(&words.join(" ")))
}

/// Returns the group of the words `words`, listed, as a next action.
pub(crate) fn of(words: &str) -> NextAction {
    NextAction::literal(
        &format!("{PROGRAM} {words}"),
        &format!("List each command of `{words}`, the lowest level first."),
    )
}

/// Returns an entry for each group and each command of `list` whose words open with `group`'s and go on, in the list's order, and then the lowest level first: for a command whose words go on with one word, or one and then a flag, the command, and for those that go on with one word and another that is no flag, the group of their words up to the first, with how many they are and the lowest of their levels.
fn entries(list: &[Command], group: &[&str]) -> Vec<Listed> {
    let mut entries: Vec<Listed> = Vec::new();
    for command in list {
        let own: Vec<&str> = command.words.split(' ').collect();
        let Some((next, after)) = own.strip_prefix(group).and_then(<[&str]>::split_first) else {
            continue;
        };
        if next.starts_with("--") {
            continue;
        }
        if after.first().is_none_or(|word| word.starts_with("--")) {
            entries.push(Listed {
                words: command.words.to_owned(),
                level: command.level,
                says: Some(command.says.to_owned()),
                commands: None,
            });
            continue;
        }
        let words = own.get(..=group.len()).unwrap_or(&own).join(" ");
        let held = entries
            .iter_mut()
            .find(|entry| entry.commands.is_some() && entry.words == words);
        match held {
            Some(entry) => {
                entry.level = entry.level.min(command.level);
                entry.commands = entry.commands.map(|count| count.saturating_add(1));
            }
            None => entries.push(Listed {
                words,
                level: command.level,
                says: None,
                commands: Some(1),
            }),
        }
    }
    entries.sort_by_key(|entry| entry.level);
    entries
}

/// Returns the entries of `all`, which stand the lowest level first, that a listing shows without `--detail full`, and how many it leaves out: the lowest level whole, and each level above it, whole, while they fit in [`Listing::MOST`].
fn shown(mut all: Vec<Listed>) -> (Vec<Listed>, usize) {
    let mut count = 0;
    while let Some(level) = all.get(count).map(|entry| entry.level) {
        let whole = all
            .iter()
            .skip(count)
            .take_while(|entry| entry.level == level)
            .count();
        if count > 0 && count + whole > Listing::MOST {
            break;
        }
        count += whole;
    }
    let left = all.split_off(count);
    (all, left.len())
}

#[cfg(test)]
mod tests;
