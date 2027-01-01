// SPDX-License-Identifier: Apache-2.0
//! What came on a card's own pull since it was last told, and whether each thing wakes the card's agent or rides, as law 32 of landing's page says.
//!
//! What stands on the pull, what was told of it, who may write to its repository, the program's login and what the repository requires come as values. So what was told already gives nothing, whoever asks and however often.

use std::collections::{BTreeMap, BTreeSet};

use wire::Time;
use wire::landing::{Account, Commit, Login, StatusName};

use crate::account::ours;
use crate::pulls::on_pull::{Conflict, OnPull, Reviewed, Runs, Word, WordNumber, Wrote};
use crate::statuses::{Standing, standing};

/// What was told of one pull so far. Its default is that of a pull of which nothing was told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Told {
    /// The last commit that was told as red, and no commit before it.
    pub red: Option<Commit>,
    /// The last commit that was told as in conflict, and no commit before it.
    pub conflict: Option<Commit>,
    /// When the newest word (on a pull) that was read was given, whoever gave it.
    pub seen: Option<Time>,
}

/// What came on a pull since it was last told: one news at the least.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Came {
    /// The pull's latest commit, as it was read: the one that is red, or in conflict, where a news says so.
    pub latest: Commit,
    /// Each news, in this order: red, a conflict, the writers' words by their kind, and that others wrote.
    pub news: Vec<News>,
    /// When the newest word (on a pull) that was read was given, whoever gave it, which is what [`Told::seen`] holds from now on.
    pub seen: Option<Time>,
}

/// One news (of a pull). A closed set: each says by itself whether it wakes the card's agent, and none holds what anybody wrote, or who wrote it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    /// Its latest commit is red.
    Red,
    /// It conflicts with its base.
    Conflict,
    /// Writers gave words of this kind, of which the one so numbered is the newest.
    Writer(WordKind, WordNumber),
    /// Others gave words: people who may not write to the repository, bots, or accounts that the forge does not name.
    Others,
}

/// What a word (on a pull) asks of whoever reads it, and what its number is the number of. A closed set, in the order in which the news says them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WordKind {
    /// A review that asks for changes, by its number, with all that it says of lines.
    ChangesAsked,
    /// A review in words alone, by its number.
    Review,
    /// Words in a thread, by the number of the newest comment there.
    Thread,
    /// A comment (on a pull), by its number.
    Comment,
}

impl News {
    /// Returns whether it wakes the card's agent; one that does not rides, until something else sets the agent to work.
    #[must_use]
    pub const fn wakes(self) -> bool {
        match self {
            Self::Red | Self::Writer(_, _) => true,
            Self::Conflict | Self::Others => false,
        }
    }
}

/// Returns the people of whom the forge is asked whether they may write to the pull's repository, before [`came`] judges what stands on it: each person, once, whose word in `on` is new since `told` and would wake the card's agent were they a writer. Never a bot, the program itself, `program`, among them.
#[must_use]
pub fn unsure<'a>(on: &'a OnPull, told: &Told, program: &Login) -> BTreeSet<&'a Login> {
    new(on, told, program)
        .filter_map(|(word, _, _)| person(word))
        .collect()
}

/// Returns what came on a pull since `told`, where `on` stands on it now, or none where nothing did.
///
/// `writers` are the people whom the forge said may write to the repository: a person who is not among them is taken for one who may not, so that one of whom the forge was not asked wakes nobody. `program` is the program's own login. `required` are the named statuses that the repository requires, or none where the policy does not say, and then each that has reported counts.
#[must_use]
pub fn came(
    on: &OnPull,
    told: &Told,
    writers: &BTreeSet<Login>,
    program: &Login,
    required: Option<&[StatusName]>,
) -> Option<Came> {
    let latest = Some(&on.latest);
    let red = told.red.as_ref() != latest && red(&on.runs, required);
    let conflict = told.conflict.as_ref() != latest && on.conflict == Conflict::Yes;
    let mut newest: BTreeMap<WordKind, (Time, WordNumber)> = BTreeMap::new();
    let mut others = false;
    for (word, kind, number) in new(on, told, program) {
        if person(word).is_some_and(|login| writers.contains(login)) {
            let given = (word.at, number);
            let held = newest.entry(kind).or_insert(given);
            *held = given.max(*held);
        } else {
            others = true;
        }
    }
    let news: Vec<News> = red
        .then_some(News::Red)
        .into_iter()
        .chain(conflict.then_some(News::Conflict))
        .chain(
            newest
                .into_iter()
                .map(|(kind, (_, number))| News::Writer(kind, number)),
        )
        .chain(others.then_some(News::Others))
        .collect();
    let given = on.words.iter().map(|word| word.at);
    (!news.is_empty()).then(|| Came {
        latest: on.latest.clone(),
        news,
        seen: given.chain(told.seen).max(),
    })
}

/// Returns each word of `on` that was given after the newest that `told` says was read and that says something to the card's agent, with its kind and the number that the news says; never one of the program's own.
fn new<'a>(
    on: &'a OnPull,
    told: &Told,
    program: &Login,
) -> impl Iterator<Item = (&'a Word, WordKind, WordNumber)> {
    on.words
        .iter()
        .filter(|word| told.seen.is_none_or(|seen| word.at > seen))
        .filter(|word| !word.by.as_ref().is_some_and(|by| ours(by, program)))
        .filter_map(|word| said(word).map(|(kind, number)| (word, kind, number)))
}

/// Returns what `word` says to the card's agent, and the number that says where, or none where it says nothing: an approval, and a review that was taken back, each with nothing in a thread. A review that asks for changes is that, with all that it says of lines, and any other that holds words in a thread is those.
const fn said(word: &Word) -> Option<(WordKind, WordNumber)> {
    match word.wrote {
        Wrote::Comment => Some((WordKind::Comment, word.number)),
        Wrote::Review { said, thread } => match (said, thread) {
            (Reviewed::ChangesAsked, _) => Some((WordKind::ChangesAsked, word.number)),
            (Reviewed::Approved | Reviewed::Words | Reviewed::TakenBack, Some(comment)) => {
                Some((WordKind::Thread, comment))
            }
            (Reviewed::Words, None) => Some((WordKind::Review, word.number)),
            (Reviewed::Approved | Reviewed::TakenBack, None) => None,
        },
    }
}

/// Returns the person who gave `word`; none where a bot did, or an account that the forge does not name.
const fn person(word: &Word) -> Option<&Login> {
    match &word.by {
        Some(Account::Person(login)) => Some(login),
        Some(Account::Bot(_)) | None => None,
    }
}

/// Returns whether a commit with `runs` is red: each named status that counts has ended, as law 1 says where one stands, and one of them failed. Those in `required` count and no other, or each that has reported where there is no such list.
fn red(runs: &Runs, required: Option<&[StatusName]>) -> bool {
    let runs = match runs {
        Runs::All(runs) => runs,
        Runs::TooMany => return false,
    };
    let counts: BTreeSet<&StatusName> = match required {
        Some(required) => required.iter().collect(),
        None => runs.iter().map(|run| &run.name).collect(),
    };
    let mut failed = false;
    for name in counts {
        match standing(name, runs) {
            Standing::Waiting => return false,
            Standing::Failed => failed = true,
            Standing::Passed => {}
        }
    }
    failed
}
