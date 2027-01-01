// SPDX-License-Identifier: Apache-2.0
//! `search`: the commands that fit what a caller wants to do, the best first. Its ranking is the one that a line which names no command finds its closest commands by, so that a caller is told one order.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use wire::{Envelope, Listed, Listing};

use crate::answers::{misread, program};
use crate::commands::{COMMANDS, Command, SEARCH};
use crate::words::{CLOSE, Given, MOST_CLOSE, Unread};

/// How many times more a word of a command's own words counts than one of its sentence.
const OWN: f64 = 2.0;

/// What the shares of a word come to where no command has it, or one close to it, among its own words: less than the one of a word that names a command, so that `another`, which one sentence alone holds, does not outweigh `link`.
const UNNAMED: f64 = 1.0 / 3.0;

/// The words that weigh nothing: those by which a caller asks, which say nothing of what for. None is close to a word of a command's own, as the test of the list holds: `need`, which a misspelt `feed` may be, and `how`, which a misspelt `show` may be, are weighed.
const ASKING: &[&str] = &[
    "can", "i", "like", "me", "my", "please", "want", "wish", "would",
];

/// What the program's own list says, read once however many times it is searched.
static OURS: LazyLock<Said<'static>> = LazyLock::new(|| Said::by(COMMANDS));

/// What the commands of a list say: each word once, with who says it, so that a word that is looked for is compared with it once, however many commands say it.
struct Said<'a> {
    /// The commands.
    list: &'a [Command],
    /// Each word that a command says, with the place in the list of each that does, and whether it is one of that command's own words, or those words joined, as `cardshow`, and not of its sentence alone.
    words: BTreeMap<String, BTreeMap<usize, bool>>,
}

impl<'a> Said<'a> {
    /// Returns what the commands of `list` say.
    fn by(list: &'a [Command]) -> Self {
        let mut words = BTreeMap::<String, BTreeMap<usize, bool>>::new();
        for (place, command) in list.iter().enumerate() {
            for word in parts(command.says) {
                words.entry(word).or_default().insert(place, false);
            }
            let own = parts(command.words);
            let joined = own.concat();
            for word in own.into_iter().chain([joined]) {
                words.entry(word).or_default().insert(place, true);
            }
        }
        Self { list, words }
    }

    /// Returns how well `word` fits each command that says a word close to it, by the command's place in the list, and whether that word is one of its own: by the closest of the command's words, or of those words joined, [`OWN`] times, or of its sentence's.
    fn weighed(&self, word: &str) -> BTreeMap<usize, (bool, f64)> {
        let mut weighed = BTreeMap::<usize, (bool, f64)>::new();
        for (one, sayers) in &self.words {
            let Some(alike) = alike(word, one) else {
                continue;
            };
            for (place, own) in sayers {
                let (named, weight) = weighed.entry(*place).or_default();
                *named |= own;
                *weight = weight.max(if *own { OWN * alike } else { alike });
            }
        }
        weighed
    }
}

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
    Envelope::answered(&SEARCH.line(), found(&OURS, intent), next).with_args(SEARCH.args(given))
}

/// Returns the commands of `said` that fit `intent`, the best first, at most [`Listing::MOST`], and how many it leaves out.
fn found(said: &Said<'_>, intent: &str) -> Listing {
    let fits = ranked(said, intent);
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

/// Returns the words of the commands of `list` closest to those that open `line`, which should name one, the best first and at most three: those that fit the words before the first flag, as many as a command has at most, by a word of their own. The rest of a line is what a command would take, and says nothing of which.
pub(crate) fn nearest(list: &[Command], line: &[&str]) -> Vec<&'static str> {
    let most = list.iter().map(|command| command.words.split(' ').count());
    let opening: Vec<&str> = line
        .iter()
        .take_while(|word| !word.starts_with("--"))
        .take(most.max().unwrap_or_default())
        .copied()
        .collect();
    ranked(&Said::by(list), &opening.join(" "))
        .iter()
        .filter(|fit| fit.named)
        .take(MOST_CLOSE)
        .map(|fit| fit.command.words)
        .collect()
}

/// Returns each command of `said` that fits `text`, the best first; those that fit as well keep the list's order.
///
/// Each word of the text but those of [`ASKING`] is weighed against each command, as [`Said::weighed`] says, and its weights are shares of one, or of [`UNNAMED`] where it is close to no command's own word: a word that nearly every command says, as `the`, so tells them apart by little.
fn ranked<'a>(said: &Said<'a>, text: &str) -> Vec<Fit<'a>> {
    let mut fits: Vec<Fit<'_>> = said
        .list
        .iter()
        .map(|command| Fit {
            command,
            named: false,
            weight: 0.0,
        })
        .collect();
    for word in parts(text) {
        if ASKING.contains(&word.as_str()) {
            continue;
        }
        let weighed = said.weighed(&word);
        let whole: f64 = weighed.values().map(|(_, weight)| weight).sum();
        let names = weighed.values().any(|(named, _)| *named);
        let shared = if names { 1.0 } else { UNNAMED };
        for (place, (named, weight)) in weighed {
            if let Some(fit) = fits.get_mut(place) {
                fit.named |= named;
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

/// Returns how alike `word` and `one` are, up to 1, where they are close; none where they are not. A word is close only where it is more alike than [`CLOSE`], since a command's words are short, and at the bound itself a word of three letters is close to any word of five that holds it.
fn alike(word: &str, one: &str) -> Option<f64> {
    let alike = strsim::normalized_damerau_levenshtein(one, word);
    (alike > CLOSE).then_some(alike)
}

#[cfg(test)]
mod tests;
