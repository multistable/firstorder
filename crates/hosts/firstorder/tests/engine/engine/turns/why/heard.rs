// SPDX-License-Identifier: Apache-2.0
//! What is told of an attempt at work beside why its card waits, as its turn host reports it over HTTP: when it was last heard to run, when it is silent, and, to whoever is shown its turn's notes, what the turn does.

use std::num::NonZeroU32;

use wire::flow::{AttemptIs, AttemptNumber, AttemptTold, CardWhy, DoingTold, TurnNumber};

use super::{ADA, GRACE, SILENT};
use crate::engine::at;
use crate::engine::claims::begun;
use crate::engine::turn_endpoints::{report, token_of};

/// What is told of the first attempt of a card's first turn that is claimed, and that nothing was heard of.
const CLAIMED: fn() -> AttemptTold = || AttemptTold {
    turn: TurnNumber::FIRST,
    attempt: AttemptNumber::FIRST,
    is: AttemptIs::Claimed.into(),
    reported_at: None,
    silent_at: None,
    doing: None,
};

/// An attempt at work is told beside why its card waits, as its turn host reports it: that it was heard to run at its last report, when it is silent, and since when the turn does what it does. A build's words are told to whoever reads the card; an investigation's, which its policy has held, to whoever reads private words, and to nobody else, who is told all but them.
///
/// Scenario: a card waits for its build and another to be looked at; the engine begins the turn of each, and the pool claims it, naming the one that it holds already. Grace asks why each waits. The turn host of each reports that its turn reads the code, and a second after with nothing of what it does; and Grace, the policy's owner, and Ada, a reporter, each ask why the card waits.
///
/// Expected behavior:
/// - once claimed, each is told as claimed, with no time and nothing that its turn does;
/// - after the reports, Grace is told of each that it started, that it reported last at the second report and is silent two minutes after it, and that it reads the code since the first; and the time of her answer and how many lines the card has;
/// - Ada is told of the build all that Grace is, and of the investigation all but what it does.
#[tokio::test]
async fn an_attempt_at_work_is_told_as_it_reports_and_its_words_to_whoever_is_shown_its_notes() {
    let (both, lease) = begun(2).await;
    let mut program = both.read_by_grace(lease, 1).await;
    let (build, look) = (program.waiting().await, program.created().await);
    let (mut claims, mut held) = (Vec::new(), Vec::new());
    for card in [build, look] {
        program.advances(card).await;
        // The tests' keys take the token of a call's first claim alone.
        let claim = program.claims(&held).await.claims.remove(0);
        held.push(claim.attempt_ref());
        claims.push((card, claim));
    }

    let mut claimed = Vec::new();
    let mut told = Vec::new();
    for (card, claim) in &claims {
        let card = *card;
        claimed.push(program.why(card).await.attempt);
        for doing in [Some("Reading the code."), None] {
            let (said, token) = (report(doing, 40), token_of(claim));
            let answer = program.tells(claim, &token, "report", &said).await;
            assert_eq!(answer.0, 200);
        }
        let lines = u32::try_from(program.both.entries(card).await.len()).unwrap();
        let (graces, adas) = (
            program.why_to(GRACE, card).await,
            program.why_to(ADA, card).await,
        );
        told.push((program.seconds, NonZeroU32::new(lines), graces, adas));
    }
    program.both.remove().await;

    assert_eq!(claimed, [Some(CLAIMED()), Some(CLAIMED())]);
    let started = |last: u32| AttemptTold {
        is: AttemptIs::Started.into(),
        reported_at: Some(at(last)),
        silent_at: Some(at(last + SILENT)),
        doing: Some(DoingTold {
            says: "Reading the code.".to_owned(),
            says_hides: false,
            since: at(last - 1),
        }),
        ..CLAIMED()
    };
    for (last, lines, graces, _) in &told {
        assert_eq!(graces.attempt, Some(started(*last)));
        assert_eq!((graces.now, graces.revision), (Some(at(*last)), *lines));
    }
    let [(_, _, of_build, adas_build), (last, _, of_look, adas_look)] = told.as_slice() else {
        panic!("what is told of two cards: {told:?}");
    };
    assert_eq!(adas_build, of_build);
    let but_its_words = AttemptTold {
        doing: None,
        ..started(*last)
    };
    assert_eq!(
        *adas_look,
        CardWhy {
            attempt: Some(but_its_words),
            ..of_look.clone()
        }
    );
}
