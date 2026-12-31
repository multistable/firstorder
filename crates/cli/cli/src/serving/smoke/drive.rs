// SPDX-License-Identifier: Apache-2.0
//! A card's walk as it is made: the calls to the server, one after another, and the rests between them. What a line shows, [`Walk`] judges.

use std::time::Duration;

use client::{Client, Read, Stop};
use wire::board::{Close, Closing, Command, CommandKey, Committed, Create, Seq};
use wire::log::FeedPage;
use wire::{Code, Saying, Step, Walked};

use super::failure::Failure;
use super::waits::{self, PLAYED};
use super::walk::Walk;
use super::{Rested, Timer};

/// How long the walk rests between two reads of the feed, and before it makes again a call that the server did not answer.
const REST: Duration = Duration::from_secs(1);

/// The two commands of a walk, each under its own key, so that one sent again is the same command.
pub(super) struct Commands {
    /// What creates the card.
    pub(super) create: Create,
    /// The create's key.
    pub(super) created_by: CommandKey,
    /// The close's key.
    pub(super) closed_by: CommandKey,
}

/// Why a walk ended before it was whole.
pub(super) enum Halt {
    /// It failed.
    Failed(Failure),
    /// The server refused a call of it, or did not answer for as long as the step may take.
    Refused(Box<Stop>),
}

impl From<Failure> for Halt {
    fn from(failure: Failure) -> Self {
        Self::Failed(failure)
    }
}

/// What a walk leaves of its card.
pub(super) enum Left {
    /// No card: the server itself refused to create it, the first time that it was asked, or it was never asked.
    Nothing,
    /// A card that is not open: the command closed it by this line; or, where there is none, the server answered the close that it is closed already, or that there is no such card.
    Closed(Option<Seq>),
    /// A card that may be open, since the server did not answer that it closed it.
    Open,
}

/// A walk that is over.
pub(super) struct Over {
    /// Each step seen, in the walk's order.
    pub(super) steps: Vec<Walked>,
    /// What it leaves of its card.
    pub(super) left: Left,
    /// Why it ended before it was whole, where it did.
    pub(super) halted: Result<(), Halt>,
}

/// A walk that is being made.
pub(super) struct Drive<'a> {
    /// The client of the server.
    pub(super) client: Client<'a>,
    /// What counts the time since the command began, and rests.
    pub(super) timer: Box<dyn Timer>,
    /// How long the walk may wait for all its steps before the close, where the caller says it.
    pub(super) within: Option<Duration>,
    /// What writes each line that the command says before its answer.
    pub(super) say: &'a mut dyn FnMut(&Saying) -> bool,
    /// The walk, as far as its lines have shown it.
    pub(super) walk: Walk,
    /// The line after which the feed is read on; none for the log's first.
    pub(super) after: Option<Seq>,
}

impl Drive<'_> {
    /// Walks the card that `commands` creates: creates it, waits for each step until its turn's end, and closes it, whatever the end was, but where no try of the create may have been kept, as [`unsure`] says. The close is sent for as long as it may take whatever `within` says, and once alone where the program was asked to end, since each rest is then over at once.
    pub(super) fn over(mut self, commands: &Commands) -> Over {
        let mut kept = false;
        let made = self.insist(self.bound(Step::Created), |client| {
            let made = client.create(&commands.create, &commands.created_by);
            kept |= made.as_ref().is_err_and(|stop| unsure(stop));
            made
        });
        let played = match made {
            Err(halted) if !kept => {
                return Over {
                    steps: Vec::new(),
                    left: Left::Nothing,
                    halted: Err(halted),
                };
            }
            made => made.and_then(|made| self.play(&made.value)),
        };
        let (card, close) = (commands.create.id.to_string(), closing(&played));
        let closed = self.insist(self.bound(Step::Closed), |client| {
            client.send(&card, &close, &commands.closed_by, None)
        });
        let left = left(&closed);
        let halted = played.and_then(|()| {
            self.walk.wrote(&closed?.value.seqs);
            self.until(&[Step::Closed])
        });
        Over {
            steps: self.walk.seen(),
            left,
            halted,
        }
    }

    /// Waits for each step that the log shows by itself, once the create wrote `made`, reading from the create's own first line on.
    fn play(&mut self, made: &Committed) -> Result<(), Halt> {
        self.walk.wrote(&made.seqs);
        let before = |first: &Seq| Seq::new(first.get().get().saturating_sub(1));
        self.after = made.seqs.first().and_then(before);
        self.until(&PLAYED)
    }

    /// Waits for each of `steps`, in their order.
    fn until(&mut self, steps: &[Step]) -> Result<(), Halt> {
        while let Some(step) = self.walk.awaited(steps) {
            self.wait(step)?;
        }
        Ok(())
    }

    /// Reads the feed until a line has shown `step`, from now until its bound is past, and not once where `within` leaves the step no time, so that one call alone may be under way as that time ends. While the server is away it reads on, since a server that is being replaced comes back.
    fn wait(&mut self, step: Step) -> Result<(), Halt> {
        let waited = self.bound(step);
        if waited.is_zero() {
            return Err(Failure::Late { step, waited }.into());
        }
        let until = self.timer.passed().saturating_add(waited);
        loop {
            let away = self.read()?;
            if self.walk.awaited(&[step]).is_none() {
                return Ok(());
            }
            if !self.rested(until)? {
                let late = Failure::Late { step, waited };
                return Err(away.map_or_else(|| late.into(), Halt::Refused));
            }
        }
    }

    /// Reads a page of the card's lines, and says each step that it shows. Returns the refusal of a server that is away for now; none where it answered.
    fn read(&mut self) -> Result<Option<Box<Stop>>, Halt> {
        let card = Some(self.walk.card());
        let page = match self.client.feed(self.after, card, FeedPage::MOST) {
            Ok(page) => page,
            Err(stop) if stop.refusal.retryable() => return Ok(Some(stop)),
            Err(stop) => return Err(Halt::Refused(stop)),
        };
        self.after = page.end.value.after.or(self.after);
        for item in &page.items {
            if let Some(walked) = self.walk.judge(&item.written)?
                && !(self.say)(&Saying::Step(walked))
            {
                return Err(Failure::Interrupted.into());
            }
        }
        Ok(None)
    }

    /// Makes `call` until the server answers it, from now until `bound` is past, and once at the least.
    ///
    /// # Errors
    ///
    /// The server's refusal, or, where it did not answer in that time, why the last call was not answered; and that the program was asked to end, before it makes the call again.
    fn insist<R>(
        &mut self,
        bound: Duration,
        mut call: impl FnMut(&Client<'_>) -> Result<R, Box<Stop>>,
    ) -> Result<R, Halt> {
        let until = self.timer.passed().saturating_add(bound);
        loop {
            let stop = match call(&self.client) {
                Ok(answer) => return Ok(answer),
                Err(stop) => stop,
            };
            if !stop.refusal.retryable() || !self.rested(until)? {
                return Err(Halt::Refused(stop));
            }
        }
    }

    /// Rests before another try, and returns whether there is time for one, which there is not once `until`, counted since the command began, is past.
    ///
    /// # Errors
    ///
    /// That the program was asked to end.
    fn rested(&mut self, until: Duration) -> Result<bool, Halt> {
        let left = until.saturating_sub(self.timer.passed());
        if left.is_zero() {
            return Ok(false);
        }
        match self.timer.rest(REST.min(left)) {
            Rested::Whole => Ok(true),
            Rested::Interrupted => Err(Failure::Interrupted.into()),
        }
    }

    /// Returns how long the walk may wait for `step` from now on: its longest wait, and no more than `within` leaves, but for the close, which leaves no card open.
    fn bound(&self, step: Step) -> Duration {
        let longest = waits::of(step).longest;
        match self.within {
            Some(within) if step != Step::Closed => {
                longest.min(within.saturating_sub(self.timer.passed()))
            }
            Some(_) | None => longest,
        }
    }
}

/// Returns whether a create that ended by `stop` may have been kept all the same: where the server did not answer, or could not decide it; and where the code is `usage` or `bug`, which the client says by itself of an answer that it cannot read. Under any other code the server refused the create itself, or no call was made.
fn unsure(stop: &Stop) -> bool {
    let code = stop.refusal.code();
    stop.refusal.retryable() || [Code::Usage, Code::Bug].iter().any(|own| code == *own)
}

/// Returns the close of a card whose steps before it ended as `played` says, in words that say it. It is closed as answered, since the board closes no card as not planned that waits for a yes, as a new one does.
fn closing(played: &Result<(), Halt>) -> Command {
    let words = match played {
        Ok(()) => "`firstorder smoke` saw this card's turn end as a scripted turn does.".to_owned(),
        Err(Halt::Failed(failure)) => format!(
            "The walk that `firstorder smoke` made of this card failed: `{}`.",
            failure.reason()
        ),
        Err(Halt::Refused(stop)) => format!(
            "The walk that `firstorder smoke` made of this card was refused: `{}`.",
            stop.refusal.code()
        ),
    };
    Command::Close(Close {
        how: Closing::Answer,
        words: Some(words),
    })
}

/// Returns what a walk leaves of its card, by the server's answer to its close.
fn left(closed: &Result<Read<Committed>, Halt>) -> Left {
    match closed {
        Ok(closed) => Left::Closed(closed.value.seqs.first().copied()),
        Err(Halt::Refused(stop))
            if [Code::Duplicate, Code::NoCard]
                .iter()
                .any(|code| stop.refusal.code() == *code) =>
        {
            Left::Closed(None)
        }
        Err(Halt::Failed(_) | Halt::Refused(_)) => Left::Open,
    }
}
