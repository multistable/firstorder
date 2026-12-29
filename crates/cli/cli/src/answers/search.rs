// SPDX-License-Identifier: Apache-2.0
//! `search`: the commands that fit what a caller wants to do, the best first. Its ranking is the one that a line which names no command finds its closest commands by, so that a caller is told one order.

use wire::{Envelope, Listed, Listing};

use crate::answers::{misread, program};
use crate::commands::{COMMANDS, Command, SEARCH};
use crate::words::{CLOSE, Given, MOST_CLOSE, Unread};

/// How many times more a word of a command's own words counts than one of its sentence.
const OWN: f64 = 2.0;

/// What the shares of a word come to where no command has it, or one close to it, among its own words: less than the one of a word that names a command, so that `another`, which one sentence alone holds, does not outweigh `link`.
const UNNAMED: f64 = 1.0 / 3.0;

/// A command that fits a text, with how well.
struct Fit<'a> {
    /// The command.
    command: &'a Command,
    /// Whether a word of the text is close to one of the command's own words, or to those words joined, and not of its sentence alone.
    named: bool,
    /// How well it fits: the more, the better.
    weight: f64,
}

/// Answers `search` with the commands of the program's list that fit what the line asks for. It offers the program's listing alone to run next, and none that it found: a caller takes a guess that it is offered for a confirmation.
pub(crate) fn answer(given: &Given<'_>) -> Envelope<Listing> {
    let Some(intent) = given.places.first() else {
        return misread(&SEARCH, &Unread::Places(0));
    };
    let next = vec![program()];
    Envelope::answered(&SEARCH.line(), found(COMMANDS, intent), next).with_args(SEARCH.args(given))
}

/// Returns the commands of `list` that fit `intent`, the best first, at most [`Listing::MOST`], and how many it leaves out.
fn found(list: &[Command], intent: &str) -> Listing {
    let fits = ranked(list, intent);
    let more = fits.len().saturating_sub(Listing::MOST);
    let listed = fits.iter().take(Listing::MOST).map(|fit| Listed {
        words: fit.command.words.to_owned(),
        level: fit.command.level,
        says: Some(fit.command.says.to_owned()),
        commands: None,
    });
    Listing {
        listed: listed.collect(),
        more: u32::try_from(more).unwrap_or(u32::MAX),
    }
}

/// Returns the words of the commands of `list` closest to those that open `line`, which should name one, the best first and at most three: those that fit the words before the first flag, as many as a command has at most, by a word of their own; or, where none does, those that fit the first flag so, since a command may be typed as one. The rest of a line is what a command would take, and says nothing of which.
pub(crate) fn nearest(list: &[Command], line: &[&str]) -> Vec<&'static str> {
    let most = list.iter().map(|command| command.words.split(' ').count());
    let opening: Vec<&str> = line
        .iter()
        .take_while(|word| !word.starts_with("--"))
        .take(most.max().unwrap_or_default())
        .copied()
        .collect();
    let named = |text: &str| -> Vec<&'static str> {
        ranked(list, text)
            .iter()
            .filter(|fit| fit.named)
            .take(MOST_CLOSE)
            .map(|fit| fit.command.words)
            .collect()
    };
    let close = named(&opening.join(" "));
    match line.iter().find(|word| word.starts_with("--")) {
        Some(flag) if close.is_empty() => named(flag),
        Some(_) | None => close,
    }
}

/// Returns each command of `list` that fits `text`, the best first; those that fit as well keep the list's order.
///
/// Each word of the text is weighed against each command by the closest of the command's words, or of those words joined, as `cardshow`, [`OWN`] times, or of its sentence's, and its weights are shares of one, or of [`UNNAMED`] where it is close to no command's own word: a word that nearly every command says, as `the`, so tells them apart by little.
fn ranked<'a>(list: &'a [Command], text: &str) -> Vec<Fit<'a>> {
    let told: Vec<_> = list
        .iter()
        .map(|command| {
            let mut own = parts(command.words);
            own.push(own.concat());
            (own, parts(command.says))
        })
        .collect();
    let mut fits: Vec<Fit<'_>> = list
        .iter()
        .map(|command| Fit {
            command,
            named: false,
            weight: 0.0,
        })
        .collect();
    for word in parts(text) {
        let weighed: Vec<(f64, f64)> = told
            .iter()
            .map(|(own, says)| {
                let own = OWN * alike(&word, own);
                (own, own.max(alike(&word, says)))
            })
            .collect();
        let whole: f64 = weighed.iter().map(|(_, weight)| weight).sum();
        let names = weighed.iter().any(|(own, _)| *own > 0.0);
        let shared = if names { 1.0 } else { UNNAMED };
        if whole > 0.0 {
            for (fit, (own, weight)) in fits.iter_mut().zip(weighed) {
                fit.named |= own > 0.0;
                fit.weight += shared * weight / whole;
            }
        }
    }
    fits.retain(|fit| fit.weight > 0.0);
    fits.sort_by(|one, other| other.weight.total_cmp(&one.weight));
    fits
}

/// Returns the words of `text`, in small letters: each run of its letters and digits.
fn parts(text: &str) -> Vec<String> {
    text.split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Returns how alike `word` and the closest of `words` are, from 0 to 1; 0 where none is close. A word is close only where it is more alike than [`CLOSE`], since a command's words are short, and at the bound itself a word of three letters is close to any word of five that holds it.
fn alike(word: &str, words: &[String]) -> f64 {
    words
        .iter()
        .map(|one| strsim::normalized_damerau_levenshtein(one, word))
        .filter(|alike| *alike > CLOSE)
        .fold(0.0, f64::max)
}

#[cfg(test)]
mod tests;
