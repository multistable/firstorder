// SPDX-License-Identifier: Apache-2.0
//! The client, and the calls of the cards, the reads of the policy, of how the organisation stands, of the repositories and of who the caller is, those of the tokens, the calls of a pool's runner and those of what runs a turn, each answered with the type that it asks for or with the refusal whole.

use std::fmt::{self, Debug, Formatter};
use std::num::NonZeroU32;

use serde::de::DeserializeOwned;
use serde::{Serialize, Serializer};
use serde_json::Value;
use wire::access::{CallerView, TokenId, TokenView};
use wire::board::{
    AsksPage, CardFilter, CardId, CardView, CardsPage, Command, CommandKey, Committed, Create, Seq,
    TurnCard,
};
use wire::flow::{
    Acknowledged, CardWhy, ClaimAnswer, ClaimCall, EndCall, OrganisationState, RegisterCall,
    ReportAnswer, ReportCall, RetireCall, ReturnAnswer, ReturnCall, TurnNumber,
};
use wire::object::{Id, Object};
use wire::policy::PolicyWhole;
use wire::{Code, Envelope, Page};

use crate::call::{Call, Response, Stop, Transport};

/// A result as the server wrote it, read as the type that the call asks for: what a newer server wrote that this program does not know, a field, a kind or a value of a set that grows, is kept in what it wrote, and is written again as it came.
#[derive(Clone, PartialEq)]
pub struct Read<R> {
    /// The result, read as its type.
    pub value: R,
    /// The result, as the server wrote it, with whatever secret it holds: a `claim` is answered with an attempt's token, and a `report` may be.
    pub written: Value,
}

impl<R: Debug> Debug for Read<R> {
    /// Writes the result as its type does, which keeps a secret of its own out, and never what the server wrote, where the same secret stands as it came.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Read")
            .field("value", &self.value)
            .finish_non_exhaustive()
    }
}

impl<R> Serialize for Read<R> {
    /// Writes the result as the server wrote it.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.written.serialize(serializer)
    }
}

/// The client of the server, over one transport.
#[derive(Clone, Copy)]
pub struct Client<'a> {
    /// What carries each call.
    pub(crate) transport: &'a dyn Transport,
}

impl<'a> Client<'a> {
    /// Returns the client that calls the server over `transport`.
    #[must_use]
    pub fn new(transport: &'a dyn Transport) -> Self {
        Self { transport }
    }

    /// Creates the card that `create` names, under `key`, and returns what the command wrote.
    ///
    /// # Errors
    ///
    /// The server's refusal, whole; or what the transport says of a call that nothing answered, or of an answer that is no envelope.
    pub fn create(&self, create: &Create, key: &CommandKey) -> Result<Read<Committed>, Box<Stop>> {
        self.called(&Call::Create { create, key })
    }

    /// Sends `command`, any but `create`, to the card that `card` names, by its id or the card's key, under `key`, the command's key, expecting the card at the revision `expect` where it is given, and returns what the command wrote.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `stale` where the card is at another revision than `expect`.
    pub fn send(
        &self,
        card: &str,
        command: &Command,
        key: &CommandKey,
        expect: Option<NonZeroU32>,
    ) -> Result<Read<Committed>, Box<Stop>> {
        self.called(&Call::Send {
            card,
            command,
            key,
            expect,
        })
    }

    /// Returns the card that `card` names, by its id or its key, as the caller sees it. A turn reads its own card and no other, by its id.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); and, before any call, `no_turn` where a turn calls and `card` is not its own card's id.
    pub fn card(&self, card: &str) -> Result<Read<CardView>, Box<Stop>> {
        let call = Call::Read { card };
        let Some(own) = self.transport.attempt() else {
            return self.called(&call);
        };
        let own = own.card.to_string();
        if card != own {
            return Err(Box::new(not_its_own(card, &own)));
        }
        let Read { value, mut written } = self.called::<TurnCard>(&call)?;
        let written = written.get_mut("card").map(Value::take);
        Ok(Read {
            value: value.card,
            written: written.unwrap_or_default(),
        })
    }

    /// Returns why the card waits that `card` names, by its id or its key.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn why(&self, card: &str) -> Result<Read<CardWhy>, Box<Stop>> {
        self.called(&Call::Why { card })
    }

    /// Returns a page of the open cards that the caller reads, narrowed by `filter`, `limit` of them at the most: the newest first, from the one after that which the line `after` created, or from the newest where it is absent; and beside it the counts of the whole list.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn cards(
        &self,
        filter: &CardFilter,
        after: Option<Seq>,
        limit: usize,
    ) -> Result<Read<CardsPage>, Box<Stop>> {
        self.called(&Call::List {
            filter,
            after,
            limit,
        })
    }

    /// Returns a page of the asks that wait for the caller on the open cards that they read, or of every one of `card` that is not settled where it is given, `limit` of them at the most: the one put first first, from the one after that which the line `after` put, or from the first where it is absent; and beside it what is so of the whole list.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn asks(
        &self,
        card: Option<CardId>,
        after: Option<Seq>,
        limit: usize,
    ) -> Result<Read<AsksPage>, Box<Stop>> {
        self.called(&Call::Asks { card, after, limit })
    }

    /// Returns the policy in force of the caller's organisation, whole: its number, and the text of each of its files as it was written.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `not_permitted` with the first of the permissions of the read that the caller lacks.
    pub fn policy(&self) -> Result<Read<PolicyWhole>, Box<Stop>> {
        self.called(&Call::Policy)
    }

    /// Returns how the caller's organisation stands: its pause, while one stands, whether its policy names a repository, and whether a turn was ever begun.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `not_permitted` to whoever may not read the boards of the whole organisation.
    pub fn state(&self) -> Result<Read<OrganisationState>, Box<Stop>> {
        self.called(&Call::State)
    }

    /// Returns whom the server takes the caller for, by the token that it is called with: their organisation, their sort, their actor, and when the token ends.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `not_signed_in` for a token that it does not keep, and `token_ended` for one that has ended.
    pub fn caller(&self) -> Result<Read<CallerView>, Box<Stop>> {
        self.called(&Call::Caller)
    }

    /// Returns a page of the repositories that the policy in force of the caller's organisation lists, each as an object, `limit` of them at the most: in the order of their ids, from the one after `after`, or from the first where it is absent. Each spec is read as it came, so that one of a newer server is read too.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn repositories(
        &self,
        after: Option<&Id>,
        limit: usize,
    ) -> Result<Read<Page<Object<Value>>>, Box<Stop>> {
        self.called(&Call::Repositories { after, limit })
    }

    /// Returns the repository `repository`, as the policy in force of the caller's organisation says it, its spec read as it came, as [`repositories`](Self::repositories) reads each.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `no_object` where the policy lists none of that id.
    pub fn repository(&self, repository: &Id) -> Result<Read<Object<Value>>, Box<Stop>> {
        self.called(&Call::Repository { repository })
    }

    /// Returns a page of the tokens of the caller's organisation that have not ended, or of the caller's own alone where they may not read the others, `limit` of them at the most: in the order of their ids, from the one after `after`, or from the first where it is absent.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn tokens(
        &self,
        after: Option<TokenId>,
        limit: usize,
    ) -> Result<Read<Page<TokenView>>, Box<Stop>> {
        self.called(&Call::Tokens { after, limit })
    }

    /// Ends the token `token` before its time, and returns it as it then stands.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create); among the server's refusals, `not_permitted` where it is not the caller's own and they may not end another's, or may not know whether there is one of that id, and `no_object` where there is none.
    pub fn end_token(&self, token: TokenId) -> Result<Read<TokenView>, Box<Stop>> {
        self.called(&Call::EndToken { token })
    }

    /// Makes the call `register` of `pool`, as `call` says, and returns that it was taken.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn register(
        &self,
        pool: &Id,
        call: &RegisterCall,
    ) -> Result<Read<Acknowledged>, Box<Stop>> {
        self.called(&Call::Register { pool, call })
    }

    /// Makes the call `claim` of `pool`, as `call` says, and returns what the pool is handed, or that its caller is to retire.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn claim(&self, pool: &Id, call: &ClaimCall) -> Result<Read<ClaimAnswer>, Box<Stop>> {
        self.called(&Call::Claim { pool, call })
    }

    /// Makes the call `return` of `pool`, as `call` says, and returns that it was taken, or that its caller is to retire.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn hand_back(&self, pool: &Id, call: &ReturnCall) -> Result<Read<ReturnAnswer>, Box<Stop>> {
        self.called(&Call::Return { pool, call })
    }

    /// Makes the call `retire` of `pool`, as `call` says, and returns that it was taken.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn retire(&self, pool: &Id, call: &RetireCall) -> Result<Read<Acknowledged>, Box<Stop>> {
        self.called(&Call::Retire { pool, call })
    }

    /// Makes the `report` of an attempt of `card`'s turn `turn`, as `call` says, and returns whether the attempt goes on, with the token to show from then on where it is given one anew.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn report(
        &self,
        card: CardId,
        turn: TurnNumber,
        call: &ReportCall,
    ) -> Result<Read<ReportAnswer>, Box<Stop>> {
        self.called(&Call::Report { card, turn, call })
    }

    /// Makes the `end` of an attempt of `card`'s turn `turn`, as `call` says, and returns that it was taken.
    ///
    /// # Errors
    ///
    /// As [`create`](Self::create).
    pub fn end(
        &self,
        card: CardId,
        turn: TurnNumber,
        call: &EndCall,
    ) -> Result<Read<Acknowledged>, Box<Stop>> {
        self.called(&Call::End { card, turn, call })
    }

    /// Returns what the server answered `call` with: its result, read as `R` and as written, or its refusal whole. An envelope whose result does not read as `R` is no answer to the call, as a body that is no envelope is not.
    fn called<R: DeserializeOwned>(&self, call: &Call<'_>) -> Result<Read<R>, Box<Stop>> {
        let Response {
            status: _,
            body,
            unread,
        } = self.transport.call(call)?;
        let Ok(envelope) = serde_json::from_slice::<Envelope<Value>>(&body) else {
            return Err(Box::new(unread));
        };
        let written = envelope
            .into_result()
            .map_err(|(refusal, fix)| Box::new(Stop { refusal, fix }))?;
        match R::deserialize(&written) {
            Ok(value) => Ok(Read { value, written }),
            Err(_) => Err(Box::new(unread)),
        }
    }
}

/// Returns the refusal of a turn's read of the card that it names as `card`, where its own has the id `own`: its fix is the line that reads the turn's own.
fn not_its_own(card: &str, own: &str) -> Stop {
    Stop::new(
        Code::NoTurn,
        &format!(
            "The line reads the card `{card}`, and a turn reads its own card and no other, by that card's id."
        ),
        &format!(
            "Run `firstorder card show {own}`, and name the turn's card by that id in each line."
        ),
    )
}
