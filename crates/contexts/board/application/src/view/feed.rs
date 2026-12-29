// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the feed: a page of the log's lines, each as its reader may see it, and why the page ended.
//!
//! What a line's reader may do is asked of access's check, once for each place in a request, and the cards that hold private words are read; then one function, [`told`], decides each line on those facts alone. A line that its reader may not see is passed over, and nothing in the page says that it was there.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU16;

use access_application::{Asker, Grants, Resource, Target};
use board_domain::Card;
use board_ports::{Failure, Fed, Placed, Read, Store};
use wire::access::{Caller, Permission, Role};
use wire::board::{ActorId, AskId, BoardId, CardId, CommentId, Seq};
use wire::log::{Event, FeedEnd, FeedItem, FeedLine, FeedWhy};
use wire::{Code, Refusal};

use super::{Said, Words};
use crate::act::permitted::open;
use crate::commit::Sender;
use crate::failed::before_finish;
use crate::in_force::access_failed;
use crate::judging::Judging;

/// The most items that a page holds, and the most lines that one read of the store asks for.
const MOST: NonZeroU16 = NonZeroU16::MIN.saturating_add(499);

/// The most reads of the store's lines that one request makes, so that no request reads the whole of a long log for a reader of few of its lines.
const READS: usize = 10;

/// Returns a page of the feed as `sender` may read it, under `judging`: the lines after `after`, from the first where it is absent, of the whole log, or of `card` alone where it is given, in the log's order and 500 at most, and then the page's end, which says how far the log was read, so that the next page is asked for after it: at most ten times 500 lines past `after`, whatever the page then holds. A card that the store does not hold, and one whose lines the sender may not see, answer alike: no item, and the end.
///
/// # Errors
///
/// `not_permitted` for a turn, which is told its own card's lines as news, and for a caller of a sort that no rule gives any line yet; and `busy` or `bug` where a store failed, as a read before a unit's end answers.
pub async fn feed<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    after: Option<Seq>,
    card: Option<CardId>,
) -> Result<Vec<FeedLine>, Box<Refusal>> {
    let (reader, role) = reader(sender.caller)?;
    let mut facts = Facts {
        reader,
        member: member(role),
        held: BTreeMap::new(),
        cards: BTreeMap::new(),
    };
    let (items, end) = page(store, access, judging, sender, &mut facts, (after, card))
        .await
        .map_err(|failure| Box::new(before_finish(failure)))?;
    let items = items.into_iter().map(|item| FeedLine::Item(Box::new(item)));
    Ok(items.chain([FeedLine::End(end)]).collect())
}

/// Returns whom `caller` reads the feed as, a person, themselves or through their laptop, and that person's role.
///
/// # Errors
///
/// `not_permitted` for every other caller.
fn reader(caller: &Caller) -> Result<(ActorId, Role), Box<Refusal>> {
    let sentence = match caller {
        Caller::Person {
            actor,
            role,
            surface: _,
        }
        | Caller::Laptop { actor, role } => return Ok((*actor, *role)),
        Caller::Turn(_) => {
            "A turn never reads the feed: it is told the lines of its own card as news."
        }
        Caller::Connector {
            connector: _,
            actor: _,
            role: _,
        }
        | Caller::Extension { actor: _ }
        | Caller::Platform { actor: _ } => {
            "Only a person reads the feed yet, themselves or through their laptop: no rule says which lines a caller of this sort reads."
        }
    };
    Err(Box::new(Refusal::new(Code::NotPermitted, sentence)))
}

/// Returns whether a person of the role `role` is one of the organisation's own people, as a guest is not, whatever they are granted at a board.
const fn member(role: Role) -> bool {
    match role {
        Role::Owner | Role::Engineer | Role::Reporter => true,
        Role::Guest => false,
    }
}

/// What [`told`] decides a line on.
struct Facts {
    /// Who reads.
    reader: ActorId,
    /// Whether they are a member of the organisation, and no guest.
    member: bool,
    /// The places asked of so far, each with whether the reader reads its lines.
    held: BTreeMap<Place, bool>,
    /// The cards of the lines at hand that may hold private words, but one that holds a newer program's line, which does not fold.
    cards: BTreeMap<CardId, Card>,
}

/// Returns the items of the page, and its end, reading the store until the page is full, the log holds no more, or it was read [`READS`] times.
///
/// A card never moves to another board, so one whose first line is hidden is hidden whole. It is answered as one that the store does not hold is: by how far the whole log had come, which is read before the card's lines so that none is missed, and never by a line of its own, whose number would say that the card is there.
async fn page<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    facts: &mut Facts,
    (mut after, card): (Option<Seq>, Option<CardId>),
) -> Result<(Vec<FeedItem>, FeedEnd), Failure> {
    let most = usize::from(MOST.get());
    let head = match card {
        Some(_) => store.follow(after, NonZeroU16::MIN).await?.head,
        None => None,
    };
    let mut items = Vec::new();
    for _ in 0..READS {
        let lines = store.page(after, card, MOST).await?;
        let whole = lines.len() < most;
        ask(store, access, judging, sender, facts, &lines).await?;
        read(store, facts, &lines).await?;
        for placed in lines {
            let place = Some(seq(&placed.line));
            match told(placed, facts) {
                Some(item) => items.push(item),
                None if card.is_some() => {
                    return Ok((items, end(FeedWhy::Closed, after.max(head))));
                }
                None => {}
            }
            after = place;
            if items.len() == most {
                return Ok((items, end(FeedWhy::Limit, after)));
            }
        }
        if whole {
            return Ok((items, end(FeedWhy::Closed, after.max(head))));
        }
    }
    Ok((items, end(FeedWhy::Limit, after)))
}

/// Returns the end of a page that ended for `why`, for which the log was read as far as `after`.
fn end(why: FeedWhy, after: Option<Seq>) -> FeedEnd {
    FeedEnd {
        why: why.into(),
        after,
    }
}

/// Asks access's check, on the grants that a unit of its own reads by `access`, whether the reader reads the lines of each place of `lines` that was not asked of yet: a board's by `board.read` on it, and the organisation's own by `audit.read`, which its administrators hold.
async fn ask<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    facts: &mut Facts,
    lines: &[Placed],
) -> Result<(), Failure> {
    let new: BTreeSet<Place> = lines
        .iter()
        .filter_map(place)
        .filter(|place| !facts.held.contains_key(place))
        .collect();
    if new.is_empty() {
        return Ok(());
    }
    let asker = Asker {
        organisation: sender.organisation,
        caller: sender.caller,
        listed: &judging.listed,
        cites: None,
        board: None,
    };
    let mut unit = store.begin().await?;
    for place in new {
        let (permission, target) = match &place {
            Place::Organisation => (Permission::AuditRead, Target::Organisation),
            Place::Board(board) => (Permission::BoardRead, Target::Board(open(board))),
        };
        let resource = Resource {
            organisation: sender.organisation.clone(),
            target,
        };
        let (read, judged) =
            access_application::permitted(access, unit, &asker, &[permission], &resource)
                .await
                .map_err(access_failed)?;
        unit = read;
        facts.held.insert(place, judged.is_ok());
    }
    // The unit wrote nothing, and is dropped.
    Ok(())
}

/// Reads anew each card whose private words one of `lines` may hold, where the reader reads the line at all.
async fn read<S: Store>(store: &S, facts: &mut Facts, lines: &[Placed]) -> Result<(), Failure> {
    let cards: BTreeSet<CardId> = lines
        .iter()
        .filter(|placed| facts.reads(placed))
        .filter_map(|placed| match &placed.line {
            Fed::Line(entry) => match sort(&entry.event) {
                Sort::Words(_) => entry.spot.map(|spot| spot.card),
                Sort::Open | Sort::Administrators | Sort::Members => None,
            },
            Fed::Newer {
                seq: _,
                card: _,
                kind: _,
                v: _,
            } => None,
        })
        .collect();
    facts.cards.clear();
    for id in cards {
        match store.read_card(id).await? {
            Some(Read::Card(card)) => {
                facts.cards.insert(id, *card);
            }
            Some(Read::Newer { kind: _, v: _ }) | None => {}
        }
    }
    Ok(())
}

/// Returns `placed` as its reader may see it, decided on `facts`, the one place where a line is: none where they may not read it; its kind and its place alone, where a newer program wrote its kind; without its words, where a view of its card would not show them; and else whole.
fn told(placed: Placed, facts: &Facts) -> Option<FeedItem> {
    if !facts.reads(&placed) {
        return None;
    }
    let entry = match placed.line {
        Fed::Line(entry) => *entry,
        Fed::Newer {
            seq,
            card,
            kind,
            v: _,
        } => return Some(FeedItem::newer(seq, card, kind)),
    };
    let words = match sort(&entry.event) {
        Sort::Words(words) => words,
        Sort::Open | Sort::Administrators | Sort::Members => return Some(FeedItem::whole(&entry)),
    };
    let card = entry.spot.and_then(|spot| facts.cards.get(&spot.card));
    let said = card.and_then(|card| Some((card, words.said(card)?)));
    Some(match said {
        Some((card, said)) => match said.read_by(card, facts.reader) {
            Words::Shown => FeedItem::whole(&entry),
            Words::Withheld => FeedItem::withheld(&entry, Some(said.to.clone())),
        },
        None => FeedItem::withheld(&entry, None),
    })
}

impl Facts {
    /// Returns whether the reader reads the line `placed`, with its private words or without: every member does, and no guest, where it is of no place; and a place that was not asked of is not read.
    fn reads(&self, placed: &Placed) -> bool {
        place(placed).map_or(self.member, |place| self.held.get(&place) == Some(&true))
    }
}

/// Where a reader is asked to hold a permission, to read a line.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Place {
    /// The organisation, whose administrators read its own lines.
    Organisation,
    /// A board, whose readers read the lines of its cards.
    Board(BoardId),
}

/// Returns the place of `placed`: its board; or the organisation, where it names no board or is for the administrators whatever it names. None where every member reads it.
fn place(placed: &Placed) -> Option<Place> {
    let of_its_board = || {
        let board = placed.board.clone();
        Some(board.map_or(Place::Organisation, Place::Board))
    };
    match &placed.line {
        Fed::Line(entry) => match sort(&entry.event) {
            Sort::Open | Sort::Words(_) => of_its_board(),
            Sort::Administrators => Some(Place::Organisation),
            Sort::Members => None,
        },
        Fed::Newer {
            seq: _,
            card: _,
            kind: _,
            v: _,
        } => of_its_board(),
    }
}

/// Returns the number of `line` in the whole log.
fn seq(line: &Fed) -> Seq {
    match line {
        Fed::Line(entry) => entry.seq,
        Fed::Newer {
            seq,
            card: _,
            kind: _,
            v: _,
        } => *seq,
    }
}

/// Who reads the lines of a kind.
enum Sort {
    /// Whoever reads its board, whole.
    Open,
    /// Whoever reads its board, and these words, which may be private, as the view of the card shows them.
    Words(Written),
    /// The organisation's administrators.
    Administrators,
    /// Every member of the organisation, and no guest.
    Members,
}

/// Words that may be private, by what they are on their card.
enum Written {
    /// A comment's.
    Comment(CommentId),
    /// An ask's: its question, its answer, or why it was withdrawn.
    Ask(AskId),
}

impl Written {
    /// Returns who wrote the words on `card` and for whom, as the card's view judges them. None where the card holds no such comment or ask.
    fn said<'a>(&self, card: &'a Card) -> Option<Said<'a>> {
        match self {
            Self::Comment(id) => card.comments.get(id).map(Said::comment),
            Self::Ask(id) => card.asks.get(id).map(Said::ask),
        }
    }
}

/// Returns who reads the lines of the kind of `event`. Each kind is named, so that a new one has no reader until it is given one here.
const fn sort(event: &Event) -> Sort {
    match event {
        Event::CommentAdded(added) if added.private => Sort::Words(Written::Comment(added.comment)),
        Event::CommentEdited(edited) => Sort::Words(Written::Comment(edited.comment)),
        Event::AskPut(put) if put.private => Sort::Words(Written::Ask(put.ask)),
        Event::AskAnswered(answered) => Sort::Words(Written::Ask(answered.ask)),
        Event::AskWithdrawn(withdrawn) => Sort::Words(Written::Ask(withdrawn.ask)),
        Event::GrantGiven(_) | Event::GrantRevoked(_) => Sort::Administrators,
        Event::OrgCreated(_) => Sort::Members,
        Event::CardCreated(_)
        | Event::CardEdited(_)
        | Event::CardMoved(_)
        | Event::CardAccepted(_)
        | Event::CardDeclined(_)
        | Event::CardClosed(_)
        | Event::CardReopened(_)
        | Event::CardSplit(_)
        | Event::CardTaken(_)
        | Event::CardHandedBack(_)
        | Event::CardAssigned(_)
        | Event::CardOwnerSet(_)
        | Event::CommentAdded(_)
        | Event::CommentWithdrawn(_)
        | Event::NoteAdded(_)
        | Event::TagAdded(_)
        | Event::TagRemoved(_)
        | Event::LinkAdded(_)
        | Event::LinkRemoved(_)
        | Event::FileAttached(_)
        | Event::AskPut(_)
        | Event::AskShown(_)
        | Event::CheckSet(_)
        | Event::CheckWaived(_)
        | Event::TurnStarted(_)
        | Event::AttemptLost(_)
        | Event::TurnStopping(_)
        | Event::TurnEnded(_)
        | Event::CardHandedOn(_)
        | Event::PullOpened(_)
        | Event::PullMerged(_)
        | Event::PullClosed(_)
        | Event::AttemptClaimed(_)
        | Event::AttemptStarted(_) => Sort::Open,
    }
}
