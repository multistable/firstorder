// SPDX-License-Identifier: Apache-2.0
//! A tag as an object, whose spec is the policy's own [`Tag`], so that a tag is one shape in the policy's file and in the object: its collection, its object's id, and each value in force that it leaves out.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Open;
use crate::board::TagId;
use crate::object::{Etag, Generation, Id, InForce, Object, Source};
use crate::policy::{Tag, Tags};
use crate::sample::Sample;

impl Tag {
    /// The collection of an organisation's tags, as an address names it.
    pub const COLLECTION: &'static str = "tags";

    /// Returns each value in force that the tag leaves out, by its field's name, with where it comes from: who besides an engineer may add it or remove it, and what must pass before a stage, each an empty list. Any other field that it leaves out means that it has no such effect, and puts no value in force.
    #[must_use]
    pub fn defaults(&self) -> BTreeMap<String, InForce> {
        // Taken apart whole, so that a field that the tag gains is asked here what its absence puts in force.
        let Self {
            means: _,
            group: _,
            set_by,
            route: _,
            card_type: _,
            accept: _,
            hold: _,
            runner: _,
            scope: _,
            require,
        } = self;
        let lists = [
            ("set_by", set_by.is_empty()),
            ("require", require.is_empty()),
        ];
        lists
            .into_iter()
            .filter(|(_, left_out)| *left_out)
            .map(|(name, _)| {
                let none = InForce {
                    value: Some(Value::Array(Vec::new())),
                    from: Open::Known(Source::Binary),
                };
                (name.to_owned(), none)
            })
            .collect()
    }
}

/// A tag's id is its object's, since both are a slug of one rule.
impl From<&TagId> for Id {
    fn from(tag: &TagId) -> Self {
        Self::named(tag.as_str())
    }
}

impl Sample for Object<Tag> {
    /// Returns each tag of the policy's sample as an object, in the order of their ids, each at its first generation.
    fn samples() -> Vec<Self> {
        let tags = Tags::samples().into_iter().flat_map(|tags| tags.tag);
        tags.zip(["c41f07", "08be52", "e6d930", "5a7c1b", "b09e44", "21fd86"])
            .map(|((id, tag), etag)| {
                let defaults = tag.defaults();
                Self::new(
                    Id::from(&id),
                    Etag::new(etag),
                    Generation::FIRST,
                    None,
                    tag,
                    defaults,
                )
            })
            .collect()
    }
}
