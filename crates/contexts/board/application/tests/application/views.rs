// SPDX-License-Identifier: Apache-2.0
//! A card's view, as each caller reads it: private words for their writer, whom they are for, the card's engineer among them, and whoever holds `private.read` on its board; and the card's channel, its owner, its proof and who paused it, for everyone. Who may read a card of a board that the policy closes, and one that a newer program wrote, is in `closed`. Who is told an agent's words that are held, whichever way they read the card, is in `held`. Which of its texts hide something is in `hidden`, the feed's pages, as each caller reads them, in `feed`, the list of the open cards in `listed`, and that of the asks that wait in `asked`. What it tells of a consult is in `consults`, of an ask that is settled in `settled`, of the card's close in `ended`, what its reader may do on it in `may`, and what a turn is told of its own card in `turn`. Who is shown what a turn that runs on the card does is in `doing`.

mod asked;
mod closed;
mod consults;
mod doing;
mod ended;
mod feed;
mod held;
mod hidden;
mod listed;
mod may;
mod settled;
mod turn;

use firstorder_board_application::{Engineer, Judging, Presence, Store};
use serde_json::json;
use wire::Sample;
use wire::access::{Caller, Role, Surface};
use wire::board::{
    ActorId, Addressee, Ask, Assign, CardView, Command, Comment, Pause, Proof, ProofGiven, Resume,
    Via,
};

use crate::given::{self, Granted, comment_id, commit, create, judging, kept, sent};

/// Returns the tests' policy, under which each of `reporters` is a reporter, who reads every card and no private words of others, and the engineer whom it lists is the one of [`HOLDER`].
fn reading(reporters: &[ActorId]) -> Judging {
    let mut reading = judging(&["main"]);
    let listed = reporters.iter().map(|actor| (*actor, Role::Reporter));
    reading.listed.extend(listed);
    reading.listed.insert(HOLDER, Role::Engineer);
    reading
}

/// An engineer who is nobody to any card here, and so holds `private.read` on each board and nothing else that shows them private words.
const HOLDER: ActorId = ActorId::numbered(0xe00f);

/// Returns the laptop's session of `actor`.
const fn laptop(actor: ActorId) -> Caller {
    Caller::Laptop {
        actor,
        role: Role::Reporter,
    }
}

/// Private words are for their writer, for whom they are for, and for whoever holds `private.read` on the card's board: a third reader sees that they stand, who wrote them, for whom and when, and not the words; words for everyone are every reader's.
///
/// Scenario: the person of the tests creates the card 1, so that they are its reporter; an engineer, the writer, sends it a comment for everyone, a private comment for its reporter, and the sample's private question for its reporter; then, under a policy that lists them and a third as reporters, who hold no `private.read`, the card is viewed by the writer, by the reporter, by an engineer who is nobody to the card, and by the third, each through their laptop.
///
/// Expected behavior:
/// - the writer, the reporter and the engineer each see the words of both comments and the question as it was put;
/// - the third sees the words for everyone; of the private comment, its author, that it is for the reporter and private, and no words; of the question, whom it is for and that it is private, and neither the question as it was put nor an option.
#[tokio::test]
async fn private_words_are_for_their_writer_whom_they_are_for_and_whoever_reads_private_words() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut judging = judging(&["main"]);
    let writer = ActorId::numbered(0xe002);
    judging.listed.insert(writer, Role::Engineer);
    let third = ActorId::numbered(0xe003);
    let by_writer = Caller::Person {
        actor: writer,
        role: Role::Engineer,
        surface: Surface::Page,
    };
    sent(&store, given::card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let words = |n: u8, body: &str, to: Option<Addressee>, private: Option<bool>| {
        Command::Comment(Comment {
            comment: comment_id(n),
            body: body.to_owned(),
            to,
            private,
            reply_to: None,
        })
    };
    for (key, command) in [
        ("comment-1", words(1, "For everyone.", None, None)),
        (
            "comment-2",
            words(
                2,
                "For the reporter.",
                Some(Addressee::Reporter),
                Some(true),
            ),
        ),
        ("ask-1", Command::Ask(Ask::samples().remove(0))),
    ] {
        commit(
            &store,
            &judging,
            given::card(1),
            &command,
            &by_writer,
            &given::key(key),
            None,
        )
        .await
        .unwrap();
    }

    let reading = reading(&[writer, given::person(), third]);
    let mut views = Vec::new();
    for reader in [writer, given::person(), HOLDER, third] {
        views.push(viewed(&store, &reading, reader).await);
    }
    empty.remove().await.unwrap();

    for whole in &views[..3] {
        assert_eq!(
            said(whole),
            (Some("For everyone."), Some("For the reporter."), true)
        );
    }
    let third = &views[3];
    assert_eq!(said(third), (Some("For everyone."), None, false));
    let private = &third.comments[1];
    assert_eq!(
        (private.author, &private.to, private.private),
        (writer, &Addressee::Reporter.into(), true)
    );
    let asked = &third.asks[0];
    assert_eq!(
        (&asked.to, asked.private, &asked.option),
        (&Addressee::Reporter.into(), true, &None)
    );
}

/// Private words for the card's engineer are that engineer's: whoever is the card's engineer reads them, though they hold no `private.read`, and its reporter and a third do not.
///
/// Scenario: the person of the tests creates the card 1, so that they are its reporter; an engineer, the writer, assigns the card to another engineer of the policy, and sends it a private comment for its engineer; then, under a policy that lists the three as reporters, the card is viewed by the card's engineer, by the reporter, and by a third, each through their laptop.
///
/// Expected behavior:
/// - the card's engineer sees the comment's words;
/// - the reporter and the third see that it stands, for the engineer and private, and no words.
#[tokio::test]
async fn private_words_for_the_engineer_are_the_cards_engineers() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let (writer, engineer) = (ActorId::numbered(0xe002), ActorId::numbered(0xe004));
    let judging = {
        let mut judging = judging(&["main"]);
        judging.listed.insert(writer, Role::Engineer);
        judging.engineers = vec![Engineer {
            actor: engineer,
            presence: Presence::Present,
        }];
        judging
    };
    let by_writer = Caller::Person {
        actor: writer,
        role: Role::Engineer,
        surface: Surface::Page,
    };
    sent(&store, given::card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    for (key, command) in [
        ("assign-1", Command::Assign(Assign { engineer })),
        (
            "comment-1",
            Command::Comment(Comment {
                comment: comment_id(1),
                body: "For the engineer.".to_owned(),
                to: Some(Addressee::Engineer),
                private: Some(true),
                reply_to: None,
            }),
        ),
    ] {
        commit(
            &store,
            &judging,
            given::card(1),
            &command,
            &by_writer,
            &given::key(key),
            None,
        )
        .await
        .unwrap();
    }

    let readers = [engineer, given::person(), ActorId::numbered(0xe003)];
    let reading = reading(&readers);
    let mut views = Vec::new();
    for reader in readers {
        views.push(viewed(&store, &reading, reader).await);
    }
    empty.remove().await.unwrap();

    assert_eq!(
        views
            .iter()
            .map(|view| view.comments[0].body.as_deref())
            .collect::<Vec<_>>(),
        [Some("For the engineer."), None, None]
    );
    for view in &views[1..] {
        let comment = &view.comments[0];
        assert_eq!(
            (&comment.to, comment.private),
            (&Addressee::Engineer.into(), true)
        );
    }
}

/// A card's view shows the channel that the card came through and its owner, to whoever reads the card.
///
/// Scenario: a guest creates the card 1 through `direct`, whose owner is the policy's first; then the card is viewed by an engineer and by the guest.
///
/// Expected behavior:
/// - each sees `direct`, and the first owner as the card's owner, where its reporter is the guest.
#[tokio::test]
async fn a_card_shows_its_channel_and_its_owner() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let judging = judging(&["main"]);
    let guest = Caller::Person {
        actor: ActorId::numbered(0xe003),
        role: Role::Guest,
        surface: Surface::Page,
    };
    commit(
        &store,
        &judging,
        given::card(1),
        &given::untaken(1),
        &guest,
        &given::key("create-1"),
        None,
    )
    .await
    .unwrap();

    let (named, by) = (given::card(1).to_string(), (&Granted::default(), &judging));
    let views = [
        given::viewed(&store, by, &named, &given::caller()).await,
        given::viewed(&store, by, &named, &guest).await,
    ];
    empty.remove().await.unwrap();

    for view in views {
        let view = view.unwrap();
        assert_eq!(view.channel.unwrap().as_str(), "direct");
        assert_eq!(view.owner, Some(given::first_owner()));
        assert_eq!(view.reporter, *guest.actor());
    }
}

/// A card's view shows the last proof that was given, whole, to whoever reads the card, and nothing of the one before it; and of a card with none, that there is none.
///
/// Scenario: the person of the tests creates the card 1, which their laptop gives a proof of two repositories, and then one of a single repository, whose run failed. The card is viewed before the first, after it and after the second by its engineer, and at last by a reporter who is nobody to it, each through their laptop.
///
/// Expected behavior:
/// - before the first, the view holds no proof;
/// - after each, it holds the entries of that one and no other;
/// - the reporter is shown what the engineer is.
#[tokio::test]
async fn a_card_shows_its_last_proof_to_whoever_reads_it() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, given::card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let third = ActorId::numbered(0xe003);
    let reading = reading(&[third]);
    let laptop = Caller::Laptop {
        actor: given::person(),
        role: Role::Engineer,
    };

    let mut shown = vec![viewed(&store, &reading, given::person()).await.proof];
    for (at, proof) in Proof::samples().into_iter().take(2).enumerate() {
        let (command, key) = (Command::Proof(proof), given::key(&format!("proof-{at}")));
        let card = given::card(1);
        commit(&store, &reading, card, &command, &laptop, &key, None)
            .await
            .unwrap();
        shown.push(viewed(&store, &reading, given::person()).await.proof);
    }
    shown.push(viewed(&store, &reading, third).await.proof);
    empty.remove().await.unwrap();

    let [two, one, _] = ProofGiven::samples().try_into().unwrap();
    assert_eq!(shown, [None, Some(two), Some(one.clone()), Some(one)]);
}

/// A card's view says who paused the card, through which door and when, to whoever reads it, for as long as it stands paused.
///
/// Scenario: the person of the tests creates the card 1; their laptop pauses it for a reason, and pauses it again; and they resume it. The card is viewed by a reporter who is nobody to it before the pause, after it and after the resume.
///
/// Expected behavior:
/// - before the pause and after the resume, the view says that nobody paused it;
/// - between them, it says that the laptop's person did, through a laptop, at the time that the second pause is told; and its tag `paused` holds the reason.
#[tokio::test]
async fn a_card_says_who_paused_it_for_as_long_as_it_stands_paused() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    sent(&store, given::card(1), &create(1, None), "create-1")
        .await
        .unwrap();
    let third = ActorId::numbered(0xe003);
    let mut reading = reading(&[third]);
    reading.tags = [given::paused_tag()].into();
    let laptop = Caller::Laptop {
        actor: given::person(),
        role: Role::Engineer,
    };
    let reason = Some("The brief is wrong.".to_owned());
    let pause = Command::Pause(Pause {
        reason: reason.clone(),
    });
    let resume = Command::Resume(Resume { reason: None });
    let sends = async |caller: &Caller, command: &Command, key: &str| {
        let key = given::key(key);
        commit(
            &store,
            &reading,
            given::card(1),
            command,
            caller,
            &key,
            None,
        )
        .await
    };

    let before = viewed(&store, &reading, third).await.paused;
    sends(&laptop, &pause, "pause").await.unwrap();
    let stands = viewed(&store, &reading, third).await;
    let again = sends(&laptop, &pause, "again").await.unwrap_err();
    sends(&given::caller(), &resume, "resume").await.unwrap();
    let after = viewed(&store, &reading, third).await.paused;
    empty.remove().await.unwrap();

    assert_eq!((before, after), (None, None));
    let paused = stands.paused.unwrap();
    assert_eq!(
        (paused.by, paused.via),
        (given::person(), Via::Laptop.into())
    );
    assert_eq!(
        json!(again)["details"]["since"],
        json!(paused.at),
        "{again:?}"
    );
    assert_eq!(stands.tags[0].reason, reason);
}

/// A card's view says who paused the card first, and beside it who paused it as well, through which door, when and why, until a resume ends each pause; and it says nothing of anybody else where nobody did.
///
/// Scenario: the person of the tests creates the card 1, and their laptop pauses it for a reason; an engineer pauses it from a page, for another; and the person resumes it. The card is viewed by a reporter after each.
///
/// Expected behavior:
/// - after the first pause, the view says that the person paused it, and its JSON names nobody else under `paused`;
/// - after the second, it says so still, with the reason of the first as its tag's, and lists the engineer's under `also`, through the page, for their reason and no earlier than the first;
/// - after the resume, it says that nobody paused it.
#[tokio::test]
async fn a_card_says_who_paused_it_as_well_until_a_resume_ends_each_pause() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let third = ActorId::numbered(0xe003);
    let mut reading = reading(&[third]);
    reading.tags = [given::paused_tag()].into();
    let laptop = Caller::Laptop {
        actor: given::person(),
        role: Role::Engineer,
    };
    let holder = Caller::Person {
        actor: HOLDER,
        role: Role::Engineer,
        surface: Surface::Page,
    };
    let pause = |reason: &str| {
        Command::Pause(Pause {
            reason: Some(reason.to_owned()),
        })
    };
    let steps = [
        (given::caller(), create(1, None)),
        (laptop, pause("The brief is wrong.")),
        (holder, pause("It writes to my table.")),
        (given::caller(), Command::Resume(Resume { reason: None })),
    ];
    let mut told = Vec::new();
    for (at, (caller, command)) in steps.iter().enumerate() {
        let (one, key) = (given::card(1), given::key(&format!("step-{at}")));
        commit(&store, &reading, one, command, caller, &key, None)
            .await
            .unwrap();
        told.push(viewed(&store, &reading, third).await);
    }
    empty.remove().await.unwrap();

    let [_, first, second, resumed] = told.as_slice() else {
        panic!("a view after each of the four steps: {told:?}")
    };
    let (alone, beside) = (
        first.paused.clone().unwrap(),
        second.paused.clone().unwrap(),
    );
    assert_eq!(
        (alone.by, alone.via.clone()),
        (given::person(), Via::Laptop.into())
    );
    assert_eq!(json!(alone).get("also"), None);
    assert_eq!((beside.by, beside.at), (alone.by, alone.at));
    assert_eq!(second.tags, first.tags);
    let [also] = beside.also.as_slice() else {
        panic!("one pause beside the first: {beside:?}")
    };
    let why = Some("It writes to my table.".to_owned());
    assert_eq!(
        (also.by, also.via.clone(), also.reason.clone()),
        (HOLDER, Via::Page.into(), why)
    );
    assert!(also.at >= beside.at, "{beside:?}");
    assert_eq!(resumed.paused, None);
}

/// Returns the card 1 as the laptop of `reader` views it under `reading`, where nobody holds a grant but the one that the policy implies.
async fn viewed<S: Store>(store: &S, reading: &Judging, reader: ActorId) -> CardView {
    let (named, by) = (given::card(1).to_string(), (&Granted::default(), reading));
    given::viewed(store, by, &named, &laptop(reader))
        .await
        .unwrap()
}

/// Returns what `view` shows of the card's words: the words of its first and second comments, and whether it shows its first ask as it was put.
fn said(view: &CardView) -> (Option<&str>, Option<&str>, bool) {
    (
        view.comments[0].body.as_deref(),
        view.comments[1].body.as_deref(),
        view.asks[0].put.is_some(),
    )
}
