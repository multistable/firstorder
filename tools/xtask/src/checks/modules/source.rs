// SPDX-License-Identifier: Apache-2.0
//! Reads a file of Terraform's language into its blocks, by the parser of `hcl-edit`: however the file is laid out, wherever a comment stands, and at whatever depth a block is. A file that the parser refuses is told apart, so that no rule passes a file that it could not read.

use hcl_edit::Span as _;
use hcl_edit::expr::Expression;
use hcl_edit::structure::Body;

/// A block, with what stands within it.
pub(super) struct Block {
    /// The line that opens it, from 1.
    pub(super) line: u32,
    /// Its kind, such as `module`.
    kind: String,
    /// Its labels, without their quotes.
    labels: Vec<String>,
    /// The key and the value of each of its attributes.
    attributes: Vec<(String, Value)>,
    /// The blocks within it.
    within: Vec<Block>,
}

/// The value of an attribute, as far as the rules read one.
#[derive(PartialEq, Eq)]
pub(super) enum Value {
    /// A text with nothing in it to work out.
    Text(String),
    /// A bare word, such as `plan`.
    Word(String),
    /// The texts of a list, in their order.
    Texts(Vec<String>),
    /// Any other, which Terraform works out as it runs.
    Other,
}

impl Value {
    /// Returns the text that it is, where it is one.
    pub(super) fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Word(_) | Self::Texts(_) | Self::Other => None,
        }
    }

    /// Returns the texts that it holds: its own, where it is one, or a list's.
    pub(super) fn texts(&self) -> &[String] {
        match self {
            Self::Text(text) => std::slice::from_ref(text),
            Self::Texts(texts) => texts,
            Self::Word(_) | Self::Other => &[],
        }
    }
}

/// Why a file cannot be read.
pub(super) struct Unread {
    /// The line that the parser stops at, from 1.
    pub(super) line: u32,
    /// What the parser says.
    pub(super) why: String,
}

impl Block {
    /// Returns its label at `place`, from 0, or nothing where it has none there.
    pub(super) fn label(&self, place: usize) -> &str {
        self.labels.get(place).map_or("", String::as_str)
    }

    /// Returns the value of its attribute `key`.
    pub(super) fn says(&self, key: &str) -> Option<&Value> {
        let mut attributes = self.attributes.iter();
        attributes
            .find(|(named, _)| named == key)
            .map(|(_, value)| value)
    }
}

/// Returns the blocks at the first level of `text`, or why it cannot be read.
///
/// # Errors
///
/// Fails where the parser refuses the text.
pub(super) fn read(text: &str) -> Result<Vec<Block>, Unread> {
    match hcl_edit::parser::parse_body(text) {
        Ok(body) => Ok(blocks(text, &body)),
        Err(error) => Err(Unread {
            line: u32::try_from(error.location().line()).unwrap_or(u32::MAX),
            why: error.message().to_owned(),
        }),
    }
}

/// Returns each block of `kind` in `all`, at whatever depth, in the file's order.
pub(super) fn every<'a>(all: &'a [Block], kind: &str) -> Vec<&'a Block> {
    let mut found = Vec::new();
    for block in all {
        if block.kind == kind {
            found.push(block);
        }
        found.extend(every(&block.within, kind));
    }
    found
}

/// Returns the blocks of `body`, which was read from `text`.
fn blocks(text: &str, body: &Body) -> Vec<Block> {
    let read = body.blocks().map(|block| Block {
        line: line(text, block.span().map_or(0, |span| span.start)),
        kind: block.ident.as_str().to_owned(),
        labels: block
            .labels
            .iter()
            .map(|label| label.as_str().to_owned())
            .collect(),
        attributes: block
            .body
            .attributes()
            .map(|one| (one.key.as_str().to_owned(), value(&one.value)))
            .collect(),
        within: blocks(text, &block.body),
    });
    read.collect()
}

/// Returns the line of the byte `at` of `text`, from 1.
fn line(text: &str, at: usize) -> u32 {
    let above = text.bytes().take(at).filter(|byte| *byte == b'\n').count();
    u32::try_from(above).unwrap_or(u32::MAX).saturating_add(1)
}

/// Returns the value of an attribute.
fn value(said: &Expression) -> Value {
    if let Some(text) = said.as_str() {
        return Value::Text(text.to_owned());
    }
    if let Some(word) = said.as_variable() {
        return Value::Word(word.as_str().to_owned());
    }
    let list = said.as_array().map(|list| {
        let texts = list.iter().filter_map(Expression::as_str);
        texts.map(str::to_owned).collect()
    });
    list.map_or(Value::Other, Value::Texts)
}
