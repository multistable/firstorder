// SPDX-License-Identifier: Apache-2.0
//! The manifest (of a seal): what the seal is, written last, so that a seal with no manifest is none; and its reader.

use serde_json::{Map, Value, json};

use crate::Digest;

/// The manifest (of a seal): its rules' digest, how much of its session it holds, each input segment's number and digest, and the digests of its transcript and its index. It is written as one JSON object of those fields, in that order: `rules`, `extent`, `inputs`, `transcript` and `index`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    /// The digest of the rules that redacted it.
    rules: Digest,
    /// How much of its session it holds.
    extent: Extent,
    /// Each segment that it was made from, in the order of their numbers and then of their digests.
    inputs: Vec<Input>,
    /// The digest of its transcript's bytes, as written.
    transcript: Digest,
    /// The digest of its index's bytes, as written.
    index: Digest,
}

/// The extent (of a seal): how much of its session a seal holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extent {
    /// All of it: every segment was read, they are numbered from 1 with no gap, and its one end is its last line.
    Whole,
    /// A part: a segment was not read, a number is missing or given twice, or the session does not end with its one end.
    Partial,
    /// Nothing: no segment was found.
    Empty,
}

impl Extent {
    /// Every case.
    pub const ALL: [Self; 3] = [Self::Whole, Self::Partial, Self::Empty];

    /// Returns the word that a manifest writes for it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Whole => "whole",
            Self::Partial => "partial",
            Self::Empty => "empty",
        }
    }
}

/// One segment that a seal was made from: its number, and the digest of its bytes as they were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    /// Its number in its session.
    pub number: u64,
    /// The digest of its bytes.
    pub digest: Digest,
}

/// That some bytes are no manifest: not one JSON object with each field of a manifest, of its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAManifest;

impl Manifest {
    /// Returns the manifest of a seal made under the rules of digest `rules`, of `extent`, from `inputs`, whose transcript and index have the digests `transcript` and `index`.
    #[must_use]
    pub const fn new(
        rules: Digest,
        extent: Extent,
        inputs: Vec<Input>,
        transcript: Digest,
        index: Digest,
    ) -> Self {
        Self {
            rules,
            extent,
            inputs,
            transcript,
            index,
        }
    }

    /// Reads a manifest from `bytes`, as a reader finds it. A field that it does not know is passed over, so that a manifest may grow.
    ///
    /// # Errors
    ///
    /// [`NotAManifest`] where `bytes` are no manifest.
    pub fn read(bytes: &[u8]) -> Result<Self, NotAManifest> {
        let value: Value = serde_json::from_slice(bytes).map_err(|_| NotAManifest)?;
        let fields = value.as_object().ok_or(NotAManifest)?;
        let extent = text(fields, "extent")?;
        let extent = Extent::ALL.into_iter().find(|one| one.word() == extent);
        let inputs = fields.get("inputs").and_then(Value::as_array);
        let inputs = inputs.ok_or(NotAManifest)?.iter().map(|input| {
            let input = input.as_object().ok_or(NotAManifest)?;
            let number = input.get("number").and_then(Value::as_u64);
            let number = number.ok_or(NotAManifest)?;
            let digest = digest(input, "digest")?;
            Ok(Input { number, digest })
        });
        Ok(Self {
            rules: digest(fields, "rules")?,
            extent: extent.ok_or(NotAManifest)?,
            inputs: inputs.collect::<Result<_, _>>()?,
            transcript: digest(fields, "transcript")?,
            index: digest(fields, "index")?,
        })
    }

    /// Returns the manifest as it is written: one JSON object, its fields in the order of [`Manifest`]'s text.
    #[must_use]
    pub fn written(&self) -> String {
        let inputs: Vec<Value> = self
            .inputs
            .iter()
            .map(|input| json!({ "number": input.number, "digest": input.digest.as_str() }))
            .collect();
        json!({
            "rules": self.rules.as_str(),
            "extent": self.extent.word(),
            "inputs": inputs,
            "transcript": self.transcript.as_str(),
            "index": self.index.as_str(),
        })
        .to_string()
    }

    /// Returns the digest of the rules that redacted it.
    #[must_use]
    pub const fn rules(&self) -> &Digest {
        &self.rules
    }

    /// Returns how much of its session it holds.
    #[must_use]
    pub const fn extent(&self) -> Extent {
        self.extent
    }

    /// Returns each segment that it was made from, in the order of their numbers and then of their digests.
    #[must_use]
    pub fn inputs(&self) -> &[Input] {
        &self.inputs
    }

    /// Returns the digest of its transcript's bytes.
    #[must_use]
    pub const fn transcript(&self) -> &Digest {
        &self.transcript
    }

    /// Returns the digest of its index's bytes.
    #[must_use]
    pub const fn index(&self) -> &Digest {
        &self.index
    }
}

/// Returns the text of the field `name` of `fields`.
fn text<'a>(fields: &'a Map<String, Value>, name: &str) -> Result<&'a str, NotAManifest> {
    fields.get(name).and_then(Value::as_str).ok_or(NotAManifest)
}

/// Returns the digest in the field `name` of `fields`: 64 lower-case hexadecimal digits.
fn digest(fields: &Map<String, Value>, name: &str) -> Result<Digest, NotAManifest> {
    let written = text(fields, name)?;
    Digest::read(written).ok_or(NotAManifest)
}
