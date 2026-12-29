// SPDX-License-Identifier: Apache-2.0
//! A pool as an object: the spec that its maker writes of it, the slots in force where the spec states none, and what the making of one takes and answers, with the pool's token beside the object and never in it.

use std::collections::BTreeMap;
use std::fmt::{self, Debug, Formatter};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::object::{Etag, Generation, Id, InForce, Object, Source, Write};
use crate::sample::Sample;
use crate::{Code, Location, Open, Problem, Problems, Refusal};

/// What a pool's maker writes of it: each field that they give, and none that they leave out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PoolSpec {
    /// How many turns of each kind of session the pool runs at once. Absent where it is one of each.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-default-from" = "binary"))]
    pub slots: Option<PoolSlots>,
}

/// How many turns of each kind of session a pool runs at once: its slots, every kind stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PoolSlots {
    /// How many builds.
    pub build: u16,
    /// How many investigations.
    pub investigate: u16,
}

impl PoolSpec {
    /// The collection of an organisation's pools, as an address names it.
    pub const COLLECTION: &'static str = "pools";

    /// Reads `body`, the body of the making of the pool that the address names `address`, and returns the spec that it writes.
    ///
    /// # Errors
    ///
    /// Refuses the body `invalid` as [`Write::read`] does, and at `managed_by` where it names a manager, since nothing keeps who manages a pool yet.
    pub fn written(address: &Id, body: &Value) -> Result<Self, Box<Refusal>> {
        let Write { spec, managed_by } = Write::<Self>::read(address, body)?;
        if managed_by.is_none() {
            return Ok(spec);
        }
        let problem = Problem::at(
            Location::value(&["managed_by"]),
            "Nothing keeps who manages a pool yet, so its making names no manager.",
        );
        Err(Box::new(Problems::refusal(
            Code::Invalid,
            "write",
            &problem,
            &[],
        )))
    }

    /// Returns the slots in force of the pool whose spec this is, and each value that the spec leaves out, by its field's name, with where it comes from: one slot of each kind of session, from the program.
    #[must_use]
    pub fn in_force(&self) -> (PoolSlots, BTreeMap<String, InForce>) {
        // Taken apart whole, so that a field that the spec gains is told as a default too.
        let Self { slots } = *self;
        if let Some(slots) = slots {
            return (slots, BTreeMap::new());
        }
        let slots = PoolSlots {
            build: 1,
            investigate: 1,
        };
        let PoolSlots { build, investigate } = slots;
        let value = json!({ "build": build, "investigate": investigate });
        let from = Open::Known(Source::Binary);
        let taken = InForce {
            value: Some(value),
            from,
        };
        (slots, BTreeMap::from([("slots".to_owned(), taken)]))
    }
}

/// What the making of a pool takes: what its maker writes of it. It may hold also the object that a read answered, whose `id` is then the address's, and whose fields that are the server's own are dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PoolMake {
    /// The pool's spec. Absent where its maker leaves every field of it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spec: Option<PoolSpec>,
}

/// The token of a pool, as it is written, which its runner (of a pool) shows with each call.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct PoolToken(#[schemars(length(min = 1))] String);

impl PoolToken {
    /// Returns the token written `text`.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// Returns the token as its runner (of a pool) shows it.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl Debug for PoolToken {
    /// Writes that it is a pool's token, and never the token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("PoolToken(…)")
    }
}

/// What the making of a pool answers: the pool as it now stands, and its token, which no later answer holds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PoolMade {
    /// The pool, which never holds its token.
    pub pool: Object<PoolSpec>,
    /// The pool's token, shown here once: the program keeps its hash alone, and cannot show it again.
    pub token: PoolToken,
}

impl Sample for PoolSpec {
    /// Returns the spec of a pool whose maker wrote nothing, and of one that runs three builds and no investigation.
    fn samples() -> Vec<Self> {
        let slots = PoolSlots {
            build: 3,
            investigate: 0,
        };
        vec![Self::default(), Self { slots: Some(slots) }]
    }
}

impl Sample for PoolMake {
    /// Returns the making of a pool whose maker writes no spec, and one of each sample of a spec.
    fn samples() -> Vec<Self> {
        let written = PoolSpec::samples().into_iter().map(Some);
        std::iter::once(None)
            .chain(written)
            .map(|spec| Self { spec })
            .collect()
    }
}

impl Sample for PoolMade {
    /// Returns the pool `main` as it was made of each sample of its spec, with its token.
    fn samples() -> Vec<Self> {
        PoolSpec::samples()
            .into_iter()
            .zip(["7d41c8", "b05e92"])
            .map(|(spec, etag)| {
                let (_, defaults) = spec.in_force();
                let id = Id::named("main");
                Self {
                    pool: Object::new(id, Etag::new(etag), Generation::FIRST, None, spec, defaults),
                    token: PoolToken::new("a-pool-token".to_owned()),
                }
            })
            .collect()
    }
}
