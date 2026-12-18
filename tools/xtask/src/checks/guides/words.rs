// SPDX-License-Identifier: Apache-2.0
//! `WORD-002` and `WORD-003`: the words of a `## Language`, in each hub and each page of `docs/`.
//!
//! A section says what its part owns in one form: a paragraph `Owns:` and, after it, a list whose items each open with the owned word in bold and a colon, or the paragraph `Owns: no word.`. The word is the bold run's text, with the marks of code dropped, compared in small letters with each run of white space one space; a qualifier in brackets is part of it, so `role (of a column)` and `role (of a person)` are two words. `WORD-003` holds that a word has one owner, and that a section is in that form. `WORD-002` holds that a code span of the section with a code name's form, one identifier that holds a capital or a `_`, is an identifier of the sources that its statement names: under `Owns`, or no statement, a hub's own Rust and Python files; under `Reads from` or `Translates at`, and on a page of `docs/`, any in the repository; under `Never says`, none, since the part keeps it out. The parts are `Owns`, `Reads from`, `Translates at` and `Never says`, each a paragraph that opens with its words, in that order; a paragraph that opens none is out of the form. A context's page of `docs/spec/` and the hub of its folder under `crates/contexts/` are one owner. Tests are no sources, and a line that is a comment is not read.
//!
//! The forms and the ids are those of <https://github.com/multistable/ordy> at decee970da9a4dbe318b07f5bfa0e2aabfc1d071, by The ordy Authors.

use std::collections::BTreeMap;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

use super::{HUB, Kind, Tree, finding, folder_of, markdown};
use crate::finding::Finding;

/// How a section states what it owns, as a fix says it.
const FORM: &str = "Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none.";

/// What the reader says of a list that no `Owns:` opens.
const NO_LIST: &str = "No list follows this `Owns:`, so the words that it owns are unknown.";

/// The parts of a `## Language`, in their order: each is a paragraph that opens with its words.
const PARTS: [&str; 4] = ["Owns", "Reads from", "Translates at", "Never says"];

/// What the reader says of a paragraph that opens no part.
const UNKNOWN: &str = "This paragraph opens no part of a `## Language`, which are `Owns`, `Reads from`, `Translates at` and `Never says`, in that order, so what it says is unknown.";

/// What the reader says of a part out of their order.
const ORDER: &str = "This part stands after one that follows it: the parts are `Owns`, `Reads from`, `Translates at` and `Never says`, in that order.";

/// Where a code span's name is held, by the statement that it stands in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// Under `Owns`, or no statement: the part's own sources.
    Own,
    /// Under `Reads from` or `Translates at`: any source.
    Elsewhere,
    /// Under `Never says`: none.
    KeptOut,
}

/// What a `## Language` says.
#[derive(Default)]
struct Language {
    /// Each owned word, as it is compared, with its line.
    owned: Vec<(String, u32)>,
    /// Each form that cannot be read: what it is, and its line.
    unread: Vec<(&'static str, u32)>,
    /// Each code span, with the statement that it stands in, and its line.
    spans: Vec<(String, Stands, u32)>,
}

/// How an item of a list opens.
#[derive(Default, PartialEq, Eq)]
enum Opening {
    /// Nothing read yet.
    #[default]
    Waiting,
    /// Inside its first run of bold words, so far.
    Bold(String),
    /// After that run, with the words that it holds.
    Closed(String),
    /// With other words than bold ones.
    Plain,
}

/// Reads the `## Language` of a text, event by event.
#[derive(Default)]
struct Reader {
    /// What it read.
    read: Language,
    /// The line of `## Language`, once it is found.
    heading: Option<u32>,
    /// Whether the events are inside it.
    inside: bool,
    /// Whether a statement `Owns` was read.
    stated: bool,
    /// How deep the lists are.
    depth: usize,
    /// The statement in force.
    stands: Option<Stands>,
    /// The last part read, by its place in [`PARTS`].
    part: Option<usize>,
    /// The line of an `Owns:` whose list has not opened.
    waits: Option<u32>,
    /// Whether a list of owned words is open.
    listing: bool,
    /// The words of the block being read, and its line.
    text: (String, u32),
    /// How the item being read opens.
    opening: Opening,
    /// The code spans of the block, until its statement is known.
    pending: Vec<(String, u32)>,
}

impl Reader {
    /// Takes one event at `at`.
    fn take(&mut self, event: Event<'_>, at: u32) {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2,
                id: _,
                classes: _,
                attrs: _,
            }) => {
                self.inside = false;
                self.text = (String::new(), at);
            }
            Event::End(TagEnd::Heading(HeadingLevel::H2)) => {
                self.inside = self.text.0.trim() == "Language" && self.heading.is_none();
                if self.inside {
                    self.heading = Some(self.text.1);
                }
            }
            Event::Text(words) | Event::Code(words) if !self.inside => {
                self.text.0.push_str(&words);
            }
            event if self.inside => self.within(event, at),
            Event::Start(_)
            | Event::End(_)
            | Event::Text(_)
            | Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }

    /// Takes one event of `## Language` at `at`.
    fn within(&mut self, event: Event<'_>, at: u32) {
        match event {
            Event::Start(Tag::List(_)) => {
                self.depth += 1;
                if self.waits.take().is_some() {
                    self.listing = true;
                }
            }
            Event::End(TagEnd::List(_)) => {
                self.depth = self.depth.saturating_sub(1);
                self.listing = self.listing && self.depth > 0;
            }
            // An item's word is that of the outer item, whatever it nests.
            Event::Start(Tag::Item) if self.depth == 1 => {
                self.text = (String::new(), at);
                self.opening = Opening::Waiting;
            }
            Event::Start(Tag::Paragraph) if self.depth == 0 => {
                if let Some(line) = self.waits.take() {
                    self.read.unread.push((NO_LIST, line));
                }
                self.text = (String::new(), at);
            }
            Event::Start(Tag::Strong) if self.depth <= 1 => {
                if self.opening == Opening::Waiting {
                    self.opening = Opening::Bold(String::new());
                }
            }
            Event::End(TagEnd::Strong) if self.depth <= 1 => {
                if let Opening::Bold(word) = &mut self.opening {
                    self.opening = Opening::Closed(std::mem::take(word));
                    self.text.0.clear();
                }
            }
            Event::Text(words) => self.words(&words),
            Event::Code(code) => {
                self.words(&code);
                self.pending.push((code.into_string(), at));
            }
            Event::End(TagEnd::Paragraph) if self.depth == 0 => self.statement(),
            Event::End(TagEnd::Item) if self.depth == 1 => self.item(),
            Event::End(TagEnd::Item) => self.spans(),
            Event::Start(_)
            | Event::End(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_) => {}
        }
    }

    /// Adds `words` to the block, and to an item's opening bold run where it is in one. The marks of code are dropped.
    fn words(&mut self, words: &str) {
        self.text.0.push_str(words);
        // The words of a nested item are the outer item's, after its opening.
        if self.depth > 1 {
            return;
        }
        match &mut self.opening {
            Opening::Bold(word) => word.push_str(words),
            Opening::Waiting => self.opening = Opening::Plain,
            Opening::Closed(_) | Opening::Plain => {}
        }
    }

    /// Ends a paragraph outside every list: the part of the section that it opens.
    fn statement(&mut self) {
        let (text, line) = (self.text.0.trim().to_owned(), self.text.1);
        // A part's name is a word of its own: a colon or a space follows it, or nothing.
        let opens = |part: &&str| {
            text.strip_prefix(*part)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with([':', ' ']))
        };
        let Some(part) = PARTS.iter().position(opens) else {
            self.read.unread.push((UNKNOWN, line));
            self.spans();
            return;
        };
        if self.part.is_some_and(|last| part < last) {
            self.read.unread.push((ORDER, line));
        }
        self.part = Some(part);
        self.stands = Some(match part {
            0 => Stands::Own,
            3 => Stands::KeptOut,
            _ => Stands::Elsewhere,
        });
        if part == 0 {
            self.stated = true;
            match text.as_str() {
                "Owns:" => self.waits = Some(line),
                "Owns: no word." => {}
                _ => self.read.unread.push(("This `Owns` statement is in no form that is read, so the words that it owns are unknown.", line)),
            }
        }
        self.spans();
    }

    /// Ends an item: in a list of owned words, the word that it owns.
    fn item(&mut self) {
        self.spans();
        if !self.listing {
            return;
        }
        let line = self.text.1;
        match std::mem::take(&mut self.opening) {
            Opening::Closed(word)
                if self.text.0.trim_start().starts_with(':') && !compared(&word).is_empty() =>
            {
                self.read.owned.push((compared(&word), line));
            }
            Opening::Waiting | Opening::Bold(_) | Opening::Closed(_) | Opening::Plain => {
                self.read.unread.push(("This item of an `Owns` list does not open with a word in bold and a colon after it, so the word that it owns is unknown.", line));
            }
        }
    }

    /// Gives the block's code spans the statement in force.
    fn spans(&mut self) {
        let stands = self.stands.unwrap_or(Stands::Own);
        self.read.spans.extend(
            self.pending
                .drain(..)
                .map(|(span, line)| (span, stands, line)),
        );
    }
}

/// Returns what the `## Language` of `text` says, or nothing where it has none.
fn language(text: &str) -> Option<Language> {
    let mut reader = Reader::default();
    for (event, range) in Parser::new(text).into_offset_iter() {
        reader.take(event, markdown::line_at(text, range.start));
    }
    let heading = reader.heading?;
    let mut read = reader.read;
    if let Some(line) = reader.waits {
        read.unread.push((NO_LIST, line));
    }
    if !reader.stated {
        read.unread.push((
            "`## Language` holds no `Owns` statement, so the words that the part owns are unknown.",
            heading,
        ));
    }
    Some(read)
}

/// Returns `word` as it is compared: in small letters, each run of white space one space.
fn compared(word: &str) -> String {
    word.split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Returns a finding for each word owned twice and each section out of its form (`WORD-003`), and each code name that no source holds (`WORD-002`).
pub(super) fn check(root: &Path, tree: &Tree) -> Vec<Finding> {
    let mut found = Vec::new();
    let contexts = contexts(root);
    let mut owners: BTreeMap<String, Vec<(String, String, u32)>> = BTreeMap::new();
    let mut sources = Sources::default();
    for guide in tree
        .guides
        .iter()
        .filter(|guide| guide.kind == Kind::Hub || guide.kind == Kind::Page)
    {
        let Some(read) = language(&guide.text) else {
            continue;
        };
        let owner = owner(&guide.path, &contexts);
        for (word, line) in read.owned {
            owners
                .entry(word)
                .or_default()
                .push((owner.clone(), guide.path.clone(), line));
        }
        for (what, line) in read.unread {
            found.push(finding("WORD-003", &guide.path, line, what, FORM));
        }
        let own = if guide.kind == Kind::Hub {
            folder_of(&guide.path)
        } else {
            ".".to_owned()
        };
        for (span, stands, line) in read.spans {
            let Some(name) = code_name(&span) else {
                continue;
            };
            let folder = match stands {
                Stands::KeptOut => continue,
                Stands::Own => own.as_str(),
                Stands::Elsewhere => ".",
            };
            if !sources
                .of(root, tree, folder)
                .iter()
                .any(|text| identifiers(text).any(|word| word == name))
            {
                let whose = if folder == "." {
                    "the repository".to_owned()
                } else {
                    format!("`{folder}/`, the hub's own part,")
                };
                let what = format!(
                    "`{name}` has a code name's form, and no source of {whose} outside its tests holds it."
                );
                found.push(finding("WORD-002", &guide.path, line, &what, "Name the item as the code spells it; or, where the word names no code, write it without the code span."));
            }
        }
    }
    for (word, places) in &owners {
        for (owner, path, line) in places {
            let others: Vec<String> = places
                .iter()
                .filter(|(other, _, _)| other != owner)
                .map(|(_, one, at)| format!("`{one}`:{at}"))
                .collect();
            if others.is_empty() {
                continue;
            }
            let what = format!(
                "The word `{word}` is owned here and at {}, and a word has one owner.",
                others.join(" and ")
            );
            found.push(finding("WORD-003", path, *line, &what, "Keep the word with one owner: a part that means the same reads it from its owner, and one that means something else takes another word, or the word with a qualifier in brackets."));
        }
    }
    found
}

/// Returns the contexts that `crates/map.toml` names, or none where it cannot be read.
fn contexts(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("crates/map.toml")).unwrap_or_default();
    let table: toml::Table = toml::from_str(&text).unwrap_or_default();
    table
        .get("context")
        .and_then(toml::Value::as_table)
        .map_or_else(Vec::new, |contexts| contexts.keys().cloned().collect())
}

/// Returns who owns the words of the guide at `path`: a context, for its page of `docs/spec/` and its hub, or else the guide itself.
fn owner(path: &str, contexts: &[String]) -> String {
    contexts
        .iter()
        .find(|context| {
            path == format!("docs/spec/{context}.md")
                || path == format!("crates/contexts/{context}/{HUB}")
        })
        .map_or_else(
            || path.to_owned(),
            |context| format!("the context `{context}`"),
        )
}

/// The sources of the tree, read once for each folder that they are asked under.
#[derive(Default)]
struct Sources(BTreeMap<String, Vec<String>>);

impl Sources {
    /// Returns the lines that are no comment of each Rust and Python file under `folder`, outside the tests.
    fn of(&mut self, root: &Path, tree: &Tree, folder: &str) -> &Vec<String> {
        self.0.entry(folder.to_owned()).or_insert_with(|| {
            let under = |path: &&String| folder == "." || path.starts_with(&format!("{folder}/"));
            let tests = |path: &&String| {
                path.split('/').any(|part| part == "tests") || path.ends_with("/tests.rs")
            };
            let read = |path: &String| {
                let mark = match Path::new(path).extension()?.to_str()? {
                    "rs" => "//",
                    "py" | "pyi" => "#",
                    _ => return None,
                };
                let text = std::fs::read_to_string(root.join(path)).ok()?;
                Some(
                    text.lines()
                        .filter(|line| !line.trim_start().starts_with(mark))
                        .collect::<Vec<_>>()
                        .join("\n"),
                )
            };
            tree.files
                .iter()
                .filter(under)
                .filter(|path| !tests(path))
                .filter_map(read)
                .collect()
        })
    }
}

/// Returns the name that `span` holds where it has a code name's form: one identifier, with `()` after it or not, that holds a capital or a `_`.
fn code_name(span: &str) -> Option<&str> {
    let name = span.trim();
    let name = name.strip_suffix("()").unwrap_or(name);
    let identifier = name
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    let marked = name.contains('_') || name.chars().any(|letter| letter.is_ascii_uppercase());
    (identifier && marked && name.chars().any(|letter| letter.is_ascii_alphabetic()))
        .then_some(name)
}

/// Returns each identifier of `text`: a run of ASCII letters, digits and `_`.
fn identifiers(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '_'))
        .filter(|word| !word.is_empty())
}
