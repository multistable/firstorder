// SPDX-License-Identifier: Apache-2.0
//! A hub's generated lines: its first line, which is its folder's own line where the folder has one, and its map, between [`BEGIN`] and [`END`], one line for each place below whose nearest hub above is this one.
//!
//! A place's own line is taken from where the repository already says it: a member's `holds` in `members.toml`; a row's, a context's or a layer's `says` in `crates/map.toml`; a crate of the workspace's first paragraph of `//!` in its `src/lib.rs` or `src/main.rs`. In a map, a line opens with a small letter where its first word is one of small letters. The root has none.

use std::collections::BTreeSet;
use std::path::Path;

use super::markdown::{self, Block};
use super::{HUB, Tree, folder_of, hub_of};
use crate::checks::map;
use crate::checks::tree::there;
use crate::finding::Failure;
use crate::members;
use crate::tool::{CORRECT, malformed, unreadable};

/// The mark that opens a hub's map.
pub(super) const BEGIN: &str = "<!-- begin generated map -->";

/// The mark that closes it.
pub(super) const END: &str = "<!-- end generated map -->";

/// The own lines of the places of the tree, by folder.
struct Lines(Vec<(String, String)>);

impl Lines {
    /// Reads each place's own line.
    fn read(root: &Path, tree: &Tree) -> Result<Self, Failure> {
        let table = |path: &str, fix: &str| -> Result<toml::Table, Failure> {
            let text = std::fs::read_to_string(root.join(path))
                .map_err(|error| unreadable(path, &error))?;
            toml::from_str(&text).map_err(|error| malformed(path, &error, fix))
        };
        let said = |table: &toml::Table, group: &str, key: &str| -> Vec<(String, String)> {
            let entries = table
                .get(group)
                .and_then(toml::Value::as_table)
                .into_iter()
                .flatten();
            entries
                .filter_map(|(name, entry)| {
                    Some((name.clone(), entry.get(key)?.as_str()?.to_owned()))
                })
                .collect()
        };
        let mut lines = said(&table(members::FILE, CORRECT)?, "member", "holds");
        let map = table(map::FILE, map::CORRECT)?;
        lines.extend(
            said(&map, "row", "says")
                .into_iter()
                .map(|(row, line)| (format!("crates/{row}"), line)),
        );
        lines.extend(
            said(&map, "context", "says")
                .into_iter()
                .map(|(context, line)| (format!("crates/contexts/{context}"), line)),
        );
        let layers = said(&map, "layer", "says");
        for (context, _) in said(&map, "context", "says") {
            lines.extend(
                layers.iter().map(|(layer, line)| {
                    (format!("crates/contexts/{context}/{layer}"), line.clone())
                }),
            );
        }
        let workspace = table("Cargo.toml", CORRECT)?;
        let crates = workspace
            .get("workspace")
            .and_then(|one| one.get("members"))
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten();
        for folder in crates.filter_map(toml::Value::as_str).map(str::to_owned) {
            for source in ["src/lib.rs", "src/main.rs"] {
                let source = format!("{folder}/{source}");
                let at = root.join(&source);
                if there(&at, &source)?.is_none() {
                    continue;
                }
                let text =
                    std::fs::read_to_string(at).map_err(|error| unreadable(&source, &error))?;
                let paragraph: Vec<&str> = text
                    .lines()
                    .skip_while(|line| !line.starts_with("//!"))
                    .map_while(|line| line.strip_prefix("//!"))
                    .map(str::trim)
                    .take_while(|line| !line.is_empty())
                    .collect();
                if !paragraph.is_empty() {
                    lines.push((folder.clone(), paragraph.join(" ")));
                    break;
                }
            }
        }
        lines.retain(|(folder, _)| tree.folder(folder));
        Ok(Self(lines))
    }

    /// Returns the own line of `folder`.
    fn of(&self, folder: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(one, _)| one == folder)
            .map(|(_, line)| line.as_str())
    }
}

/// Returns `text`, the hub of `folder`, with its first line and its map as they are generated.
pub(super) fn render(
    root: &Path,
    tree: &Tree,
    folder: &str,
    text: &str,
) -> Result<Result<String, Misplaced>, Failure> {
    let lines = Lines::read(root, tree)?;
    Ok(rendered(tree, &lines, folder, text))
}

/// Returns `text` with its generated lines, from `lines`.
fn rendered(tree: &Tree, lines: &Lines, folder: &str, text: &str) -> Result<String, Misplaced> {
    let path = hub_of(folder);
    let mut text = text.to_owned();
    if let Some(own) = lines.of(folder).filter(|_| folder != ".") {
        text = match opening(&text) {
            Opening::Line(rest) => format!("{own}\n{rest}"),
            Opening::Paragraph => {
                return Err(Misplaced {
                    path,
                    line: 1,
                    what: "The hub's opening paragraph runs past its first line, which `gen` writes, so it cannot be written without cutting a sentence.".to_owned(),
                    fix: "Start what the hub says after its first line in a paragraph of its own, after a blank line, and run `cargo xtask gen`.",
                });
            }
            Opening::Blank => format!("{own}\n{text}"),
            Opening::Block => format!("{own}\n\n{text}"),
        };
    }
    let children = children(tree, lines, folder)?;
    let Some((begin, end)) = marks(&path, &text)? else {
        if children.is_empty() {
            return Ok(text);
        }
        // A place below that states its own line is one that the map owes, so no hub may leave its map out.
        return Err(Misplaced {
            path,
            line: 1,
            what: format!(
                "The hub has no `## Map`, and {} places below it state their own line, which its map owes.",
                children.len()
            ),
            fix: "Add `## Map` with the two marks, each on a line of its own between blank lines, and run `cargo xtask gen`.",
        });
    };
    let map = children
        .iter()
        .map(|(child, line)| {
            let name = child.strip_prefix(&format!("{folder}/")).unwrap_or(child);
            let link = if tree.has_hub(child) {
                format!("{name}/{HUB}")
            } else {
                format!("{name}/")
            };
            format!("- [`{name}/`]({link}): {line}\n")
        })
        .collect::<Vec<_>>()
        .concat();
    match (text.get(..begin), text.get(end..)) {
        (Some(head), Some(tail)) => Ok(format!("{head}{BEGIN}\n{map}{tail}")),
        _ => Ok(text),
    }
}

/// How a hub opens, as the parser reads its first block.
enum Opening<'text> {
    /// With a paragraph of one line, and then what follows it.
    Line(&'text str),
    /// With a paragraph of more than one line.
    Paragraph,
    /// With a blank line, or nothing.
    Blank,
    /// With another block on its first line, such as a heading.
    Block,
}

/// Returns how `text` opens.
fn opening(text: &str) -> Opening<'_> {
    let read = markdown::read(text);
    match read.blocks.first() {
        Some((_, range)) if range.start > 0 => Opening::Blank,
        None => Opening::Blank,
        Some((Block::Paragraph, range)) => {
            let paragraph = text.get(range.clone()).unwrap_or_default();
            if paragraph.trim_end().contains('\n') {
                Opening::Paragraph
            } else {
                Opening::Line(text.split_once('\n').map_or("", |(_, rest)| rest))
            }
        }
        Some((Block::Heading(_, _) | Block::Html(_) | Block::Other, _)) => Opening::Block,
    }
}

/// Why a hub's generated lines cannot be written: the hub at fault, the line, what is wrong and what to do.
pub(super) struct Misplaced {
    /// The hub at fault.
    pub(super) path: String,
    /// Its line.
    pub(super) line: u32,
    /// What is wrong.
    pub(super) what: String,
    /// What to do.
    pub(super) fix: &'static str,
}

/// What to do about marks out of place.
const PLACE: &str = "Put the two marks under `## Map`, each once, on lines of their own, the beginning first, and run `cargo xtask gen`.";

/// Returns where the map's beginning mark opens and where the end mark opens, each a block of raw HTML of its own: none where the hub has no `## Map` and no mark; or why they are not one of each, in order, under `## Map`.
fn marks(path: &str, text: &str) -> Result<Option<(usize, usize)>, Misplaced> {
    let read = markdown::read(text);
    let (mut section, mut map) = ("", None);
    let (mut begins, mut ends) = (Vec::new(), Vec::new());
    for (block, range) in &read.blocks {
        match block {
            Block::Heading(2, words) => {
                section = words.as_str();
                if section == "Map" {
                    map = map.or(Some(range.start));
                }
            }
            Block::Html(html) if html.trim_end() == BEGIN => {
                begins.push((range.start, section == "Map"));
            }
            Block::Html(html) if html.trim_end() == END => {
                ends.push((range.start, section == "Map"));
            }
            Block::Heading(_, _) | Block::Html(_) | Block::Paragraph | Block::Other => {}
        }
    }
    // A mark inside another block, such as a list or a quote, stands in no section.
    let nested = read
        .html
        .iter()
        .filter(|(html, _)| [BEGIN, END].contains(&html.trim()))
        .count();
    let misplaced = |what: &str, line: u32| {
        Err(Misplaced {
            path: path.to_owned(),
            line,
            what: what.to_owned(),
            fix: PLACE,
        })
    };
    let text_line = |offset: usize| markdown::line_at(text, offset);
    match (map, begins.as_slice(), ends.as_slice()) {
        (None, [], []) if nested == 0 => Ok(None),
        (None, _, _) => misplaced("The hub has the marks of a map and no `## Map`.", 1),
        (Some(_), [(begin, true)], [(end, true)]) if begin < end && nested == 2 => {
            Ok(Some((*begin, *end)))
        }
        (Some(at), [(_, true)], [(_, true)]) if nested == 2 => misplaced(
            "The map's marks are in the wrong order: its end stands before its beginning.",
            text_line(at),
        ),
        (Some(at), _, _) => misplaced(
            &format!(
                "`## Map` must hold `{BEGIN}` and `{END}`, each once, each a line of its own between blank lines, in that order, outside every other block, and under no other section."
            ),
            text_line(at),
        ),
    }
}

/// Returns each place whose nearest hub above it is `folder`'s, with its line, in the order of their paths.
fn children(tree: &Tree, lines: &Lines, folder: &str) -> Result<Vec<(String, String)>, Misplaced> {
    let places: BTreeSet<String> = lines
        .0
        .iter()
        .map(|(one, _)| one.clone())
        .chain(tree.hubs().map(|hub| folder_of(&hub.path)))
        .filter(|one| one != ".")
        .collect();
    let mut children = Vec::new();
    for place in places
        .into_iter()
        .filter(|place| nearest(tree, place) == folder)
    {
        let line = match lines.of(&place) {
            Some(line) => line.to_owned(),
            None => first(tree, &place)?,
        };
        children.push((place.clone(), small(&line)));
    }
    Ok(children)
}

/// Returns the folder of the nearest hub above `place`, `.` at the last.
fn nearest(tree: &Tree, place: &str) -> String {
    let mut folder = place.to_owned();
    while let Some((above, _)) = folder.rsplit_once('/') {
        if tree.has_hub(above) {
            return above.to_owned();
        }
        folder = above.to_owned();
    }
    ".".to_owned()
}

/// Returns the first line of `place`'s hub, which its line in the map above copies: a paragraph of one line.
fn first(tree: &Tree, place: &str) -> Result<String, Misplaced> {
    let path = hub_of(place);
    let text = tree
        .hubs()
        .find(|hub| hub.path == path)
        .map_or("", |hub| hub.text.as_str());
    match opening(text) {
        Opening::Line(_) => Ok(text.lines().next().unwrap_or_default().trim().to_owned()),
        Opening::Paragraph | Opening::Blank | Opening::Block => Err(Misplaced {
            path,
            line: 1,
            what: "The hub's first line is the line of its folder in the map above, and it is no paragraph of one line.".to_owned(),
            fix: "Open the hub with one line that says what its folder holds, then a blank line, and run `cargo xtask gen`.",
        }),
    }
}

/// Returns `line` with its first letter made small, where it opens a word of small letters.
fn small(line: &str) -> String {
    let mut letters = line.chars();
    let Some(opening) = letters.next() else {
        return String::new();
    };
    let word: String = letters
        .clone()
        .take_while(|letter| letter.is_alphabetic())
        .collect();
    if opening.is_uppercase() && !word.is_empty() && word.chars().all(char::is_lowercase) {
        opening.to_lowercase().chain(letters).collect()
    } else {
        line.to_owned()
    }
}

/// Writes each hub whose generated lines are stale, and returns a line for each that it wrote.
pub(crate) fn write(root: &Path) -> Result<String, Failure> {
    let tree = Tree::read(root)?;
    let lines = Lines::read(root, &tree)?;
    let mut wrote = String::new();
    for hub in tree.hubs() {
        let text =
            rendered(&tree, &lines, &folder_of(&hub.path), &hub.text).map_err(|misplaced| {
                let what = format!(
                    "`gen` writes no generated lines into `{}`: `{}`:{}: {}",
                    hub.path, misplaced.path, misplaced.line, misplaced.what
                );
                Failure::new("xtask", &what, misplaced.fix)
            })?;
        if text != hub.text {
            std::fs::write(root.join(&hub.path), text).map_err(|error| {
                Failure::new(
                    "xtask",
                    &format!("`{}` cannot be written: {error}", hub.path),
                    "make it writable",
                )
            })?;
            wrote.push_str("wrote ");
            wrote.push_str(&hub.path);
            wrote.push('\n');
        }
    }
    Ok(wrote)
}
