// SPDX-License-Identifier: Apache-2.0
//! Whether a push to one branch starts a workflow, as law 20 of landing's page states: the filter by which a workflow names branches, and the patterns that it names them by.
//!
//! A pattern is judged only as far as what the forge states of it settles. Two things it leaves open: whether `**/` also stands for no folder at all, and whether a pattern heeds the case of letters. So a pattern is read narrowly and widely, and judged where both readings agree. Every other pattern that cannot be read is not judged, and never guessed at.

use std::iter::Peekable;
use std::str::Chars;

use wire::landing::BranchName;

/// Which branches a workflow that pushes start names, so that a push to one of them starts it. It answers by the branches alone: the files that a push changes, by which a workflow may narrow its starts further, are not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BranchFilter {
    /// It names no branch and no tag, and so a push to any branch starts it.
    Every,
    /// The branches of these patterns alone, taken in their order: a branch is let through where the last pattern that matches it does not negate.
    Only(Vec<BranchPattern>),
    /// Every branch but those of these patterns.
    AllBut(Vec<BranchPattern>),
    /// No branch: it names tags alone.
    NoBranch,
    /// It names branches in no form that the program reads.
    Unread,
}

/// A pattern (of a branch), as a workflow writes it: any text but the empty one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BranchPattern(String);

/// Whether a push to a branch starts a workflow. In the order in which one answer gives way to another: of several starts of one workflow, the greatest of their answers is the workflow's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    /// It does not.
    NotReached,
    /// It could not be judged.
    NotJudged,
    /// It does.
    Reached,
}

impl BranchFilter {
    /// Returns whether a push to `branch` is let through. Not judged where a pattern of it cannot be judged for that branch, where it holds no pattern, where every pattern of [`BranchFilter::Only`] negates, and where one of [`BranchFilter::AllBut`] does.
    #[must_use]
    pub fn reaches(&self, branch: &BranchName) -> Reach {
        let through = match self {
            Self::Every => Some(true),
            Self::Only(patterns) => only(patterns, branch),
            Self::AllBut(patterns) => all_but(patterns, branch),
            Self::NoBranch => Some(false),
            Self::Unread => None,
        };
        match through {
            Some(true) => Reach::Reached,
            Some(false) => Reach::NotReached,
            None => Reach::NotJudged,
        }
    }
}

/// Returns whether the last of `patterns` that matches `branch` lets it through, none where that cannot be judged.
fn only(patterns: &[BranchPattern], branch: &BranchName) -> Option<bool> {
    let judged = judged(patterns, branch)?;
    let last = judged.iter().rev().find(|pattern| pattern.matches);
    judged
        .iter()
        .any(|pattern| !pattern.negates)
        .then(|| last.is_some_and(|pattern| !pattern.negates))
}

/// Returns whether none of `patterns` matches `branch`, none where that cannot be judged.
fn all_but(patterns: &[BranchPattern], branch: &BranchName) -> Option<bool> {
    let judged = judged(patterns, branch)?;
    let plain = !judged.is_empty() && judged.iter().all(|pattern| !pattern.negates);
    plain.then(|| !judged.iter().any(|pattern| pattern.matches))
}

/// A pattern, judged for one branch.
struct Judged {
    /// Whether it opens with `!`, and so takes away what it matches.
    negates: bool,
    /// Whether it matches the branch.
    matches: bool,
}

/// Returns each of `patterns` judged for `branch`, none where one of them cannot be.
fn judged(patterns: &[BranchPattern], branch: &BranchName) -> Option<Vec<Judged>> {
    let name: Vec<Cased> = branch.as_str().chars().map(Cased::of).collect();
    patterns
        .iter()
        .map(|pattern| pattern.judged(&name))
        .collect()
}

/// How what the forge leaves open of a pattern is taken.
#[derive(Clone, Copy)]
enum Reading {
    /// `**/` stands for any number of letters and a `/`, and a letter for itself alone.
    Narrow,
    /// `**/` stands for nothing too, and a letter for each letter that is the same but for its case.
    Wide,
}

impl BranchPattern {
    /// Returns the pattern `text`, or none where it is empty.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self(text.to_owned()))
    }

    /// Returns the pattern as it is written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the pattern judged for the branch `name`, none where it cannot be read, or where its two readings disagree on that branch.
    fn judged(&self, name: &[Cased]) -> Option<Judged> {
        let (negates, text) = match self.0.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, self.0.as_str()),
        };
        let pieces = pieces(text)?;
        let matches = |reading| {
            let mut reached = vec![true];
            reached.resize(name.len() + 1, false);
            for piece in &pieces {
                reached = piece.after(&reached, name, reading);
            }
            reached.last() == Some(&true)
        };
        let narrow = matches(Reading::Narrow);
        (narrow == matches(Reading::Wide)).then_some(Judged {
            negates,
            matches: narrow,
        })
    }
}

/// One piece of a pattern.
enum Piece {
    /// One letter.
    One(Letter),
    /// One letter or none.
    Maybe(Letter),
    /// Any number of letters, none among them.
    Many(Letter),
    /// `**/`, wherever in the pattern it stands: any number of letters and then `/`, or, where it stands for no folder, nothing.
    Folders,
}

/// A letter, with the letters that may be the same but for their case.
#[derive(Clone)]
struct Cased {
    /// The letter as it is written.
    letter: char,
    /// The letter, its lower and its upper case, the cases of those, and so on until there is no other. A case may be more than one character, as the upper case of `ß` is, and then each of them counts.
    forms: Vec<char>,
}

impl Cased {
    /// Returns `letter` with its forms.
    fn of(letter: char) -> Self {
        let mut forms = vec![letter];
        let mut next = 0;
        while let Some(form) = forms.get(next).copied() {
            for case in form.to_lowercase().chain(form.to_uppercase()) {
                if !forms.contains(&case) {
                    forms.push(case);
                }
            }
            next += 1;
        }
        Self { letter, forms }
    }
}

/// What a piece takes for one letter.
#[derive(Clone)]
enum Letter {
    /// This letter.
    Is(Cased),
    /// Any letter but `/`.
    NotSlash,
    /// Any letter.
    Any,
    /// A letter of one of these ranges, each by its first and its last.
    Among(Vec<(char, char)>),
}

impl Letter {
    /// Returns whether this takes `letter`, read by `reading`. Read widely, a letter is the same as another where a form of the one is a form of the other, whichever of them is the pattern's. Brackets hold letters and digits of ASCII alone, and a letter that has one case of such a letter among its forms has the other too, so they take each letter that has a form in them.
    fn takes(&self, letter: &Cased, reading: Reading) -> bool {
        match (self, reading) {
            (Self::Is(own), Reading::Narrow) => own.letter == letter.letter,
            (Self::Is(own), Reading::Wide) => {
                own.forms.iter().any(|form| letter.forms.contains(form))
            }
            (Self::NotSlash, _) => letter.letter != '/',
            (Self::Any, _) => true,
            (Self::Among(ranges), Reading::Narrow) => among(ranges, letter.letter),
            (Self::Among(ranges), Reading::Wide) => {
                letter.forms.iter().any(|form| among(ranges, *form))
            }
        }
    }
}

/// Returns whether one of `ranges` holds `letter`.
fn among(ranges: &[(char, char)], letter: char) -> bool {
    ranges
        .iter()
        .any(|(first, last)| (*first..=*last).contains(&letter))
}

impl Piece {
    /// Returns the places of `name` at which a match may stand after this piece, where it may stand at `reached` before it. A place is one of the ends of the name's letters, the first of them before any. The whole name is read once for each piece, so that no pattern makes the work grow faster than its own length times the name's.
    fn after(&self, reached: &[bool], name: &[Cased], reading: Reading) -> Vec<bool> {
        match self {
            Self::One(letter) => one(letter, reached, name, reading),
            Self::Maybe(letter) => either(reached, &one(letter, reached, name, reading)),
            Self::Many(letter) => many(letter, reached, name, reading),
            Self::Folders => {
                let inside = many(&Letter::Any, reached, name, reading);
                let below = one(&Letter::Is(Cased::of('/')), &inside, name, reading);
                match reading {
                    Reading::Narrow => below,
                    Reading::Wide => either(reached, &below),
                }
            }
        }
    }
}

/// Returns the places after one letter that `letter` takes.
fn one(letter: &Letter, reached: &[bool], name: &[Cased], reading: Reading) -> Vec<bool> {
    let taken = reached
        .iter()
        .zip(name)
        .map(|(here, next)| *here && letter.takes(next, reading));
    std::iter::once(false).chain(taken).collect()
}

/// Returns the places after any number of letters that `letter` takes.
fn many(letter: &Letter, reached: &[bool], name: &[Cased], reading: Reading) -> Vec<bool> {
    let before = std::iter::once(None).chain(name.iter().map(Some));
    reached
        .iter()
        .zip(before)
        .scan(false, |inside, (here, before)| {
            let goes_on = *inside && before.is_some_and(|last| letter.takes(last, reading));
            *inside = *here || goes_on;
            Some(*inside)
        })
        .collect()
}

/// Returns the places that are in `left` or in `right`.
fn either(left: &[bool], right: &[bool]) -> Vec<bool> {
    left.iter()
        .zip(right)
        .map(|(left, right)| *left || *right)
        .collect()
}

/// The characters that a pattern gives a meaning, each of which `\` makes a plain letter.
const SPECIAL: [char; 7] = ['*', '?', '+', '[', ']', '!', '\\'];

/// Returns the pieces of the pattern `text`, its opening `!` taken off, none where it is of no form that the forge states: an empty one, an expression, three or more `*` in a row, a `?` or a `+` with no letter before it, brackets that do not close or that hold anything but letters, digits and their ranges, and a `\` before no special character.
///
/// `**/?` and `**/+` are among those with no letter before the `?` or the `+`: the `/` is taken with the folders, so neither is ever judged.
fn pieces(text: &str) -> Option<Vec<Piece>> {
    if text.is_empty() || text.contains("${{") {
        return None;
    }
    let mut pieces = Vec::new();
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        let one = match letter {
            '*' => {
                let deep = letters.next_if_eq(&'*').is_some();
                if deep && letters.next_if_eq(&'*').is_some() {
                    return None;
                }
                pieces.push(if deep && letters.next_if_eq(&'/').is_some() {
                    Piece::Folders
                } else if deep {
                    Piece::Many(Letter::Any)
                } else {
                    Piece::Many(Letter::NotSlash)
                });
                continue;
            }
            '?' | '+' | ']' => return None,
            '[' => Letter::Among(bracket(&mut letters)?),
            '\\' => Letter::Is(Cased::of(
                letters.next().filter(|next| SPECIAL.contains(next))?,
            )),
            plain => Letter::Is(Cased::of(plain)),
        };
        match letters.next_if(|next| ['?', '+'].contains(next)) {
            Some('?') => pieces.push(Piece::Maybe(one)),
            Some(_) => pieces.extend([Piece::One(one.clone()), Piece::Many(one)]),
            None => pieces.push(Piece::One(one)),
        }
    }
    Some(pieces)
}

/// Returns the ranges of the brackets whose `[` was just read from `letters`, a letter alone being the range of itself, and reads their `]`; none where they are of no form that the forge states.
fn bracket(letters: &mut Peekable<Chars<'_>>) -> Option<Vec<(char, char)>> {
    let mut ranges = Vec::new();
    loop {
        let first = letters.next()?;
        if first == ']' {
            return (!ranges.is_empty()).then_some(ranges);
        }
        let last = match letters.next_if_eq(&'-') {
            Some(_) => letters.next()?,
            None => first,
        };
        let whole = [('a', 'z'), ('A', 'Z'), ('0', '9')]
            .iter()
            .any(|(least, most)| *least <= first && first <= last && last <= *most);
        if !whole {
            return None;
        }
        ranges.push((first, last));
    }
}
