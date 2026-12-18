// SPDX-License-Identifier: Apache-2.0
//! A guide's Markdown, read by a `CommonMark` parser as it renders: its front matter, links and images, headings, raw HTML, code and blocks. No check of the guides reads Markdown by hand; each takes what this reader gives.

use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// What a guide says, each part with its line, counted from 1.
#[derive(Default)]
pub(super) struct Read {
    /// The lines of its front matter, the metadata block that the parser reads at its head, where it has one.
    pub(super) front: Option<Vec<String>>,
    /// Each destination of a link or an image.
    pub(super) links: Vec<(String, u32)>,
    /// Each heading: its level, from 1, and its words.
    pub(super) headings: Vec<(u8, String, u32)>,
    /// Each piece of raw HTML.
    pub(super) html: Vec<(String, u32)>,
    /// The words of each code span and code block.
    pub(super) code: Vec<(String, u32)>,
    /// The words of the text outside code.
    pub(super) words: Vec<(String, u32)>,
    /// Each block that stands in no other, in order: what it is, and where it stands in the text.
    pub(super) blocks: Vec<(Block, Range<usize>)>,
}

/// A block that stands in no other.
#[derive(Clone, PartialEq, Eq)]
pub(super) enum Block {
    /// A heading: its level and its words.
    Heading(u8, String),
    /// A paragraph.
    Paragraph,
    /// A block of raw HTML, as it is written.
    Html(String),
    /// Any other: a list, a code block, a quote, a table, a rule or the front matter.
    Other,
}

/// Returns the line, counted from 1, at `offset` of `text`.
pub(super) fn line_at(text: &str, offset: usize) -> u32 {
    let before = text
        .as_bytes()
        .iter()
        .take(offset)
        .filter(|&&byte| byte == b'\n')
        .count();
    u32::try_from(before + 1).unwrap_or(u32::MAX)
}

/// Returns what `text` says.
pub(super) fn read(text: &str) -> Read {
    let mut read = Read::default();
    let mut heading: Option<(u8, String, u32)> = None;
    let (mut block, mut front, mut depth) = (false, false, 0_usize);
    let mut matter = Vec::new();
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        let at = line_at(text, range.start);
        outermost(&mut read.blocks, &mut depth, &event, &range);
        match event {
            Event::Start(Tag::Heading {
                level,
                id: _,
                classes: _,
                attrs: _,
            }) => {
                heading = Some((depth_of(level), String::new(), at));
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((level, words, line)) = heading.take() {
                    if let Some((Block::Heading(_, said), _)) = read.blocks.last_mut() {
                        said.clone_from(&words);
                    }
                    read.headings.push((level, words, line));
                }
            }
            Event::Start(
                Tag::Link {
                    link_type: _,
                    dest_url,
                    title: _,
                    id: _,
                }
                | Tag::Image {
                    link_type: _,
                    dest_url,
                    title: _,
                    id: _,
                },
            ) => {
                read.links.push((dest_url.into_string(), at));
            }
            Event::Start(Tag::MetadataBlock(_)) => front = true,
            Event::End(TagEnd::MetadataBlock(_)) => {
                front = false;
                let said: String = matter.drain(..).map(|(said, _)| said).collect();
                read.front = Some(lines(&said));
            }
            Event::Start(Tag::CodeBlock(_)) => block = true,
            Event::End(TagEnd::CodeBlock) => block = false,
            Event::Html(html) | Event::InlineHtml(html) => {
                piece(&mut read.html, html.into_string(), at);
            }
            Event::Code(code) => {
                if let Some((_, words, _)) = heading.as_mut() {
                    words.push_str(&code);
                }
                read.code.push((code.into_string(), at));
            }
            Event::Text(said) => {
                let into = match (front, block) {
                    (true, _) => &mut matter,
                    (false, true) => &mut read.code,
                    (false, false) => &mut read.words,
                };
                words(into, &mut heading, said.into_string(), at);
            }
            Event::Start(_)
            | Event::End(_)
            | Event::FootnoteReference(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::Rule
            | Event::TaskListMarker(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_) => {}
        }
    }
    read
}

/// Adds the words `said` at `at` to `into`, and to the heading being read where there is one.
fn words(
    into: &mut Vec<(String, u32)>,
    heading: &mut Option<(u8, String, u32)>,
    said: String,
    at: u32,
) {
    if let Some((_, words, _)) = heading {
        words.push_str(&said);
    }
    into.push((said, at));
}

/// Adds `html` at `line` to `pieces`: the pieces of one line, such as a tag that opens and the one that closes it, are one piece.
fn piece(pieces: &mut Vec<(String, u32)>, html: String, at: u32) {
    match pieces.last_mut() {
        Some((said, line)) if *line == at => said.push_str(&html),
        _ => pieces.push((html, at)),
    }
}

/// Returns the lines of `said`, without the ends of lines.
fn lines(said: &str) -> Vec<String> {
    said.lines().map(|one| one.trim_end().to_owned()).collect()
}

/// Notes in `blocks` each block that `event` opens in no other, and keeps `depth`, how many blocks are open.
fn outermost(
    blocks: &mut Vec<(Block, Range<usize>)>,
    depth: &mut usize,
    event: &Event<'_>,
    range: &Range<usize>,
) {
    match event {
        Event::Start(tag) => {
            if *depth == 0 {
                blocks.push((outer(tag), range.clone()));
            }
            *depth += 1;
        }
        Event::End(_) => *depth = depth.saturating_sub(1),
        // The parser opens a block of raw HTML with a tag of its own; its pieces are its words.
        Event::Html(html) if *depth == 1 => {
            if let Some((Block::Html(said), whole)) = blocks.last_mut() {
                said.push_str(html);
                whole.end = whole.end.max(range.end);
            }
        }
        Event::Rule if *depth == 0 => blocks.push((Block::Other, range.clone())),
        Event::Html(_)
        | Event::Rule
        | Event::Text(_)
        | Event::Code(_)
        | Event::InlineMath(_)
        | Event::DisplayMath(_)
        | Event::InlineHtml(_)
        | Event::FootnoteReference(_)
        | Event::SoftBreak
        | Event::HardBreak
        | Event::TaskListMarker(_) => {}
    }
}

/// Returns what a block that opens with `tag` is, before its words are read.
fn outer(tag: &Tag<'_>) -> Block {
    match tag {
        Tag::Heading {
            level,
            id: _,
            classes: _,
            attrs: _,
        } => Block::Heading(depth_of(*level), String::new()),
        Tag::Paragraph => Block::Paragraph,
        Tag::HtmlBlock => Block::Html(String::new()),
        Tag::BlockQuote(_)
        | Tag::CodeBlock(_)
        | Tag::List(_)
        | Tag::Item
        | Tag::FootnoteDefinition(_)
        | Tag::DefinitionList
        | Tag::DefinitionListTitle
        | Tag::DefinitionListDefinition
        | Tag::Table(_)
        | Tag::TableHead
        | Tag::TableRow
        | Tag::TableCell
        | Tag::Emphasis
        | Tag::Strong
        | Tag::Strikethrough
        | Tag::Superscript
        | Tag::Subscript
        | Tag::Link {
            link_type: _,
            dest_url: _,
            title: _,
            id: _,
        }
        | Tag::Image {
            link_type: _,
            dest_url: _,
            title: _,
            id: _,
        }
        | Tag::MetadataBlock(_) => Block::Other,
    }
}

/// Returns a heading's level as a number.
fn depth_of(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Returns how many tokens `text` holds: four characters each, rounded up.
pub(super) fn tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}
