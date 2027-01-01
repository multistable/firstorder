// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, told to whoever reads the card. What the engine would read as it advanced the card at that moment is read here, with no lock and in a unit that reads one moment, and the flow's own judgement of it is asked: this file adds no rule of its own, but that no agent waits for what becomes of a comment that is held.

use std::future::Future;

use access_application::{NoSignIn, SignInSecret, SignIns};
use board_application::{
    Acceptance, Card, Doing, Judging, Opened, Sender, SignedIn, Store, bearer, caller, in_effect,
    judging, now, opened, person_at_a_page, token_at,
};
use flow_domain::{Detail, Known, Logged, Unlogged, Unsaid};
use flow_ports::Readers;
use wire::access::OrganisationId;
use wire::board::AskKind;
use wire::flow::{CardWhy, PolicyRow};
use wire::log::Entry;
use wire::{Code, Open, Refusal, Time};

use super::filling::{situation, turns_stopped_by};
use crate::Token;
use crate::failure::Failure;

/// What a reader of one organisation's cards asks the flow of them, as one value that holds what it runs on: an endpoint calls it, and knows no store.
pub trait CardCalls: Send + Sync {
    /// Returns whose live token `token` is, before the policy in force is read. It opens no unit and writes nothing.
    ///
    /// # Errors
    ///
    /// The refusal of a token that signs nobody in, and `busy` or `bug` where access's store fails, as the board's [`bearer`] says.
    fn reader_of(
        &self,
        token: &Token,
    ) -> impl Future<Output = Result<SignedIn, Box<Refusal>>> + Send;

    /// Returns the person whom the browser that shows `secret` is signed in as, at a page, before the policy in force is read, or why it is signed in as nobody. To find the sign-in is to use it, as the board's [`person_at_a_page`] says, which is all that it writes.
    ///
    /// # Errors
    ///
    /// `busy` and `bug` where access's store fails.
    fn reader_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> impl Future<Output = Result<Result<SignedIn, NoSignIn>, Box<Refusal>>> + Send;

    /// Returns why the card waits that `named` names, by its id or its key, to `reader`, who is judged as whoever reads the card's view is, by the same function of the board's. What is told is the judgement that the engine asks, [`why`](flow_domain::why), on what the engine would read of the card at the same moment under the policy in force. Nothing of the flow's is read of a card before its reader is let in, and nothing is locked or written.
    ///
    /// # Errors
    ///
    /// The failure of a store once the card was opened to its reader: of the flow's, as it says what it alone knows of the card, or of the board's, as it says what the time is. Any other refusal is the answer's own: what the board's [`opened`] refuses, `bad_ref`, `no_card`, of a card that the reader may not read as of one that is not there, `newer_card`, `busy` and `bug`; and, where no sentence says what holds of the card, `newer_card` where a newer program wrote it, and else `bug`, which says what holds and guesses nothing.
    fn why(
        &self,
        reader: SignedIn,
        named: &str,
    ) -> impl Future<Output = Result<Result<CardWhy, Box<Refusal>>, Failure>> + Send;
}

/// What the answers to the readers of one organisation's cards run on: its stores, each bound to it. The program fills it.
pub struct CardParts<A, B, R> {
    /// The organisation.
    pub organisation: OrganisationId,
    /// Access's store, which says whose a token or a browser's sign-in is, and reads the grants of whoever reads.
    pub access: A,
    /// The board's store, in whose unit everything of the card is read.
    pub board: B,
    /// The flow's store, of what no line (of the log) says of a card.
    pub readers: R,
}

/// Returns the token that a request shows as `shown`, a laptop's or an automation's, where the organisation that its text names is `org`, the text that the request's address gives for its organisation; or the refusal of one that signs nobody in there. It asks no store.
///
/// # Errors
///
/// `not_signed_in` and `no_organisation`, as the board's [`token_at`] says, which reads the tokens of the card's view.
pub fn reader_token_at(org: &str, shown: Option<&str>) -> Result<Token, Box<Refusal>> {
    token_at(org, shown)
}

impl<A, B, R> CardCalls for CardParts<A, B, R>
where
    A: SignIns<Unit = B::Unit>,
    B: Store,
    R: Readers<Unit = B::Unit>,
{
    async fn reader_of(&self, token: &Token) -> Result<SignedIn, Box<Refusal>> {
        bearer(&self.access, token, Doing::Reading).await
    }

    async fn reader_at_a_page(
        &self,
        secret: &SignInSecret,
    ) -> Result<Result<SignedIn, NoSignIn>, Box<Refusal>> {
        person_at_a_page(&self.access, secret, Doing::Reading).await
    }

    async fn why(
        &self,
        reader: SignedIn,
        named: &str,
    ) -> Result<Result<CardWhy, Box<Refusal>>, Failure> {
        let (judging, Opened { unit, card, lines }) = match self.let_in(reader, named).await {
            Ok(opened) => opened,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let read = self.readers.unlogged(unit, card.id).await;
        let (unit, unlogged) = read.map_err(Failure::Flow)?;
        let (unit, at) = now(&self.board, unit).await.map_err(Failure::Board)?;
        drop(unit);
        Ok(told(&card, &lines, &judging, &unlogged, at))
    }
}

impl<A, B, R> CardParts<A, B, R>
where
    A: SignIns<Unit = B::Unit>,
    B: Store,
{
    /// Opens the card that `named` names to `reader`, as the board's [`opened`] opens one to whoever reads its view, and returns it with the policy in force that it was judged under.
    ///
    /// # Errors
    ///
    /// What the board's [`judging`](board_application::judging) and [`opened`] refuse.
    async fn let_in(
        &self,
        reader: SignedIn,
        named: &str,
    ) -> Result<(Judging, Opened<B::Unit>), Box<Refusal>> {
        let (board, access) = (&self.board, &self.access);
        let judging = judging(board, access, Doing::Reading).await?;
        let caller = caller(reader, &judging);
        let sender = Sender {
            organisation: &self.organisation,
            caller: &caller,
        };
        let opened = opened(board, access, &judging, &sender, named).await?;
        Ok((judging, opened))
    }
}

/// Returns why `card` waits at `now`, as it is published, by `lines`, every line (of the log) of it, by the policy in force, `judging`, and by what the store (of the flow) alone knows of it, `unlogged`.
///
/// # Errors
///
/// What [`unsaid`] refuses, where no sentence says what holds of the card.
fn told(
    card: &Card,
    lines: &[Entry],
    judging: &Judging,
    unlogged: &Unlogged,
    now: Time,
) -> Result<CardWhy, Box<Refusal>> {
    // Neither is missing of a card that was opened: it has a line, and its board is stated.
    let (Some(logged), Some(situation)) = (Logged::of(lines), situation(card, judging)) else {
        return Err(Box::new(Refusal::new(
            Code::Bug,
            &format!(
                "The card `{}` was read with no line, or on a board that the policy in force does not state.",
                card.id
            ),
        )));
    };
    let known = Known {
        logged: &logged,
        situation: &situation,
        detail: &detail(card, judging),
        unlogged,
        now,
    };
    let why = flow_domain::why(&known).map_err(|holds| unsaid(card, holds))?;
    Ok(CardWhy {
        station: why.station.map(Into::into),
        code: why.state.code().into(),
        says: why.state.says(),
        waits_on: why.state.waits_on().map(Into::into),
        policy: why.rule.map(|rule| PolicyRow {
            rule,
            number: judging.policy,
        }),
        since: why.since,
    })
}

/// Returns what the board reads of `card` under the policy in force, `judging`, that no step of it reads and that is told of it.
fn detail(card: &Card, judging: &Judging) -> Detail {
    // By an ask of the kind `held`, an agent's words wait for the engineer, and no agent waits for what becomes of them.
    let held = Open::Known(AskKind::Held);
    let asks = card.asks.values();
    let open = asks.filter(|ask| ask.settled.is_none() && ask.put.kind != held);
    let barring = in_effect(card.tags.values(), &judging.tags)
        .find(|(_, declared)| declared.acceptance == Some(Acceptance::Nobody));
    Detail {
        asks: open.map(|ask| (ask.put.ask, ask.put.to.clone())).collect(),
        barred_by: barring.map(|(tag, _)| tag.clone()),
        holds: turns_stopped_by(&judging.tags),
        card_type: card.card_type.clone(),
    }
}

/// Refuses to say why `card` waits, since what holds of it, `holds`, has no sentence: a card that a newer program wrote is a newer program's to tell, and any other is this program's own want, said as it stands.
fn unsaid(card: &Card, holds: Unsaid) -> Box<Refusal> {
    let code = match holds {
        Unsaid::Newer => Code::NewerCard,
        Unsaid::NoOneHolds
        | Unsaid::OpenThoughDone
        | Unsaid::OrganisationPaused
        | Unsaid::AtOdds => Code::Bug,
    };
    Box::new(Refusal::new(
        code,
        &format!(
            "This program has no sentence for why the card `{}` waits: {}.",
            card.id,
            holds.says()
        ),
    ))
}
