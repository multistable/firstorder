// SPDX-License-Identifier: Apache-2.0
//! Whose a pull is, of one card: the card's own, a claim (of a pull request), which asks the card's engineer whether the pull is the card's, or neither.
//!
//! A pull is one card's own at most, and becomes own in three ways: the program's pull from the card's branch, opened while a session of the kind `build` was at work on the card in that repository, with nothing tripped by the push of its latest commit; a pull linked to the card by hand; and a pull whose claim an engineer answered by linking it. Anything else that points an open or merged pull at a card, its branch or a card line of its text, is at most a claim, which only asks, so that no text and no branch name makes a pull a card's by itself. A pull that the program opened from any other branch is none of the card's, whatever its text says, since the program's pulls are judged by their branch alone. The pull as found and what the card's log gives of it come as values: nothing is read here.

use wire::board::{CardId, CardKey};
use wire::landing::{Account, BranchName, Login, PullFound, PullState};
use wire::policy::Repositories;

/// What one card's log and the forge give of a pull, beside the pull as found, so that whose it is of that card can be judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Footing {
    /// The card's key, which a card line names.
    pub key: CardKey,
    /// The card's branch in the pull's repository, by its name as the program names it, compared with the pull's branch byte for byte.
    pub branch: BranchName,
    /// Whether the pull's author may write to the pull's repository, as the forge says of that login.
    pub may_write: bool,
    /// Whether a session of the kind `build` was at work on the card in the pull's repository when the pull was opened.
    pub ran: bool,
    /// Whether the push that made the pull's latest commit set off a tripwire.
    pub tripped: bool,
    /// Which card's live link holds the pull, if one does, or whether this card once held it.
    pub linking: Linking,
    /// Where this card's claim (of a pull request) of the pull stands.
    pub claim: ClaimState,
}

/// Which card's live link of the kind `pull` holds a pull, if one does, or whether a link of this card once held it. A closed set: another card's live link is told before this card's past one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linking {
    /// A live link of this card holds it, made the way that it says.
    Here(Way),
    /// A live link of another card holds it.
    Elsewhere(CardId),
    /// No live link holds it, and a link of this card once did, which was removed.
    Unlinked,
    /// No link holds it, and no link of this card ever did.
    Never,
}

/// Where a card's claim (of a pull request) of one pull stands. A closed set: a claim was never asked, stands open, was withdrawn unanswered, or was answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimState {
    /// The card never asked about the pull.
    Never,
    /// Its ask stands, unanswered.
    Open,
    /// Its ask was withdrawn, unanswered.
    Withdrawn,
    /// An engineer answered its ask, with either of its options.
    Answered,
}

/// How a pull became a card's own. A closed set: by the program, by hand, or by an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The program's own pull from the card's branch, opened while a session of the kind `build` was at work on the card in that repository.
    Ours,
    /// It was linked to the card by hand, by the board's command `link`.
    Hand,
    /// An engineer answered the card's claim (of a pull request) of it by linking it.
    Answered,
}

/// What points a pull at a card that does not make it the card's own. A closed set: its branch, or a card line of its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pointer {
    /// It comes from the card's branch in its own repository: another account's pull, or the program's opened while no session of the kind `build` was at work on the card in that repository.
    Branch,
    /// A card line of its text names the card, and its author may write to its repository.
    Line,
}

/// Why a pull is neither a card's own nor its claim (of a pull request), in the order in which it is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stray {
    /// Its repository is one that the policy does not name.
    Unnamed,
    /// Another card's live link holds it.
    Owned(CardId),
    /// The program opened it from another branch than the card's, or from a fork.
    OtherBranch,
    /// The push that made its latest commit set off a tripwire.
    Tripped,
    /// An engineer settled it: a link of this card to it was removed, or the card's claim (of a pull request) of it was answered.
    Settled,
    /// It closed without merging.
    Closed,
    /// A card line of its text names the card, and its author may not write to its repository.
    Outsider,
    /// Nothing points it at the card.
    Nothing,
}

/// Whose a pull is, of one card: its own, a claim (of a pull request), or neither. A closed set: a pull is one of the three of any card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    /// The card's own, by the way that it says.
    Own(Way),
    /// The card's claim (of a pull request): an ask of the card's engineer, which only their answer settles.
    Claim(Pointer),
    /// Neither, for the reason that it says.
    None(Stray),
}

/// Returns whose `pull` is of the card whose footing is `footing`, where the program's own login is `program` and the policy names the repositories of `table`.
///
/// The judgement takes its steps in this order, and the first that holds answers:
/// 1. a pull of a repository that `table` does not name, compared as written, is none;
/// 2. a pull that a live link holds is the card's own where the link is this card's, by its way, and none where it is another's;
/// 3. the program's pull is none where it comes from a fork or from another branch than the card's, and none where its push tripped; and it is the card's own, whatever its state, where a session of the kind `build` was at work on the card in its repository at its opening and no engineer has settled it;
/// 4. a pull that an engineer settled, by removing this card's link to it or by answering the card's claim (of a pull request) of it, is none, so that it is never asked about again;
/// 5. a pull closed without merging is none;
/// 6. a pull from the card's branch, in its own repository, is the card's claim;
/// 7. a pull whose card lines name the card is its claim where its author may write to its repository, and none where they may not;
/// 8. any other pull is none.
#[must_use]
pub fn whose(pull: &PullFound, footing: &Footing, program: &Login, table: &Repositories) -> Whose {
    if !table
        .repository
        .iter()
        .any(|named| named.name == pull.pull.repository)
    {
        return Whose::None(Stray::Unnamed);
    }
    match footing.linking {
        Linking::Here(way) => return Whose::Own(way),
        Linking::Elsewhere(card) => return Whose::None(Stray::Owned(card)),
        Linking::Unlinked | Linking::Never => {}
    }
    let from_branch = !pull.fork && pull.branch == footing.branch;
    let settled = settled(footing);
    if opened_by(&pull.author, program) {
        if !from_branch {
            return Whose::None(Stray::OtherBranch);
        }
        if footing.tripped {
            return Whose::None(Stray::Tripped);
        }
        if footing.ran && !settled {
            return Whose::Own(Way::Ours);
        }
    }
    if settled {
        return Whose::None(Stray::Settled);
    }
    match pull.state {
        PullState::Closed => return Whose::None(Stray::Closed),
        PullState::Open | PullState::Merged { commit: _ } => {}
    }
    if from_branch {
        return Whose::Claim(Pointer::Branch);
    }
    if crate::cards(&pull.text).contains(&footing.key) {
        return if footing.may_write {
            Whose::Claim(Pointer::Line)
        } else {
            Whose::None(Stray::Outsider)
        };
    }
    Whose::None(Stray::Nothing)
}

/// Returns whether an engineer settled the pull of `footing` for its card: a link of the card to it was removed, or the card's claim (of a pull request) of it was answered.
fn settled(footing: &Footing) -> bool {
    let unlinked = match footing.linking {
        Linking::Unlinked => true,
        Linking::Here(_) | Linking::Elsewhere(_) | Linking::Never => false,
    };
    let answered = match footing.claim {
        ClaimState::Answered => true,
        ClaimState::Never | ClaimState::Open | ClaimState::Withdrawn => false,
    };
    unlinked || answered
}

/// Returns whether `author` is the program's own account, `program`.
fn opened_by(author: &Account, program: &Login) -> bool {
    match author {
        Account::Bot(login) => login == program,
        Account::Person(_) => false,
    }
}
