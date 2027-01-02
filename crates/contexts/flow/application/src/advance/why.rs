// SPDX-License-Identifier: Apache-2.0
//! Why a card waits, told to whoever reads the card. What the engine would read as it advanced the card at that moment is read here, with no lock and in a unit that reads one moment, and the flow's own judgement of it is asked: this file adds no rule of its own, and asks the board which ask holds a comment, and whether the reader is shown what the card's turn does.

#[cfg(test)]
mod tests;

use std::future::Future;

use access_application::{NoSignIn, SignInSecret, SignIns};
use board_application::{
    Card, Doing, Judging, Opened, Sender, SignedIn, Store, Words, bearer, caller, in_effect,
    judging, now, opened, person_at_a_page, shown_doing,
};
use flow_domain::{Attempt, Detail, KeptDoing, Known, Logged, Told, Unlogged, Unsaid};
use flow_ports::Readers;
use hidden_text::hides;
use wire::access::{Caller, OrganisationId};
use wire::board::AskKind;
use wire::flow::{AttemptIs, AttemptTold, CardWhy, DoingTold, PolicyRow};
use wire::log::Entry;
use wire::{Code, Open, Refusal, Time};

use super::filling::{barring_the_yes, bars_the_yes, situation, turns_stopped_by};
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

    /// Returns why the card waits that `named` names, by its id or its key, to `reader`, who is judged as whoever reads the card's view is, by the same function of the board's. What is told is the judgement that the engine asks, [`why`](flow_domain::why), on what the engine would read of the card at the same moment under the policy in force. Beside it stands, of that moment too, what is [told](flow_domain::told) of the attempt of the card's turn, with what the turn does to whom the board says, by [`shown_doing`], and with no word of it to anyone else. Nothing of the flow's is read of a card before its reader is let in, and nothing is locked or written.
    ///
    /// # Errors
    ///
    /// The failure of a store once the card was opened to its reader: of the flow's, as it says what it alone knows of the card; of the board's, as it says what the time is; or of access's, as the board says whether the reader is shown what the turn does. Any other refusal is the answer's own: what the board's [`opened`] refuses, `bad_ref`, `no_card`, of a card that the reader may not read as of one that is not there, `newer_card`, `busy` and `bug`; and, where no sentence says what holds of the card, `newer_card` where a newer program wrote it, and else `bug`, which says what holds and guesses nothing.
    fn why(
        &self,
        reader: SignedIn,
        named: &str,
    ) -> impl Future<Output = Result<Result<CardWhy, Box<Refusal>>, Failure>> + Send;
}

/// What the answers to the readers of one organisation's cards run on, and those to whoever asks how it stands: its stores, each bound to it. The program fills it.
pub struct CardParts<A, B, R> {
    /// The organisation.
    pub organisation: OrganisationId,
    /// Access's store, which says whose a token or a browser's sign-in is, and reads the grants of whoever reads.
    pub access: A,
    /// The board's store, in whose unit everything that is told is read.
    pub board: B,
    /// The flow's store, of what no line (of the log) says of a card, and of the organisation's pause.
    pub readers: R,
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
        let (judging, caller, opened) = match self.let_in(reader, named).await {
            Ok(opened) => opened,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let Opened { unit, card, lines } = opened;
        let read = self.readers.unlogged(unit, card.id).await;
        let (unit, unlogged) = read.map_err(Failure::Flow)?;
        let (unit, at) = now(&self.board, unit).await.map_err(Failure::Board)?;
        let (why, attempt) = match told(&card, &lines, &judging, &unlogged, at) {
            Ok(told) => told,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let Some(attempt) = attempt else {
            return Ok(Ok(why));
        };
        let words = self.shown(unit, &card, &judging, &caller, &attempt).await?;
        Ok(Ok(CardWhy {
            attempt: Some(published(attempt, words)),
            ..why
        }))
    }
}

impl<A, B, R> CardParts<A, B, R>
where
    A: SignIns<Unit = B::Unit>,
    B: Store,
{
    /// Opens the card that `named` names to `reader`, as the board's [`opened`] opens one to whoever reads its view, and returns it with the policy in force that it was judged under, and with who the reader is under that policy.
    ///
    /// # Errors
    ///
    /// What the board's [`judging`](board_application::judging) and [`opened`] refuse.
    async fn let_in(
        &self,
        reader: SignedIn,
        named: &str,
    ) -> Result<(Judging, Caller, Opened<B::Unit>), Box<Refusal>> {
        let (board, access) = (&self.board, &self.access);
        let judging = judging(board, access, Doing::Reading).await?;
        let caller = caller(reader, &judging);
        let sender = Sender {
            organisation: &self.organisation,
            caller: &caller,
        };
        let opened = opened(board, access, &judging, &sender, named).await?;
        Ok((judging, caller, opened))
    }

    /// Returns whether `caller`, who reads `card` under `judging`, is shown what the turn does whose attempt is `told`, as the board's [`shown_doing`] says, with the last of `unit`. They are not where no report has said it, and where this program does not know the turn's kind, by which the board judges.
    ///
    /// # Errors
    ///
    /// The failure of access's store.
    async fn shown(
        &self,
        unit: B::Unit,
        card: &Card,
        judging: &Judging,
        caller: &Caller,
        told: &Told,
    ) -> Result<Words, Failure> {
        let said = (told.reported.as_ref()).is_some_and(|reported| reported.doing.is_some());
        let Some(kind) = told.kind.filter(|_| said) else {
            return Ok(Words::Withheld);
        };
        let sender = Sender {
            organisation: &self.organisation,
            caller,
        };
        let shown = shown_doing(&self.access, unit, card, judging, &sender, kind).await;
        // The unit wrote nothing, and is dropped.
        shown.map(|(_, words)| words).map_err(Failure::Board)
    }
}

/// Returns why `card` waits at `now`, as it is published but for the attempt of its turn, by `lines`, every line (of the log) of it, by the policy in force, `judging`, and by what the store (of the flow) alone knows of it, `unlogged`; and, of the same, what is told of that attempt, where its turn runs.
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
) -> Result<(CardWhy, Option<Told>), Box<Refusal>> {
    let paused = unlogged.paused_since.and_then(|since| since.line);
    let read = (Logged::of(lines), situation(card, judging, paused));
    // Neither is missing of a card that was opened: it has a line, and its board is stated.
    let (Some(logged), Some(situation)) = read else {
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
    let published = CardWhy {
        station: why.station.map(Into::into),
        code: why.state.code().into(),
        says: why.state.says(),
        waits_on: why.state.waits_on().map(Into::into),
        policy: why.key.map(|key| PolicyRow {
            key,
            number: judging.policy,
        }),
        since: why.since,
        now: Some(now),
        revision: Some(card.revision),
        attempt: None,
    };
    Ok((published, flow_domain::told(&known)))
}

/// Returns `told`, what is told of an attempt, as it is published: with what its turn does, and whether that hides something, where `words` says that its reader is shown it, and with nothing of it otherwise.
fn published(told: Told, words: Words) -> AttemptTold {
    let Told {
        attempt,
        is,
        kind: _,
        reported,
        silent_at,
    } = told;
    let (reported_at, doing) = reported
        .map(|reported| (reported.at, reported.doing))
        .unzip();
    let doing = match words {
        Words::Shown => doing.flatten(),
        Words::Withheld => None,
    };
    let is = match is {
        Attempt::Offered => AttemptIs::Offered,
        Attempt::Claimed => AttemptIs::Claimed,
        Attempt::Started => AttemptIs::Started,
        Attempt::Leaving => AttemptIs::Leaving,
    };
    AttemptTold {
        turn: attempt.turn,
        attempt: attempt.attempt,
        is: is.into(),
        reported_at,
        silent_at,
        doing: doing.map(|KeptDoing { says, since }| DoingTold {
            says_hides: hides(says.as_str()),
            says: says.as_str().to_owned(),
            since,
        }),
    }
}

/// Returns what the board reads of `card` under the policy in force, `judging`, that no step of it reads and that is told of it.
fn detail(card: &Card, judging: &Judging) -> Detail {
    let asks = card.asks.values();
    let (open, settled): (Vec<_>, Vec<_>) = asks.partition(|ask| ask.settled.is_none());
    // An ask that holds a comment is not told, and its settling is not named here: a build that
    // waits for what becomes of one, its consult's answer, has a state of its own, and no agent
    // waits for any other.
    let open = open.into_iter().filter(|ask| !ask.holds_a_comment());
    let held = Open::Known(AskKind::Held);
    let settled: Vec<_> = (settled.into_iter())
        .filter(|ask| ask.put.kind != held)
        .collect();
    let acceptance = Open::Known(AskKind::Acceptance);
    let for_a_yes = settled.iter().filter(|ask| ask.put.kind == acceptance);
    let barring =
        in_effect(card.tags.values(), &judging.tags).find(|(_, declared)| bars_the_yes(declared));
    Detail {
        asks: open.map(|ask| (ask.put.ask, ask.put.to.clone())).collect(),
        asked_for_a_yes: for_a_yes.map(|ask| ask.put.ask).collect(),
        settled: settled.iter().map(|ask| ask.put.ask).collect(),
        barred_by: barring.map(|(tag, _)| tag.clone()),
        bars: barring_the_yes(&judging.tags),
        holds: turns_stopped_by(&judging.tags),
        card_type: card.card_type.clone(),
    }
}

/// Refuses to say why `card` waits, since what holds of it, `holds`, has no sentence: a card that a newer program wrote is a newer program's to tell, and any other is this program's own want, said as it stands.
fn unsaid(card: &Card, holds: Unsaid) -> Box<Refusal> {
    let code = match holds {
        Unsaid::Newer => Code::NewerCard,
        Unsaid::NoOneHolds | Unsaid::OpenThoughDone | Unsaid::AtOdds => Code::Bug,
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
