// SPDX-License-Identifier: Apache-2.0
//! What a door answers of the feed: a page of the log's lines, each as its reader may see it, and why the page ended.
//!
//! What a line's reader may do is asked of access's check, once in a request for each of the readers that its lines have; the cards that hold private words are read, and where some would be left out, the check is asked once for their board who reads private words there; then one function, [`told`], decides each line on those facts alone. A line that its reader may not see is passed over, and nothing but numbers in the page says that it was there: the end names whoever acted in the lines that the page holds, and nobody else.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU16;

use access_application::{Grants, Target};
use board_domain::Card;
use board_ports::{Failure, Fed, Paged, Store};
use wire::access::{Caller, Permission, Role};
use wire::board::{ActorId, Addressee, AskId, BoardId, CardId, CommentId, Seq};
use wire::log::{Entry, Event, FeedEnd, FeedItem, FeedLine, FeedWhy};
use wire::{Code, Open, Refusal};

use super::{Reader, Said, Words, asking, judged_on, people};
use crate::act::permitted::as_checked;
use crate::commit::Sender;
use crate::failed::{Doing, met};
use crate::in_force::access_failed;
use crate::judging::Judging;

/// The most items that a page holds, and the most lines that one read of the store asks for.
const MOST: NonZeroU16 = NonZeroU16::MIN.saturating_add(499);

/// Whom a private note is for: the card's engineer, as whatever else is held is. Its line names no one, since a note is for nobody where it is not private.
pub(super) const NOTED_FOR: Open<Addressee> = Open::Known(Addressee::Engineer);

/// The most times that one request pages through the store's lines, so that it pages through 5,000 lines at most, beside the cards that it folds to judge private words, and never through the whole of a long log for a reader of few of its lines.
const READS: usize = 10;

/// Returns a page of the feed as `sender` may read it, under `judging`: the lines after `after`, from the first where it is absent, of the whole log, or of `card` alone where it is given, in the log's order and 500 at most, and then the page's end, which names whoever acted in those lines and has a name, and says how far the log was read, so that the next page is asked for after it: at most ten times 500 lines past `after`, whatever the page then holds. A card that the store does not hold, and one whose lines the sender may not see, answer alike: no item, and the end.
///
/// # Errors
///
/// `not_permitted` for a turn, which is told its own card's lines as news, for an automation, whose credential holds no read of a board, and for a caller of a sort that no rule gives any line yet; and `busy` or `bug` where a store failed, as a read is answered.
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
        .map_err(|failure| met(failure, Doing::Reading))?;
    let end = FeedEnd {
        people: people::of_page(&items, judging),
        ..end
    };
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
        Caller::Automation { actor: _ } => {
            "An automation never reads the feed: its credential holds no read of a board, nor of the audit."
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
    /// The readers asked of so far, each with whether the reader is one of them.
    held: BTreeMap<Readers, bool>,
    /// The cards of the lines at hand that may hold private words, but one that does not fold, since it holds a newer program's line or one that is unread.
    cards: BTreeMap<CardId, Card>,
}

/// Returns the items of the page, and its end, which names nobody yet, reading the store until the page is full, the log holds no more, or it was paged through [`READS`] times.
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
        let of_lines = lines.iter().filter_map(readers).collect();
        ask(store, access, judging, sender, facts, of_lines).await?;
        read(store, facts, &lines).await?;
        let of_words = facts.withheld(&lines);
        ask(store, access, judging, sender, facts, of_words).await?;
        for paged in lines {
            let number = Some(seq(&paged.line));
            match told(paged, facts) {
                Some(item) => items.push(item),
                None if card.is_some() => {
                    return Ok((items, end(FeedWhy::Closed, after.max(head))));
                }
                None => {}
            }
            after = number;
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

/// Returns the end of a page that ended for `why`, for which the log was read as far as `after`, and which names nobody yet.
fn end(why: FeedWhy, after: Option<Seq>) -> FeedEnd {
    FeedEnd {
        why: why.into(),
        after,
        people: Vec::new(),
    }
}

/// Asks access's check, on the grants that a unit of its own reads by `access`, of each of `wanted` that was not asked of yet, whether the reader is one of them: a board's hold `board.read` on it, those of its private words `private.read` there, and the administrators `audit.read` at the organisation. A board is asked of as [`as_checked`] reads it for a command, open or closed by the policy of `judging`.
async fn ask<S: Store, A: Grants<S::Unit>>(
    store: &S,
    access: &A,
    judging: &Judging,
    sender: &Sender<'_>,
    facts: &mut Facts,
    mut wanted: BTreeSet<Readers>,
) -> Result<(), Failure> {
    wanted.retain(|readers| !facts.held.contains_key(readers));
    if wanted.is_empty() {
        return Ok(());
    }
    let asking = asking(judging, sender);
    let mut unit = store.begin().await?;
    for readers in wanted {
        let (permission, target) = match &readers {
            Readers::Administrators => (Permission::AuditRead, Target::Organisation),
            Readers::OfBoard(board) => {
                let board = as_checked(board, judging);
                (Permission::BoardRead, Target::Board(board))
            }
            Readers::OfPrivateWords(board) => {
                let board = as_checked(board, judging);
                (Permission::PrivateRead, Target::Board(board))
            }
        };
        let (read, judged) = asking
            .holds(access, unit, permission, target)
            .await
            .map_err(access_failed)?;
        unit = read;
        facts.held.insert(readers, judged.is_ok());
    }
    // The unit wrote nothing, and is dropped.
    Ok(())
}

/// Reads anew each card whose private words one of `lines` may hold, where the reader reads the line at all, but one that [`judged_on`] says does not fold, which stops no page. Any other failure of the read fails the page, which may be read again.
async fn read<S: Store>(store: &S, facts: &mut Facts, lines: &[Paged]) -> Result<(), Failure> {
    let cards: BTreeSet<CardId> = lines
        .iter()
        .filter(|paged| facts.reads(paged))
        .filter_map(|paged| match &paged.line {
            Fed::Line(entry) => match sort(&entry.event) {
                Sort::Words(_) => entry.spot.map(|spot| spot.card),
                Sort::Open | Sort::Administrators | Sort::Members => None,
            },
            Fed::Newer {
                seq: _,
                card: _,
                kind: _,
                v: _,
            }
            | Fed::Unread {
                seq: _,
                card: _,
                kind: _,
            } => None,
        })
        .collect();
    facts.cards.clear();
    for id in cards {
        if let Some(card) = judged_on(store, id).await? {
            facts.cards.insert(id, card);
        }
    }
    Ok(())
}

/// Returns `paged` as its reader may see it, decided on `facts`, as this function alone decides it: none where they may not read it, as nobody reads a line of a closed board who holds nothing there; its number, its card and its kind alone, where a newer program wrote it or it is unread; without its words, where a view of its card would not show them; and else whole.
fn told(paged: Paged, facts: &Facts) -> Option<FeedItem> {
    if !facts.reads(&paged) {
        return None;
    }
    let entry = match paged.line {
        Fed::Line(entry) => *entry,
        Fed::Newer {
            seq,
            card,
            kind,
            v: _,
        }
        | Fed::Unread { seq, card, kind } => return Some(FeedItem::newer(seq, card, kind)),
    };
    match sort(&entry.event) {
        Sort::Words(_) => {}
        Sort::Open | Sort::Administrators | Sort::Members => return Some(FeedItem::whole(&entry)),
    }
    Some(match facts.said(&entry) {
        Some((card, said)) => match said.read_by(card, facts.reader_on(card)) {
            Words::Shown => FeedItem::whole(&entry),
            Words::Withheld => FeedItem::withheld(&entry, Some(said.to.clone())),
        },
        None => FeedItem::withheld(&entry, None),
    })
}

impl Facts {
    /// Returns whether the reader reads the line `paged`, with its private words or without: every member does, and no guest, where it has no readers of its own; and a line whose readers were not asked of is not read.
    fn reads(&self, paged: &Paged) -> bool {
        readers(paged).map_or(self.member, |readers| {
            self.held.get(&readers) == Some(&true)
        })
    }

    /// Returns the reader as they read `card`, with whether the check said that they hold `private.read` on its board, which it says of none that it was not asked of.
    fn reader_on(&self, card: &Card) -> Reader {
        let private = Readers::OfPrivateWords(card.board.clone());
        Reader {
            actor: self.reader,
            private: self.held.get(&private) == Some(&true),
        }
    }

    /// Returns the words of `entry` that may be private, with their card, where its card was read and holds them.
    fn said(&self, entry: &Entry) -> Option<(&Card, Said<'_>)> {
        let words = match sort(&entry.event) {
            Sort::Words(words) => words,
            Sort::Open | Sort::Administrators | Sort::Members => return None,
        };
        let card = self.cards.get(&entry.spot?.card)?;
        Some((card, words.said(card, entry)?))
    }

    /// Returns the readers of the private words of each board whose words, on one of `lines` that the reader reads, they are not shown as far as is known.
    fn withheld(&self, lines: &[Paged]) -> BTreeSet<Readers> {
        lines
            .iter()
            .filter(|paged| self.reads(paged))
            .filter_map(|paged| match &paged.line {
                Fed::Line(entry) => self.said(entry),
                Fed::Newer {
                    seq: _,
                    card: _,
                    kind: _,
                    v: _,
                }
                | Fed::Unread {
                    seq: _,
                    card: _,
                    kind: _,
                } => None,
            })
            .filter(|(card, said)| said.read_by(card, self.reader_on(card)) == Words::Withheld)
            .map(|(card, _)| Readers::OfPrivateWords(card.board.clone()))
            .collect()
    }
}

/// Who reads a line, or its private words, where not every member does, each by the permission that they hold.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Readers {
    /// The organisation's administrators, who read its own lines.
    Administrators,
    /// Whoever reads this board, and so the lines of its cards.
    OfBoard(BoardId),
    /// Whoever reads the private words of this board's cards, whoever wrote them and for whom.
    OfPrivateWords(BoardId),
}

/// Returns the readers of `paged`: those of its board; or the administrators, where it names no board or is for them whatever it names. None where every member reads it.
fn readers(paged: &Paged) -> Option<Readers> {
    let of_its_board = || {
        let board = paged.board.clone();
        Some(board.map_or(Readers::Administrators, Readers::OfBoard))
    };
    match &paged.line {
        Fed::Line(entry) => match sort(&entry.event) {
            Sort::Open | Sort::Words(_) => of_its_board(),
            Sort::Administrators => Some(Readers::Administrators),
            Sort::Members => None,
        },
        Fed::Newer {
            seq: _,
            card: _,
            kind: _,
            v: _,
        }
        | Fed::Unread {
            seq: _,
            card: _,
            kind: _,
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
        }
        | Fed::Unread {
            seq,
            card: _,
            kind: _,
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
    /// A note's, which the card does not keep, so that its line alone says who wrote it.
    Note,
}

impl Written {
    /// Returns who wrote the words of the line `entry` on `card` and for whom, as the card's view judges them. None where the card holds no such comment or ask.
    fn said<'a>(&self, card: &'a Card, entry: &Entry) -> Option<Said<'a>> {
        match self {
            Self::Comment(id) => card.comments.get(id).map(Said::comment),
            Self::Ask(id) => card.asks.get(id).map(Said::ask),
            Self::Note => Some(Said {
                author: Some(entry.actor),
                to: &NOTED_FOR,
                private: true,
            }),
        }
    }
}

/// Returns who reads the lines of the kind of `event`. Who reads a board, open or closed, is the check's to say, and no kind's. Each kind is named, so that a new one has no reader until it is given one here.
const fn sort(event: &Event) -> Sort {
    match event {
        Event::CommentAdded(added) if added.private => Sort::Words(Written::Comment(added.comment)),
        Event::CommentEdited(edited) => Sort::Words(Written::Comment(edited.comment)),
        Event::NoteAdded(added) if added.private => Sort::Words(Written::Note),
        Event::AskPut(put) if put.private => Sort::Words(Written::Ask(put.ask)),
        Event::AskAnswered(answered) => Sort::Words(Written::Ask(answered.ask)),
        Event::AskWithdrawn(withdrawn) => Sort::Words(Written::Ask(withdrawn.ask)),
        Event::GrantGiven(_)
        | Event::GrantRevoked(_)
        | Event::PolicyChanged(_)
        | Event::IdentityBound(_)
        | Event::IdentityUnbound(_)
        | Event::TokenEnded(_)
        | Event::InstallationBound(_) => Sort::Administrators,
        Event::OrgCreated(_) | Event::OrgPaused(_) | Event::OrgResumed(_) => Sort::Members,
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
        | Event::ProofGiven(_)
        | Event::ConsultAsked(_)
        | Event::ConsultUnanswered(_)
        | Event::HandoverGiven(_)
        | Event::TurnStarted(_)
        | Event::AttemptLost(_)
        | Event::TurnStopping(_)
        | Event::TurnEnded(_)
        | Event::CardHandedOn(_)
        | Event::PullOpened(_)
        | Event::PullMerged(_)
        | Event::PullClosed(_)
        | Event::AttemptClaimed(_)
        | Event::AttemptStarted(_)
        | Event::EffectFailed(_) => Sort::Open,
    }
}
