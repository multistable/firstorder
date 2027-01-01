// SPDX-License-Identifier: Apache-2.0
//! The id of a consent: what a member (of an organisation) brought back from an outside service, where whoever owns an account there gave the program's app to it.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::board::id;
use crate::{Code, Refusal};

id!(
    /// A consent's id, which whatever keeps the consent makes at random, and by which whatever acts on it names it: so the code that came with the consent is never what names it.
    ConsentId,
    "consent"
);
