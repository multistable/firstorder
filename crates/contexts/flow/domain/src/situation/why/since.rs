// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told, by one rule: since the later of the lines (of the log) that its state (of a card) needs, and of the last line that ended a state told before it. Of a turn past its limit (of a turn), and of what the store (of the flow) alone knows, it is a time that no line says.

use wire::access::Kind;
use wire::board::TagId;
use wire::flow::{Occasion, Since};
use wire::policy::PAUSED;

use super::super::Reason;
use super::super::marks::{Mark, Marked};
use super::{Known, only};
use crate::begin::unread;
use crate::run::Follow;
use crate::step::{Judgement, Step};
use crate::turn::Running;

/// What puts a card in the column that it stands in: a move, or its opening again. A card of which no line (of the log) says either is in the column that it was created in.
const ENTERED: [Marked; 2] = [Marked::Moved, Marked::Reopened];

/// Where a state (of a card) stands among the others, in the order in which the code tells them: of two that hold, the lesser is told, and the other only once that one has ended.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Place {
    /// That the card is closed, or that its turn runs: each is so since a line of its own, whatever came before.
    First,
    /// The program's next step, which begins no turn.
    Step,
    /// That a person holds the card.
    Person,
    /// The hold of the tag `paused`.
    Paused,
    /// The hold of this other tag: of several, the first by its id is told.
    Tag(TagId),
    /// A turn that the card owes, or what its column says alone.
    Due,
    /// An ask, by the line (of the log) that put it: of several, the one put first is told.
    Ask(Mark),
    /// That the card was handed on.
    HandedOn,
    /// What is told of a card that has nothing new and asks nothing.
    Settled,
}

impl Place {
    /// Returns the place of the hold of `tag`.
    fn of(tag: &TagId) -> Self {
        if tag.as_str() == PAUSED {
            Self::Paused
        } else {
            Self::Tag(tag.clone())
        }
    }
}

impl Known<'_> {
    /// Returns since when the card is as `judged` says: by the line (of the log) that its reason rests on, or that ended what was told before, as [`so_since`](Self::so_since) says; or, of a turn past its limit (of a turn), since that limit, which no line says. What is told of a turn that runs is so since a line of its own.
    pub(super) fn since(&self, judged: &Judgement) -> Since {
        let last = |what: &[Marked]| self.logged.marks.since(what);
        let (needs, place) = match judged.reason {
            Reason::LimitReached => {
                let limit = self.turn().and_then(Running::limit);
                return limit.map_or_else(|| last(&[Marked::TurnStarted]).into(), only);
            }
            // No line of the card's own says it.
            Reason::OrganisationPaused => {
                let paused = self.unlogged.paused_since;
                return paused.unwrap_or_else(|| last(&[Marked::TurnStarted]).into());
            }
            Reason::Closed => (last(&[Marked::Closed, Marked::Moved]), Place::First),
            Reason::TurnClaimed => (last(&[Marked::AttemptClaimed]), Place::First),
            Reason::TurnGoing => (
                last(&[Marked::TurnStarted, Marked::AttemptLost]),
                Place::First,
            ),
            Reason::TurnStopping => (last(&[Marked::TurnStopping]), Place::First),
            Reason::HandOnOwed | Reason::NoAnswer => (last(&[Marked::TurnEnded]), Place::Step),
            // Its build waits since the line that it would be owed since, were the answer not held.
            Reason::AnswerHeld => (self.owed_by(Kind::Build, Occasion::Answered), Place::Due),
            // The board offers some moves of a card that a person holds, and the others of one
            // that the program does, so that the change of hands may be what makes one owed.
            Reason::MoveOwed => {
                let called_for = self.called_for(judged.step);
                let needs = [called_for, Marked::Taken, Marked::HandedBack];
                (last(&needs), Place::Step)
            }
            Reason::HeldByAPerson => (last(&[Marked::Taken]), Place::Person),
            Reason::TurnsHeld => self.hold().map_or_else(
                || (last(&ENTERED), Place::Due),
                |tag| (last(&[Marked::Tagged(tag.clone())]), Place::of(tag)),
            ),
            Reason::TurnOwed | Reason::NewsGathers => (self.owed_since(judged.step), Place::Due),
            Reason::HeldByNobody
            | Reason::NoYes
            | Reason::NeedsAPerson
            | Reason::AwaitsSignoff
            | Reason::RoleGivesNoTurn => (last(&ENTERED), Place::Due),
            Reason::NothingNew => (last(&ENTERED), Place::Settled),
        };
        let place = match self.turn() {
            Some(_) => Place::First,
            None => place,
        };
        self.so_since(needs, &place).into()
    }

    /// Returns since when a state (of a card) is so that stands at `place`: the later of `needs`, the last of the lines (of the log) that it needs, and of the last line that ended a state told before it, which was told in its stead until then. What came to a state that is told after it moves nothing. A change of the card's type, or of the policy, is not counted.
    pub(super) fn so_since(&self, needs: Mark, place: &Place) -> Mark {
        self.ended()
            .into_iter()
            .filter(|(told, _)| told < place)
            .filter_map(|(_, by)| self.logged.marks.last(&by))
            .fold(needs, Ord::max)
    }

    /// Returns the lines (of the log) that end a state (of a card), each with the place of the state that it ends. An ask ends by its own line, or, where it has none, by the yes that it asked for; one that another act settled with no line of the ask's own, as a no or a sign-off, ends by none that is read. What stands at [`Place::Due`] and after an ask has none of its own here: it ends by a turn, whose end is the last of it; by a move, which each state that the column lets be told needs, and a turn that the column lets be owed too; by a yes or a tag that bars one, which what is told by the card's yes needs; or, that an answer is held, by what settles its ask, which the build that the answer then owes needs.
    fn ended(&self) -> Vec<(Place, Marked)> {
        let holds = self.detail.holds.iter();
        let untagged = holds.map(|tag| (Place::of(tag), Marked::Untagged(tag.clone())));
        // An ask that the card was not told to wait for, since no line put it, ends nothing.
        let settled = self.detail.settled.iter().filter_map(|ask| {
            let put = self.logged.marks.last(&Marked::Asked(*ask))?;
            let own = Marked::AskSettled(*ask);
            // A no settles it too, and its card then closes: what is told after that is so since
            // the card was opened again, and a later yes is not what ended the ask.
            let by_a_yes = self.detail.asked_for_a_yes.contains(ask)
                && self.logged.marks.last(&own).is_none()
                && self.logged.marks.last(&Marked::Declined) < Some(put);
            let by = if by_a_yes { Marked::Accepted } else { own };
            Some((Place::Ask(put), by))
        });
        [
            (Place::First, Marked::Reopened),
            (Place::First, Marked::TurnEnded),
            (Place::Step, Marked::Unanswered),
            (Place::Step, Marked::HandedOn),
            (Place::Step, Marked::PlatformMoved),
            (Place::Person, Marked::HandedBack),
        ]
        .into_iter()
        .chain(untagged)
        .chain(settled)
        .collect()
    }

    /// Returns the line (of the log) by which the card entered the column that it stands in, else its first.
    pub(super) fn entered(&self) -> Mark {
        self.logged.marks.since(&ENTERED)
    }

    /// Returns since when a state (of a card) is so that stands at `place` and that the card's column lets be told, where none of the column's own says what the card waits for: by the line (of the log) by which the card entered the column and the last that says each of `also`, as [`so_since`](Self::so_since) says.
    pub(super) fn in_its_column(
        &self,
        also: impl IntoIterator<Item = Marked>,
        place: &Place,
    ) -> Since {
        let needs = also
            .into_iter()
            .filter_map(|what| self.logged.marks.last(&what))
            .fold(self.entered(), Ord::max);
        self.so_since(needs, place).into()
    }

    /// Returns which of its lines (of the log) call for the platform's move `step`: a decision's, or a pull's.
    fn called_for(&self, step: Step) -> Marked {
        let decided = self.logged.run.follows.decided().map(Follow::why);
        match step {
            Step::Move { to: _, why } if decided == Some(why) => Marked::Decided,
            Step::Move { to: _, why: _ }
            | Step::Begin(_)
            | Step::Stop {
                turn: _,
                attempt: _,
                cause: _,
            }
            | Step::End {
                turn: _,
                attempt: _,
            }
            | Step::Unanswered { consult: _ }
            | Step::HandOn { turn: _ }
            | Step::Wait { until: _ }
            | Step::Retire => Marked::Pulled,
        }
    }

    /// Returns the line (of the log) that owes the card the turn that `step` begins, as [`owed_by`](Self::owed_by) says, or that its news gathers since, where it begins none yet.
    fn owed_since(&self, step: Step) -> Mark {
        match step {
            Step::Begin(begin) => self.owed_by(begin.kind, begin.occasion),
            Step::Stop {
                turn: _,
                attempt: _,
                cause: _,
            }
            | Step::End {
                turn: _,
                attempt: _,
            }
            | Step::Unanswered { consult: _ }
            | Step::HandOn { turn: _ }
            | Step::Move { to: _, why: _ }
            | Step::Wait { until: _ }
            | Step::Retire => self.news(),
        }
    }

    /// Returns since when the card's news owes it a turn, or gathers: since the first line (of the log) of news that its session has not read, or, of a turn that a stop ended and that is owed again, since the end of its last turn, which no news after it moves; and no earlier than the card entered the column that lets it be owed.
    fn news(&self) -> Mark {
        let ended = || self.logged.marks.since(&[Marked::TurnEnded]);
        self.entered().max(self.unread().unwrap_or_else(ended))
    }

    /// Returns the first line (of the log) of news that the card's session has not read, where there is one and the card owes it a turn.
    fn unread(&self) -> Option<Mark> {
        unread(&self.logged.run, self.situation).map(|wake| Mark {
            seq: wake.seq,
            at: wake.at,
        })
    }

    /// Returns the line (of the log) that owes the card a turn of `kind` for `occasion`: the no or the consult that calls for it, whatever column the card stands in; or the later of its entry into its column, which lets any other turn be owed, and of the consult's going unanswered, of its answer, as [`Marks::answered`](super::super::marks::Marks::answered) says, or of its news, as [`news`](Self::news) says. One build pays an answer and the news that its session has not read, and is owed since the first of the two. A build is owed by no line before the card's yes, which is given where the card stands and moves it nowhere; an investigation waits for none.
    fn owed_by(&self, kind: Kind, occasion: Occasion) -> Mark {
        let marks = &self.logged.marks;
        let yes = match kind {
            Kind::Build => marks.last(&Marked::Accepted),
            Kind::Investigate => None,
        };
        let called = match occasion {
            Occasion::Declined => marks.since(&[Marked::Declined]),
            Occasion::Consulted => marks.since(&[Marked::Consulted]),
            Occasion::First | Occasion::Reopened => self.entered(),
            Occasion::Unanswered => self.entered().max(marks.since(&[Marked::Unanswered])),
            Occasion::Answered => {
                let answered = marks.answered();
                let first = self.unread().map_or(answered, |news| news.min(answered));
                self.entered().max(first)
            }
            Occasion::News => self.news(),
        };
        yes.map_or(called, |yes| called.max(yes))
    }
}
