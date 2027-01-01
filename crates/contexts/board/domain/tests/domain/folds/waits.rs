// SPDX-License-Identifier: Apache-2.0
//! Whom an ask of a card waits for, and which asks of a card wait, as its lines fold.

use std::collections::BTreeSet;

use firstorder_board_domain::{
    Ask, Card, Settled, Settling, WaitingAsk, listed, waiting, waits_for,
};
use serde_json::json;
use wire::Open;
use wire::access::Role as PersonRole;
use wire::board::{
    ActorId, Addressee, AskAnswered, AskKind, AskPut, AskWithdrawn, Assignment, CardAssigned,
    CardTaken, Holder, Need, Seq,
};
use wire::log::Event;

use super::card;
use crate::fixtures::{ada, bug, engineer, entry, grace, id, now, person, reporter, steward};

/// An engineer who reads the card, and has no part in it.
fn bystander() -> ActorId {
    id(60)
}

/// Returns the ask `n`, a plain question for `to`, as it was put.
fn put(n: u128, to: Open<Addressee>) -> AskPut {
    AskPut {
        ask: id(n),
        kind: Open::Known(AskKind::Question),
        to,
        private: false,
        held_for: None,
        question: "Does the export keep the header?".to_owned(),
        options: Vec::new(),
        recommend: None,
        default: None,
        reversible: true,
        blocking: false,
        need: Open::Known(Need::ProductDecision),
    }
}

/// Returns the ask for `to` that the bystander put, settled as `settled`.
fn ask(to: Open<Addressee>, settled: Option<Settled>) -> Ask {
    Ask {
        put: put(70, to),
        asker: bystander(),
        shown: None,
        settled,
    }
}

/// Returns the card of the folds, the reporter's, that `owner` owns, whose engineer is `engineer`, held as `holder` says.
fn of(owner: ActorId, engineer: Option<ActorId>, holder: Open<Holder>) -> Card {
    Card {
        owner,
        engineer,
        holder,
        ..card()
    }
}

/// An ask for the reporter or for the engineer waits for that person, one for everyone for whoever has a part in the card and for nobody else, and one that is settled, or whose addressee names no one yet, for nobody.
///
/// Scenario: the reporter's card stands in four ways: owned by the steward, its engineer ada, and held by grace; owned by its reporter, its engineer ada, who holds it herself; owned by its reporter, with no engineer, held by the program; and that one, held by a holder of a newer program. An ask of each is for the reporter, for the engineer, for everyone, for the reporters of its duplicates and for an addressee of a newer program; and one of the first card for everyone is answered, and one is withdrawn. A bystander, who put each of them and reads the card, has no part in it.
///
/// Expected behavior:
/// - for the reporter, each waits for the reporter; for the engineer, for ada on the first two cards, and for nobody on the others;
/// - for everyone, the first waits for ada, grace, the reporter and the steward; the second for ada and the reporter, each once; and the others for the reporter alone;
/// - for the reporters of duplicates, and for the addressee that is not known, each waits for nobody;
/// - neither the answered ask nor the withdrawn one waits for anybody;
/// - none waits for the bystander, though each for everyone is addressed to them too, and each is addressed to whomever it waits for.
#[test]
fn an_ask_waits_for_whom_it_names_and_one_for_everyone_for_the_cards_own_people_alone() {
    let held = |actor| Open::Known(Holder::Person { actor });
    let program = Open::Known(Holder::Program);
    let newer = Open::Unknown(json!({"who": "pool"}));
    let cards = [
        of(steward(), Some(ada()), held(grace())),
        of(reporter(), Some(ada()), held(ada())),
        of(reporter(), None, program),
        of(reporter(), None, newer),
    ];
    let everyone = Open::Known(Addressee::Everyone);
    let addressees = [
        Open::Known(Addressee::Reporter),
        Open::Known(Addressee::Engineer),
        everyone.clone(),
        Open::Known(Addressee::DuplicateReporters),
        Open::Unknown(json!("watchers")),
    ];

    let met = cards.each_ref().map(|card| {
        addressees
            .each_ref()
            .map(|to| waits_for(card, &ask(to.clone(), None)))
    });
    let answered = Settling::Answered {
        option: None,
        words: Some("It does.".to_owned()),
    };
    let withdrawn = Settling::Withdrawn {
        reason: "The schema answers it.".to_owned(),
    };
    let settled = [answered, withdrawn].map(|how| {
        let settled = Settled {
            by: reporter(),
            at: now(),
            how,
        };
        waits_for(&cards[0], &ask(everyone.clone(), Some(settled)))
    });

    let own = BTreeSet::from([reporter()]);
    let hers = BTreeSet::from([ada()]);
    let none = BTreeSet::new;
    let every = BTreeSet::from([ada(), grace(), reporter(), steward()]);
    let both = BTreeSet::from([ada(), reporter()]);
    assert_eq!(
        met,
        [
            [own.clone(), hers.clone(), every, none(), none()],
            [own.clone(), hers, both, none(), none()],
            [own.clone(), none(), own.clone(), none(), none()],
            [own.clone(), none(), own, none(), none()],
        ]
    );
    assert_eq!(settled, [none(), none()]);
    for (card, met) in cards.iter().zip(met) {
        assert!(card.addresses(&everyone, bystander()));
        for (to, whom) in addressees.iter().zip(met) {
            assert!(
                whom.iter().all(|actor| card.addresses(to, *actor)),
                "{to:?} {whom:?}"
            );
        }
    }
}

/// Each ask of a card that is not settled is told by the line that put it, in the order of the lines, with whom it waits for once every line of the card is folded; and one that is settled is told no more.
///
/// Scenario: the line 12 creates the reporter's bug. The lines 14, 15, 17 and 18 put the asks 73, for the engineer, 72, for everyone, 71, for the engineer, and 70, for the reporter; between them, the line 16 gives the card to ada as its engineer; then the line 21 answers the ask 71, the line 22 withdraws the ask 70, and the line 23 has grace take the card. Which asks wait is read of the lines to 14, of those to 18, and of them all.
///
/// Expected behavior:
/// - of the lines to 14: the ask of the line 14, which waits for nobody, since the card has no engineer yet;
/// - of those to 18: those of the lines 14 and 17, each for ada, that of the line 15, for ada and the reporter, and that of the line 18, for the reporter, in the order of the lines;
/// - of them all: that of the line 14, for ada, and that of the line 15, for ada, grace and the reporter, and no other.
#[test]
fn the_asks_that_wait_on_a_card_are_told_by_the_lines_that_put_them() {
    let creation = bug().1.remove(0).event;
    let by_reporter = person(reporter(), PersonRole::Reporter);
    let graces = person(grace(), PersonRole::Engineer);
    let puts = |n, to| Event::AskPut(put(n, Open::Known(to)));
    let events = [
        (14, puts(73, Addressee::Engineer)),
        (15, puts(72, Addressee::Everyone)),
        (
            16,
            Event::CardAssigned(CardAssigned {
                engineer: ada(),
                how: Open::Known(Assignment::Person),
            }),
        ),
        (17, puts(71, Addressee::Engineer)),
        (18, puts(70, Addressee::Reporter)),
        (
            21,
            Event::AskAnswered(AskAnswered {
                ask: id(71),
                option: None,
                words: Some("It does.".to_owned()),
            }),
        ),
        (
            22,
            Event::AskWithdrawn(AskWithdrawn {
                ask: id(70),
                reason: "The schema answers it.".to_owned(),
            }),
        ),
    ];
    let mut lines = vec![entry(12, &by_reporter, now(), &creation)];
    lines.extend(events.map(|(seq, event)| entry(seq, &engineer(), now(), &event)));
    let taken = Event::CardTaken(CardTaken {
        from: Open::Known(Holder::Program),
    });
    lines.push(entry(23, &graces, now(), &taken));

    let met = [2, 6, 9].map(|read| {
        let read = &lines[..read];
        let (card, _) = listed(read).unwrap();
        waiting(&card, read)
    });

    let told = |line, whom: &[ActorId]| WaitingAsk {
        line: Seq::new(line).unwrap(),
        whom: whom.iter().copied().collect(),
    };
    assert_eq!(
        met,
        [
            vec![told(14, &[])],
            vec![
                told(14, &[ada()]),
                told(15, &[ada(), reporter()]),
                told(17, &[ada()]),
                told(18, &[reporter()]),
            ],
            vec![told(14, &[ada()]), told(15, &[ada(), grace(), reporter()]),],
        ]
    );
}
