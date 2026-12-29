// SPDX-License-Identifier: Apache-2.0
//! A card's view, as each caller reads it: private words for their writer and whom they are for alone, the card's engineer among them; and the card's channel and its owner, for everyone. Which of its texts hide something is in `hidden`, and the feed's pages, as each caller reads them, in `feed`.

mod feed;
mod hidden;

use firstorder_board_application::{Engineer, Presence, card_named, view};
use wire::Sample;
use wire::access::{Caller, Role, Surface};
use wire::board::{ActorId, Addressee, Ask, Assign, CardView, Command, Comment};

use crate::given::{self, comment_id, commit, create, judging, kept, sent};

/// Private words are for their writer and whom they are for alone: a third reader sees that they stand, who wrote them, for whom and when, and not the words; words for everyone are every reader's.
///
/// Scenario: the person of the tests creates the card 1, so that they are its reporter; an engineer, the writer, sends it a comment for everyone, a private comment for its reporter, and the sample's private question for its reporter; then the card is read, and viewed by the writer, by the reporter, and by a guest's laptop.
///
/// Expected behavior:
/// - the writer and the reporter each see the words of both comments and the question as it was put;
/// - the guest sees the words for everyone; of the private comment, its author, that it is for the reporter and private, and no words; of the question, whom it is for and that it is private, and neither the question as it was put nor an option.
#[tokio::test]
async fn private_words_are_for_their_writer_and_whom_they_are_for_alone() {
    let empty = kept(&["main"]).await;
    let store = empty.store();
    let mut judging = judging(&["main"]);
    let writer = ActorId::numbered(0xe002);
    judging.listed.insert(writer, Role::Engineer);
    let guest = ActorId::numbered(0xe003);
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

    let read = card_named(&store, &judging, &given::card(1).to_string())
        .await
        .unwrap();
    let viewed = |caller: &Caller| view(read.clone(), &judging, caller).unwrap();
    let views = [
        viewed(&by_writer),
        viewed(&given::caller()),
        viewed(&Caller::Laptop {
            actor: guest,
            role: Role::Guest,
        }),
    ];
    empty.remove().await.unwrap();

    for whole in &views[..2] {
        assert_eq!(
            said(whole),
            (Some("For everyone."), Some("For the reporter."), true)
        );
    }
    let third = &views[2];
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

/// Private words for the card's engineer are that engineer's: the card's engineer reads them, and its reporter and a guest do not.
///
/// Scenario: the person of the tests creates the card 1, so that they are its reporter; an engineer, the writer, assigns the card to another engineer of the policy, and sends it a private comment for its engineer; then the card is read, and viewed by the card's engineer, by the reporter, and by a guest's laptop.
///
/// Expected behavior:
/// - the card's engineer sees the comment's words;
/// - the reporter and the guest see that it stands, for the engineer and private, and no words.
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

    let read = card_named(&store, &judging, &given::card(1).to_string())
        .await
        .unwrap();
    let viewed = |caller: &Caller| view(read.clone(), &judging, caller).unwrap();
    let views = [
        viewed(&Caller::Laptop {
            actor: engineer,
            role: Role::Engineer,
        }),
        viewed(&given::caller()),
        viewed(&Caller::Laptop {
            actor: ActorId::numbered(0xe003),
            role: Role::Guest,
        }),
    ];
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
/// Scenario: a guest creates the card 1 through `direct`, whose owner is the policy's first; then the card is read, and viewed by an engineer and by the guest.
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

    let read = card_named(&store, &judging, &given::card(1).to_string())
        .await
        .unwrap();
    empty.remove().await.unwrap();

    for reader in [given::caller(), guest.clone()] {
        let view = view(read.clone(), &judging, &reader).unwrap();
        assert_eq!(view.channel.unwrap().as_str(), "direct");
        assert_eq!(view.owner, Some(given::first_owner()));
        assert_eq!(view.reporter, *guest.actor());
    }
}

/// Returns what `view` shows of the card's words: the words of its first and second comments, and whether it shows its first ask as it was put.
fn said(view: &CardView) -> (Option<&str>, Option<&str>, bool) {
    (
        view.comments[0].body.as_deref(),
        view.comments[1].body.as_deref(),
        view.asks[0].put.is_some(),
    )
}
