// SPDX-License-Identifier: Apache-2.0
//! A token that access keeps, as anybody but its bearer knows it: its id, its type (of a token), what the list of the tokens tells of it, and the line of the log that says who ended it before its time. None of them holds its text, nor the hash by which it is kept.

use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::board::{ActorId, id};
use crate::object::Id;
use crate::{Code, Grows, Open, Refusal, Sample, Time};

id!(
    /// A token's id, which the store draws at random as it keeps the token, and by which whoever lists the tokens or ends one names it. It opens nothing, and nothing of the token is read from it.
    TokenId,
    "token"
);

/// The type (of a token): whom a token is given to, from a set that may grow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[schemars(transform = crate::open::open)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    /// A person's own machine, which acts as that person.
    Laptop,
    /// A pool, whose runner (of a pool) shows it.
    Pool,
    /// An automation: a program of the organisation's own, such as its CI, which acts as itself.
    Automation,
}

impl Grows for TokenType {}

/// A token as the list of the tokens tells of it, and as the end of one answers it. Nothing in it opens anything: its text was shown once, as it was made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TokenView {
    /// Its id, by which it is ended.
    pub id: TokenId,
    /// Its type.
    pub r#type: Open<TokenType>,
    /// Whose it is, by their actor's id. Absent for a pool's, which is no actor's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<ActorId>,
    /// The pool whose it is, by the pool's id. Absent for any other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<Id>,
    /// When it was made.
    pub made: Time,
    /// When it ends, from when on it opens nothing. For one that was ended before its time, when it was.
    pub ends: Time,
}

impl Sample for TokenView {
    /// Returns the three tokens whose ends the samples of [`TokenEnded`] tell.
    fn samples() -> Vec<Self> {
        let of = |ended: TokenEnded| Self {
            id: ended.token,
            r#type: ended.r#type,
            actor: ended.actor,
            pool: ended.pool,
            made: Time::sample(),
            ends: Time::sample(),
        };
        TokenEnded::samples().into_iter().map(of).collect()
    }
}

/// The payload of `token.ended`: a token was ended before its time, and opens no request that comes after. Who ended it, and when, are the line's own actor and time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TokenEnded {
    /// The token, by its id.
    pub token: TokenId,
    /// Its type.
    pub r#type: Open<TokenType>,
    /// Whose it was, by their actor's id. Absent for a pool's, which is no actor's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor: Option<ActorId>,
    /// The pool whose it was, by the pool's id. Absent for any other.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<Id>,
}

impl Sample for TokenEnded {
    /// Returns a person's, by their laptop; a pool's; and an automation's.
    fn samples() -> Vec<Self> {
        let of = |token: u128, r#type: TokenType| Self {
            token: TokenId::numbered(token),
            r#type: r#type.into(),
            actor: None,
            pool: None,
        };
        vec![
            Self {
                actor: Some(ActorId::numbered(4)),
                ..of(7, TokenType::Laptop)
            },
            Self {
                pool: Some(Id::named("main")),
                ..of(8, TokenType::Pool)
            },
            Self {
                actor: Some(ActorId::numbered(5)),
                ..of(9, TokenType::Automation)
            },
        ]
    }
}
