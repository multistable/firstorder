// SPDX-License-Identifier: Apache-2.0
//! Cards of one id: a create that another unit beat to a card of the same id runs once more, and finds what the other kept; a split's piece that names a card already, and what comes before that; a split whose card is kept between its read and its lock; a turn's create that waits for a take of the turn's own card; two people who pause one card, and two who pass one held comment on; and as many splits at once as the store has connections.

use std::num::NonZeroU32;
use std::sync::Mutex;

use tokio::task::JoinSet;

use board_ports::Line;
use firstorder_board_application::Store;
use wire::access::{Caller, Classification, Kind, Role as PersonRole, Turn};
use wire::board::{
    ActorId, CardCreated, CardTaken, Command, CommentAdded, Holder, Move, Pause, Piece, Resume,
    Role, Split, TagAdded, Via,
};
use wire::flow::TurnNumber;
use wire::log::Event;
use wire::{Code, Open, Sample};

use crate::commit::code;
use crate::given::{
    Granted, board, caller, card, comment, comment_id, commit, create, head, judging, kept, key,
    pass, paused_tag, person, sent, untaken, viewed,
};
use crate::twisted::{Twist, Twisted};

/// A create that another unit beat to a card of the same id, on another board, runs once more, and is refused `duplicate`, which its key keeps.
///
/// Scenario: on a store whose policy states the boards `main` and `side`, a unit locks `side` and the card 9, creates the card 9 on `side` and holds before it finishes; meanwhile a person creates the card 9 on `main`, whose unit comes to wait for the first's; the first finishes; the person's create is sent again under its key.
///
/// Expected behavior:
/// - the create is refused `duplicate`, and the same refusal answers it again;
/// - the card 9 is on `side`, and the next card of `main` still takes the number 1.
#[tokio::test]
async fn a_create_that_another_unit_beat_to_its_card_runs_once_more_and_is_refused_duplicate() {
    let empty = kept(&["main", "side"]).await;
    let store = empty.store();
    let both = judging(&["main", "side"]);
    let unit = store.begin().await.unwrap();
    let (unit, number) = store.lock_board(unit, &board("side")).await.unwrap();
    let (unit, _) = store.lock(unit, card(9)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (holding, _) = store
        .append(unit, &[created(9, "side", number)])
        .await
        .unwrap();
    let (on_main, person, race) = (create(9, Some("main")), caller(), key("race"));
    let sent = || commit(&store, &both, card(9), &on_main, &person, &race, None);

    let (raced, finished) = tokio::join!(sent(), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let again = sent().await;
    let kept_on = store.read_card(card(9)).await.unwrap();
    let unit = store.begin().await.unwrap();
    let (_, next) = store.lock_board(unit, &board("main")).await.unwrap();
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(code(&raced), Some(Code::Duplicate));
    assert_eq!(again, raced);
    let on = match kept_on {
        Some(firstorder_board_application::Read::Card(card)) => Some(card.board),
        Some(firstorder_board_application::Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    };
    assert_eq!(on, Some(board("side")));
    assert_eq!(next, NonZeroU32::MIN);
}

/// A split whose piece names a card that the store holds is refused `duplicate`, which its key keeps, and the same split of new pieces takes the board's next numbers.
///
/// Scenario: the cards 1 and 2 are created, and the card 1 is moved into working; the card 1 is split into the cards 2 and 3 under the key `split`, twice; then into the cards 3 and 4 under `pieces`.
///
/// Expected behavior:
/// - the first split is refused `duplicate` both times, with one refusal, and the log's head does not move;
/// - the second commits, and the card 4 takes the number 4, after the card 3's.
#[tokio::test]
async fn a_split_whose_piece_names_a_card_already_is_refused_duplicate() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    sent(&store, card(2), &create(2, None), "create-2")
        .await
        .unwrap();
    let working = Command::Move(Move { to: Role::Working });
    sent(&store, card(1), &working, "working").await.unwrap();
    let before = head(&store).await;

    let refused = sent(&store, card(1), &split(&[2, 3]), "split").await;
    let again = sent(&store, card(1), &split(&[2, 3]), "split").await;
    let after = head(&store).await;
    let split = sent(&store, card(1), &split(&[3, 4]), "pieces").await;
    let fourth = store.read_card(card(4)).await.unwrap();
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::Duplicate));
    assert_eq!(again, refused);
    assert_eq!(after, before);
    assert!(split.is_ok(), "{split:?}");
    let number = match fourth {
        Some(firstorder_board_application::Read::Card(card)) => Some(card.number.get()),
        Some(firstorder_board_application::Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => None,
    };
    assert_eq!(number, Some(4));
}

/// A split that expects another revision than its card's, and whose piece names a card that the store holds, is refused `stale` and not `duplicate`.
///
/// Scenario: the cards 1 and 2 are created, and the card 1 is moved into working; the card 1 is split into the cards 2 and 3, expecting the revision that its create left it at.
///
/// Expected behavior:
/// - the split is refused `stale`, and the log's head does not move.
#[tokio::test]
async fn a_split_that_expects_another_revision_is_refused_stale_before_a_pieces_duplicate() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let created = sent(&store, card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    sent(&store, card(2), &create(2, None), "create-2")
        .await
        .unwrap();
    let working = Command::Move(Move { to: Role::Working });
    sent(&store, card(1), &working, "working").await.unwrap();
    let before = head(&store).await;

    let refused = commit(
        &store,
        &judging(&["main"]),
        card(1),
        &split(&[2, 3]),
        &caller(),
        &key("split"),
        Some(created.revision),
    )
    .await;
    let after = head(&store).await;
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::Stale));
    assert_eq!(after, before);
}

/// A split whose card another unit keeps after the split read it, and before its lock, is decided on the card as its lock reads it, and never answered as the program's bug.
///
/// Scenario: a unit locks the board `main` and the card 7, makes the card 7 there, in intake, and holds before it finishes; a person splits the card 7 under the key `late` through a store that lets that unit finish once the split has read the card and found none; then the split is sent again under `late`.
///
/// Expected behavior:
/// - the split is refused `before_acceptance`, as the board decides it of a card in intake, and the same refusal answers it again;
/// - the card 7 is the one card that the log made.
#[tokio::test]
async fn a_split_whose_card_is_kept_between_its_read_and_its_lock_is_decided_on_the_card() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let unit = store.begin().await.unwrap();
    let (unit, number) = store.lock_board(unit, &board("main")).await.unwrap();
    let (unit, _) = store.lock(unit, card(7)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let (holding, _) = store
        .append(unit, &[created(7, "main", number)])
        .await
        .unwrap();
    let late = Twisted::new(
        empty.store(),
        Twist::FinishedAfterTheRead(Mutex::new(Some(holding))),
    );
    let pieces = split(&[8, 9]);
    let main = judging(&["main"]);

    let refused = commit(
        &late,
        &main,
        card(7),
        &pieces,
        &caller(),
        &key("late"),
        None,
    )
    .await;
    let again = sent(&store, card(7), &pieces, "late").await;
    let pieces_kept = [
        store.read_card(card(8)).await,
        store.read_card(card(9)).await,
    ];
    empty.remove().await.unwrap();

    assert_eq!(code(&refused), Some(Code::BeforeAcceptance), "{refused:?}");
    assert_eq!(again, refused);
    assert_eq!(pieces_kept, [Ok(None), Ok(None)]);
}

/// A turn's create is judged by the turn's own card as the lock of the create's own unit reads it: where a person is taking that card as the create comes, the create waits, and is refused once the take is kept, though the card was read free before the create's unit began.
///
/// Scenario: a person creates the card 1; a unit locks it, writes that they took it, and holds before it finishes. A live investigation's turn on the card 1 creates the card 2, whose unit comes to wait for the first's; the first finishes.
///
/// Expected behavior:
/// - the create is refused `taken`, and the store holds no card 2.
#[tokio::test]
async fn a_turns_create_that_waits_for_a_take_is_refused_once_the_take_is_kept() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let taken = Line {
        event: Event::CardTaken(CardTaken {
            from: Open::Known(Holder::Program),
        }),
        ..created(1, "main", NonZeroU32::MIN)
    };
    let (holding, _) = store.append(unit, &[taken]).await.unwrap();
    let turned = Caller::Turn(Turn {
        actor: ActorId::numbered(0xd001),
        kind: Kind::Investigate,
        card: card(1),
        number: TurnNumber::FIRST,
        live: true,
    });
    let (main, files, late) = (judging(&["main"]), untaken(2), key("late"));

    let (refused, finished) = tokio::join!(
        commit(&store, &main, card(2), &files, &turned, &late, None),
        async {
            empty.waiter().await.unwrap();
            store.finish(holding).await
        }
    );
    let second = store.read_card(card(2)).await;
    empty.remove().await.unwrap();

    finished.unwrap();
    assert_eq!(code(&refused), Some(Code::Taken));
    assert_eq!(second, Ok(None));
}

/// Two people who pause one card at one moment are judged one after the other, under the card's lock, and the card keeps both pauses, so that no agent of either resumes it.
///
/// Scenario: a person creates the card 1; a unit locks it, writes that another engineer paused it, and holds before it finishes. The person pauses the card, and their unit comes to wait for the first's; the first finishes. Then the person's laptop resumes the card.
///
/// Expected behavior:
/// - the person's pause commits, and the card keeps the other engineer's pause and then theirs;
/// - the laptop's resume is refused `person_only`.
#[tokio::test]
async fn two_people_who_pause_a_card_at_one_moment_are_both_kept() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut main = judging(&["main"]);
    main.tags = [paused_tag()].into();
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let other = ActorId::numbered(0xe015);
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let paused = Line {
        event: Event::TagAdded(TagAdded {
            tag: "paused".parse().unwrap(),
            plain: false,
            reason: None,
        }),
        actor: other,
        ..created(1, "main", NonZeroU32::MIN)
    };
    let (holding, _) = store.append(unit, &[paused]).await.unwrap();
    let pause = Command::Pause(Pause { reason: None });
    let resume = Command::Resume(Resume { reason: None });
    let themselves = caller();
    let laptop = Caller::Laptop {
        actor: person(),
        role: PersonRole::Engineer,
    };
    let sends = async |by: &Caller, command: &Command, text: &str| {
        commit(&store, &main, card(1), command, by, &key(text), None).await
    };

    let (second, finished) = tokio::join!(sends(&themselves, &pause, "second"), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let stands = store.read_card(card(1)).await.unwrap();
    let refused = sends(&laptop, &resume, "resume").await;
    empty.remove().await.unwrap();

    finished.unwrap();
    assert!(second.is_ok(), "{second:?}");
    let by: Vec<ActorId> = match stands {
        Some(firstorder_board_application::Read::Card(card)) => {
            card.pauses.iter().map(|pause| pause.by).collect()
        }
        Some(firstorder_board_application::Read::Newer {
            board: _,
            kind: _,
            v: _,
        })
        | None => Vec::new(),
    };
    assert_eq!(by, [other, person()]);
    assert_eq!(code(&refused), Some(Code::PersonOnly));
}

/// Two engineers who pass one held comment on at one moment are judged one after the other, under the card's lock: neither is refused, and the ask that waited on the comment is settled once, by the first.
///
/// Scenario: a person creates the card 1, and an investigation that may read private data comments on it. A unit locks the card, writes that another engineer passed the comment on, and holds before it finishes; the person passes the comment on, and their unit comes to wait for the first's; the first finishes.
///
/// Expected behavior:
/// - the person's comment commits, and the card shows both, each of which names the held comment;
/// - the ask tells that the other engineer settled it.
#[tokio::test]
async fn two_engineers_who_pass_a_comment_on_at_one_moment_are_both_taken() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut main = judging(&["main"]);
    main.may_read.investigate = Classification::Restricted;
    sent(&store, card(1), &untaken(1), "create-1")
        .await
        .unwrap();
    let investigation = Caller::Turn(Turn {
        actor: ActorId::numbered(0xd002),
        kind: Kind::Investigate,
        card: card(1),
        number: TurnNumber::FIRST,
        live: true,
    });
    let (words, themselves) = (comment(1, "The customer has none."), caller());
    let sends = async |by: &Caller, command: &Command, text: &str| {
        commit(&store, &main, card(1), command, by, &key(text), None).await
    };
    sends(&investigation, &words, "held").await.unwrap();
    let other = ActorId::numbered(0xe015);
    let unit = store.begin().await.unwrap();
    let (unit, _) = store.lock(unit, card(1)).await.unwrap();
    let (unit, _) = store.now(unit).await.unwrap();
    let passed = Line {
        event: Event::CommentAdded(CommentAdded {
            comment: comment_id(2),
            passes: Some(comment_id(1)),
            ..CommentAdded::samples().swap_remove(3)
        }),
        actor: other,
        ..created(1, "main", NonZeroU32::MIN)
    };
    let (holding, _) = store.append(unit, &[passed]).await.unwrap();

    let passes = pass(3, 1, "One customer has none.");
    let (second, finished) = tokio::join!(sends(&themselves, &passes, "second"), async {
        empty.waiter().await.unwrap();
        store.finish(holding).await
    });
    let by = (&Granted::default(), &main);
    let view = viewed(&store, by, &card(1).to_string(), &themselves).await;
    empty.remove().await.unwrap();

    finished.unwrap();
    assert!(second.is_ok(), "{second:?}");
    let view = view.unwrap();
    let passes: Vec<_> = view.comments.iter().map(|said| said.passes).collect();
    assert_eq!(passes, [None, Some(comment_id(1)), Some(comment_id(1))]);
    let settled: Vec<_> = view.asks.iter().map(|ask| ask.settled_by).collect();
    assert_eq!(settled, [Some(other)]);
}

/// As many splits as the store has connections, sent at once, each commit: no unit of theirs asks the store for a second connection while it holds its first, which would leave every unit waiting for one.
///
/// Scenario: on the tests' database, whose store has [`SPLITS`] connections, the cards 1 to [`SPLITS`] are created and moved into working; then each is split into two pieces of its own, all at once, each under a key of its own.
///
/// Expected behavior:
/// - every split commits, within the test's time, as that many comments at once would.
#[tokio::test]
async fn as_many_splits_at_once_as_the_store_has_connections_each_commit() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let working = Command::Move(Move { to: Role::Working });
    for n in 1..=SPLITS {
        sent(&store, card(n), &create(n, None), &format!("create-{n}"))
            .await
            .unwrap();
        sent(&store, card(n), &working, &format!("working-{n}"))
            .await
            .unwrap();
    }
    let mut splits = JoinSet::new();
    for n in 1..=SPLITS {
        let store = empty.store();
        splits.spawn(async move {
            let pieces = split(&[n + SPLITS, n + 2 * SPLITS]);
            sent(&store, card(n), &pieces, &format!("split-{n}")).await
        });
    }

    let answers = splits.join_all().await;
    empty.remove().await.unwrap();

    assert_eq!(answers.len(), usize::from(SPLITS));
    assert!(answers.iter().all(Result::is_ok), "{answers:?}");
}

/// How many connections the store of the tests' database has: the driver's own number, which `firstorder-pg` keeps.
const SPLITS: u8 = 10;

/// Returns a split into the cards numbered `pieces`.
fn split(pieces: &[u8]) -> Command {
    Command::Split(Split {
        pieces: pieces
            .iter()
            .map(|n| Piece {
                card: card(*n),
                title: format!("The piece {n}"),
            })
            .collect(),
    })
}

/// Returns a line that creates the card numbered `n` on `on`, numbered `number` there, in intake, by the person through the page.
fn created(n: u8, on: &str, number: NonZeroU32) -> Line {
    let mut made = CardCreated::samples().into_iter().next().unwrap();
    made.id = card(n);
    made.board = board(on);
    made.number = number;
    made.from = None;
    Line {
        card: Some(card(n)),
        event: Event::CardCreated(made),
        actor: person(),
        via: Via::Page,
        policy: judging(&["main"]).policy,
        cause: None,
    }
}
