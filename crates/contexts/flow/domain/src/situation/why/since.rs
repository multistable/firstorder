// SPDX-License-Identifier: Apache-2.0
//! Since when a card is as it is told: the line (of the log) that makes it so, by the card's marks, or, of a turn past its limit (of a turn), a time that no line says.

use wire::access::Kind;
use wire::flow::{Occasion, Since};

use super::super::Reason;
use super::super::marks::{Mark, Marked};
use super::{Known, only};
use crate::begin::{Begin, unread};
use crate::run::Follow;
use crate::step::{Judgement, Step};
use crate::turn::Running;

/// What puts a card in the column that it stands in: a move, or its opening again. A card of which no line (of the log) says either is in the column that it was created in.
const ENTERED: [Marked; 2] = [Marked::Moved, Marked::Reopened];

impl Known<'_> {
    /// Returns since when the card is as `judged` says: the line (of the log) that its reason rests on, or, of a turn past its limit (of a turn), that limit, which no line says.
    pub(super) fn since(&self, judged: &Judgement) -> Since {
        let last = |what: &[Marked]| self.logged.marks.since(what);
        let mark = match judged.reason {
            Reason::LimitReached => {
                let limit = self.turn().and_then(Running::limit);
                return limit.map_or_else(|| last(&[Marked::TurnStarted]).into(), only);
            }
            Reason::Closed => last(&[Marked::Closed, Marked::Moved]),
            Reason::HeldByAPerson => last(&[Marked::Taken]),
            // A person who holds the card is told before any tag that does.
            Reason::TurnsHeld => match self.hold() {
                Some(tag) => last(&[Marked::Tagged(tag.clone()), Marked::HandedBack]),
                None => last(&ENTERED),
            },
            // No line of the card's own says it.
            Reason::Paused => {
                let paused = self.unlogged.paused_since;
                return paused.unwrap_or_else(|| last(&[Marked::TurnStarted]).into());
            }
            Reason::TurnClaimed => last(&[Marked::AttemptClaimed]),
            Reason::TurnGoing => last(&[Marked::TurnStarted, Marked::AttemptLost]),
            Reason::TurnStopping => last(&[Marked::TurnStopping]),
            Reason::HandOnOwed | Reason::NoAnswer => last(&[Marked::TurnEnded]),
            Reason::NothingNew => self.let_go(last(&[Marked::TurnEnded])),
            // The board offers some moves of a card that a person holds, and the others of one
            // that the program does, so that the change of hands may be what makes one owed.
            Reason::MoveOwed => last(&[
                self.called_for(judged.step),
                Marked::Taken,
                Marked::HandedBack,
            ]),
            Reason::TurnOwed | Reason::NewsGathers => self.let_go(match judged.step {
                Step::Begin(begin) => self.owed_by(&begin),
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
            }),
            Reason::HeldByNobody
            | Reason::NoYes
            | Reason::NeedsAPerson
            | Reason::AwaitsSignoff
            | Reason::RoleGivesNoTurn => self.let_go(last(&ENTERED)),
        };
        mark.into()
    }

    /// Returns the line (of the log) by which the card entered the column that it stands in, else its first.
    pub(super) fn entered(&self) -> Mark {
        self.logged.marks.since(&ENTERED)
    }

    /// Returns the later of `mark`, by which something would hold of the card, and of the last line (of the log) that let the card go: its hand-back, or the taking off of a tag whose hold stops turns. While a person or such a tag holds a card, that is told of it in the place of what it else waits for, which is so of it only from then on. The taking off of any other tag lets nothing go.
    pub(super) fn let_go(&self, mark: Mark) -> Mark {
        let untagged = self.detail.holds.iter().cloned().map(Marked::Untagged);
        untagged
            .chain([Marked::HandedBack])
            .filter_map(|what| self.logged.marks.last(&what))
            .fold(mark, Ord::max)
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

    /// Returns the first line (of the log) of news that the card's session has not read, else the end of its last turn.
    fn news(&self) -> Mark {
        unread(&self.logged.run, self.situation).map_or_else(
            || self.logged.marks.since(&[Marked::TurnEnded]),
            |wake| Mark {
                seq: wake.seq,
                at: wake.at,
            },
        )
    }

    /// Returns the line (of the log) that owes the card the turn `begin`: the no, the move, the opening again, the consult or its going unanswered that calls for it, or, where the last turn ended later, that end, which owes a stopped turn again; or the first news that its session has not read. A build is owed by no line before the card's yes, which is given where the card stands and moves it nowhere; an investigation waits for none.
    fn owed_by(&self, begin: &Begin) -> Mark {
        let marks = &self.logged.marks;
        let yes = match begin.kind {
            Kind::Build => marks.last(&Marked::Accepted),
            Kind::Investigate => None,
        };
        let called = match begin.occasion {
            Occasion::Declined => marks.since(&[Marked::Declined]),
            Occasion::First => marks.since(&[Marked::Moved, Marked::TurnEnded]),
            Occasion::Reopened => marks.since(&[Marked::Reopened, Marked::TurnEnded]),
            Occasion::Consulted => marks.since(&[Marked::Consulted, Marked::TurnEnded]),
            Occasion::Unanswered => marks.since(&[Marked::Unanswered, Marked::TurnEnded]),
            Occasion::News => self.news(),
        };
        yes.map_or(called, |yes| called.max(yes))
    }
}
