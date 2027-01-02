// SPDX-License-Identifier: Apache-2.0
//! The kinds of an effect, each with its number, the act that a line says of it, where one says any, and whether the forge's rest holds it; and what a try makes of an effect: when it begins and ends, whether what comes back from it stands, when the effect is due again, after a try that was settled, one that nothing settled and one that could not begin, and what its card's log is told of one that keeps failing.

use firstorder_flow_domain::{
    EffectId, EffectKey, EffectKind, KeptEffect, Standing, TOLD_AFTER_SECONDS, TRY_SECONDS,
};
use wire::Open;
use wire::access::ConsentId;
use wire::board::CardId;
use wire::flow::{EffectFailed, OwedAct};

use crate::fixtures::at;

/// Returns the first card's read of its pulls, never tried and due at noon.
fn owed() -> KeptEffect {
    KeptEffect {
        id: EffectId::numbered(1),
        key: EffectKey::ReadPulls(CardId::numbered(1)),
        tries: 0,
        due: at(0),
        ends: None,
        failing_since: None,
    }
}

/// Each kind keeps its number, and a number that this program gave to none reads as no kind.
///
/// Scenario: the number of each kind; and the kind of each number from 0 to 3.
///
/// Expected behavior:
/// - the read of a card's pulls is 1, and the binding of an installation 2;
/// - 1 and 2 read as them, and 0 and 3 as none.
#[test]
fn a_kinds_number_is_its_own_for_good() {
    let numbers = EffectKind::ALL.map(EffectKind::number);
    let kinds = [0, 1, 2, 3].map(EffectKind::of);

    assert_eq!(numbers, [1, 2]);
    let (reading, binding) = (EffectKind::ReadPulls, EffectKind::BindInstallation);
    assert_eq!(kinds, [None, Some(reading), Some(binding), None]);
}

/// While the forge rests, the kinds that ask it in the program's own name wait, and the binding of an installation, which asks it in the name of the person who came back, does not.
///
/// Scenario: which kinds may be tried at 60 seconds past noon is asked where the forge does not rest, where its rest ends then, and where it ends a second later.
///
/// Expected behavior:
/// - with no rest, and once it ended, both kinds may be;
/// - while it rests, the binding alone.
#[test]
fn the_forges_rest_holds_the_reading_and_no_binding() {
    let now = at(60);

    let free = EffectKind::tried_at(now, None);
    let rested = EffectKind::tried_at(now, Some(at(60)));
    let resting = EffectKind::tried_at(now, Some(at(61)));

    assert_eq!(free, EffectKind::ALL);
    assert_eq!(rested, EffectKind::ALL);
    assert_eq!(resting, [EffectKind::BindInstallation]);
}

/// The published contract of the log's events, whose `OwedAct` names every act that a line can say of an effect: what the program's list of its kinds is held to.
const EVENTS: &str = include_str!("../../../../../../../contracts/events.json");

/// Returns the key of an effect of `kind`, and the act that a line says of it, as the contract names it, where a line says any: a kind that the program gains stops the build here until its own are said.
const fn of(kind: EffectKind) -> (EffectKey, Option<&'static str>) {
    match kind {
        EffectKind::ReadPulls => {
            let card = CardId::numbered(1);
            (EffectKey::ReadPulls(card), Some("read_pulls"))
        }
        EffectKind::BindInstallation => {
            let consent = ConsentId::numbered(1);
            (EffectKey::BindInstallation(consent), None)
        }
    }
}

/// Each act that a line can say of an effect, as the published contract lists them, is that of one kind of the program's own list: so no kind is left out of that list, and no two are said as one act.
///
/// Scenario: an effect of each kind of `EffectKind::ALL` has failed for an hour, and its line says what it does, where it owes one; then the acts that the contract of the log's events names are read.
///
/// Expected behavior:
/// - each kind that a card owes is said as its own act, whose word is the kind's own, and the binding of an installation, which no card owes, owes no line, and has the word `bind_installation`;
/// - the acts said are the contract's, each said once. So a kind that is left out of the program's list leaves its act unsaid, and one that is said as another is has that act said twice.
#[test]
fn each_act_that_a_line_can_say_is_that_of_one_kind() {
    let mut said = Vec::new();
    for kind in EffectKind::ALL {
        let (key, act) = of(kind);
        let failing = KeptEffect {
            key,
            failing_since: Some(at(0)),
            ..owed()
        };
        let line = failing.told(at(3_600));
        let written = line.map(|line| serde_json::to_value(line.effect).unwrap());
        let written = written.map(|effect| effect.as_str().unwrap().to_owned());
        assert_eq!(written.as_deref(), act, "{kind:?}");
        assert_eq!(kind.word(), act.unwrap_or("bind_installation"));
        said.extend(written);
    }
    said.sort_unstable();
    let contract: serde_json::Value = serde_json::from_str(EVENTS).unwrap();
    let mut known: Vec<&String> = contract["$defs"]["OwedAct"]["x-known-values"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    known.sort_unstable();

    assert_eq!(said.iter().collect::<Vec<_>>(), known);
}

/// A try begins once the effect is due, and the next only once the one before was settled or its time has gone; a try whose time went by failed at its end, and the effect waits after it as after any failure.
///
/// Scenario: an effect due at noon is tried a second before noon, and at noon; what that left is tried a second before the least time after that try's end, and then.
///
/// Expected behavior:
/// - before noon it answers noon, and nothing begins;
/// - at noon its first try begins, and ends 3 minutes on; where nothing settles it, the effect is due 10 seconds after that end;
/// - before that time it answers that time; then its second try begins, and the effect fails since the first's end.
#[test]
fn a_try_begins_once_due_and_the_next_once_its_time_has_gone() {
    let first = KeptEffect {
        tries: 1,
        due: at(190),
        ends: Some(at(180)),
        ..owed()
    };

    assert_eq!(
        KeptEffect {
            due: at(1),
            ..owed()
        }
        .tried(at(0)),
        Err(at(1))
    );
    assert_eq!(owed().tried(at(0)), Ok(first));
    assert_eq!(first.tried(at(189)), Err(at(190)));
    assert_eq!(
        first.tried(at(190)),
        Ok(KeptEffect {
            tries: 2,
            due: at(560),
            ends: Some(at(370)),
            failing_since: Some(at(180)),
            ..owed()
        })
    );
    assert_eq!(TRY_SECONDS, 180);
}

/// Tries that nothing settles fail one after another, each at its end, and the effect waits after each for as long as they have been failing, no sooner than 10 seconds and no later than 15 minutes; so an effect whose every try is lost takes ever less of the engine.
///
/// Scenario: an effect due at noon is tried as it falls due, five times, and nothing settles a try; and an effect that has failed since a minute before is tried so at noon.
///
/// Expected behavior:
/// - the tries begin at 0, 190, 560, 1 300 and 2 380 seconds, each waiting after the end of the one before by 10 seconds, then 190, 560 and 900, and the effect fails since the first's end;
/// - the other effect waits 4 minutes after its try's end, and fails since when it did.
#[test]
fn a_try_that_nothing_settles_failed_at_its_end_and_the_distance_grows() {
    let mut effect = owed();
    let mut begun = Vec::new();
    for _ in 1..=5 {
        let begins = effect.next();
        effect = effect.tried(begins).unwrap();
        begun.push((begins, effect.ends));
    }
    let failing = KeptEffect {
        due: at(60),
        failing_since: Some(at(0)),
        ..owed()
    };

    let expected = [
        (0, 180),
        (190, 370),
        (560, 740),
        (1_300, 1_480),
        (2_380, 2_560),
    ];
    assert_eq!(
        begun,
        expected.map(|(begins, ends)| (at(begins), Some(at(ends))))
    );
    assert_eq!(effect.failing_since, Some(at(180)));
    assert_eq!(
        failing.tried(at(60)),
        Ok(KeptEffect {
            tries: 1,
            due: at(480),
            ends: Some(at(240)),
            ..failing
        })
    );
}

/// The failure to begin a try puts the effect off as a try's failure does, after as long as it has been failing, and changes nothing where a try runs or where the effect was put off meanwhile.
///
/// Scenario: an effect due at noon fails so at noon, at 10 seconds and at 100; one whose try nothing settled fails so 20 seconds after that try's end; and one whose try runs, one that is due later, and the first once more a second before it is due, fail so.
///
/// Expected behavior:
/// - the first fails since noon, and is due at 10 seconds, at 20 and at 200, with no try;
/// - the second fails since its try's end, 180 seconds, is due 20 seconds on, and keeps its try's number;
/// - nothing changes of the others.
#[test]
fn the_failure_to_begin_a_try_puts_the_effect_off_as_any_failure() {
    let put_off = |due| KeptEffect {
        due: at(due),
        failing_since: Some(at(0)),
        ..owed()
    };
    let tried = KeptEffect {
        tries: 1,
        due: at(190),
        ends: Some(at(180)),
        ..owed()
    };

    assert_eq!(owed().untried(at(0)), Some(put_off(10)));
    assert_eq!(put_off(10).untried(at(10)), Some(put_off(20)));
    assert_eq!(put_off(20).untried(at(100)), Some(put_off(200)));
    assert_eq!(
        tried.untried(at(200)),
        Some(KeptEffect {
            due: at(220),
            failing_since: Some(at(180)),
            ..tried
        })
    );
    assert_eq!(tried.untried(at(100)), None);
    assert_eq!(put_off(200).untried(at(199)), None);
}

/// What a try brings back stands while it is the row's last try and has not ended.
///
/// Scenario: an effect's first try, begun at noon, comes back a second before its end, at its end, once a second try began, once another settled it, once its row was removed, and once its card owes the effect anew under another id.
///
/// Expected behavior:
/// - it stands before its end, and is late at it;
/// - it is overtaken by each of the others, before its end or not.
#[test]
fn what_a_try_brings_stands_until_it_ends_or_is_overtaken() {
    let first = KeptEffect {
        tries: 1,
        ends: Some(at(180)),
        ..owed()
    };
    let second = KeptEffect { tries: 2, ..first };
    let settled = KeptEffect {
        ends: None,
        ..first
    };
    let anew = KeptEffect {
        id: EffectId::numbered(2),
        ..first
    };

    assert_eq!(first.standing(Some(&first), at(179)), Standing::Stands);
    assert_eq!(first.standing(Some(&first), at(180)), Standing::Late);
    for kept in [Some(second), Some(settled), Some(anew), None] {
        let standing = first.standing(kept.as_ref(), at(1));
        assert_eq!(standing, Standing::Overtaken, "{kept:?}");
    }
}

/// A try that did what it was to do leaves the effect due at the time given, and failing no more; one that failed leaves it due after as long as it has failed, never before the outside takes a question again.
///
/// Scenario: at 100 seconds past noon, the try of an effect that has failed since noon is settled as done, due at 900; and as failed, where the outside takes a question again at once, and at 260; and the try of one that never failed is settled as failed.
///
/// Expected behavior:
/// - done, it is due at 900, with no try and no failing since;
/// - failed, it is due 100 seconds on, at 200, and at 260 where the outside takes no question before; and it fails since noon still;
/// - failed for the first time, it is due 10 seconds on, and fails since then.
#[test]
fn a_settled_try_says_when_the_effect_is_due_again() {
    let tried = KeptEffect {
        tries: 3,
        ends: Some(at(200)),
        ..owed()
    };
    let failing = KeptEffect {
        failing_since: Some(at(0)),
        ..tried
    };
    let settled = |due, failing_since| KeptEffect {
        due: at(due),
        ends: None,
        failing_since,
        ..tried
    };

    let now = at(100);
    assert_eq!(failing.done(at(900)), settled(900, None));
    assert_eq!(failing.failed(now, now), settled(200, Some(at(0))));
    assert_eq!(failing.failed(now, at(260)), settled(260, Some(at(0))));
    assert_eq!(tried.failed(now, now), settled(110, Some(now)));
}

/// An effect is hurried only where it waits for its time alone.
///
/// Scenario: an effect due 15 minutes past noon is hurried at noon: as it waits, while a try of it runs, and since its last try failed; and one that is due at noon already.
///
/// Expected behavior:
/// - it is due at noon where it only waits;
/// - nothing changes of the others.
#[test]
fn only_an_effect_that_waits_for_its_time_is_hurried() {
    let waiting = KeptEffect {
        due: at(900),
        ..owed()
    };
    let tried = KeptEffect {
        ends: Some(at(180)),
        ..waiting
    };
    let failing = KeptEffect {
        failing_since: Some(at(0)),
        ..waiting
    };

    assert_eq!(waiting.hurried(at(0)), Some(owed()));
    assert_eq!(tried.hurried(at(0)), None);
    assert_eq!(failing.hurried(at(0)), None);
    assert_eq!(owed().hurried(at(0)), None);
}

/// A card's log is owed the line of an effect once the effect's tries have failed for an hour, the same line at each failure after it, and none once a try did what it was to do.
///
/// Scenario: a try of an effect that has failed since noon fails 59 minutes and 59 seconds past noon, an hour past it and two hours past it; and, two hours past noon, a try of it does what it was to do, and the first try of one that never failed fails.
///
/// Expected behavior:
/// - nothing is owed a second before the hour;
/// - at the hour, and at two, the line is owed that the reading of the card's pulls fails since noon;
/// - nothing is owed of the effect whose try was good, nor of the one that fails for the first time.
#[test]
fn an_effect_owes_its_cards_log_a_line_once_it_has_failed_for_an_hour() {
    let failing = KeptEffect {
        failing_since: Some(at(0)),
        ..owed()
    };
    let line = Some(EffectFailed {
        effect: Open::Known(OwedAct::ReadPulls),
        since: at(0),
    });
    let failed = |s| failing.failed(at(s), at(s)).told(at(s));

    assert_eq!(failed(3_599), None);
    assert_eq!(failed(3_600), line);
    assert_eq!(failed(7_200), line);
    assert_eq!(failing.done(at(8_100)).told(at(7_200)), None);
    assert_eq!(owed().failed(at(7_200), at(7_200)).told(at(7_200)), None);
    assert_eq!(TOLD_AFTER_SECONDS, 3_600);
}
