// SPDX-License-Identifier: Apache-2.0
//! A consent that ends with nothing bound: by what the forge answers, for want of the member's right, before the forge is asked and after, by a code that may have been sent already or that is worth nothing any more, and by its age alone; and one that waits, to be asked of again. Each ends with its outcome and no code, and owes nothing.

use access_application::ConsentOutcome;
use flow_application::{EffectKey, Failed};
use landing_application::Unowned;

use super::super::organisations::Outside;
use super::super::stalled::Stop;
use super::super::{Both, at};
use super::{Stands, exchanging, theirs};

/// Keeps as the next policy of each organisation one that does not read.
const UNREAD: &str = "INSERT INTO policies (org, number, files)
    SELECT org, max(number) + 1, '{}' FROM policies GROUP BY org";

/// Each answer of the forge but that the installation is the person's ends the consent by its own outcome; and a code that the forge did not take is asked of again, where its code may still be good by then, and else the consent ends as lost.
///
/// Scenario: ten members each bring back at 5 s a consent of an installation of their own, and the engine beats twice at 10 s, since it asks eight at once at the most, over a forge that gives each code another answer: that the account is not the person's; that the installation is not among theirs; that the code is worth nothing; that the members are not to be read; that the person's email address is not shown to be theirs; that the app's settings are not taken; that the forge cannot be reached; that it takes no question before 60 s, or before 606 s, past the ten minutes for which the engine sends a code; and that it failed once it had taken the code.
///
/// Expected behavior:
/// - the first two consents end as not theirs, which says no more of an installation that is not listed, the third as lost, and the fourth and the fifth each by its own outcome, all at 10 s;
/// - the sixth and the seventh wait, and may be asked of again at 20 s, and the eighth at 60 s;
/// - the last two end as lost at 10 s;
/// - none of the installations is anybody's, and no line says that one is bound.
#[tokio::test]
async fn each_answer_of_the_forge_ends_the_consent_or_has_it_wait() {
    let both = Both::create().await;
    let limited = |until| Unowned::Failed(Failed::Limited { until: at(until) });
    let answers = [
        (
            Unowned::NotTheirs,
            Stands::ended(ConsentOutcome::NotTheirs, 10),
        ),
        (
            Unowned::NotListed,
            Stands::ended(ConsentOutcome::NotTheirs, 10),
        ),
        (Unowned::Lost, Stands::ended(ConsentOutcome::Lost, 10)),
        (
            Unowned::MembersUnread,
            Stands::ended(ConsentOutcome::MembersUnread, 10),
        ),
        (
            Unowned::Unverified,
            Stands::ended(ConsentOutcome::Unverified, 10),
        ),
        (Unowned::Misconfigured, Stands::waits(20)),
        (Unowned::Failed(Failed::Unreachable), Stands::waits(20)),
        (limited(60), Stands::waits(60)),
        (limited(606), Stands::ended(ConsentOutcome::Lost, 10)),
        (
            Unowned::Spent(Failed::Unreadable),
            Stands::ended(ConsentOutcome::Lost, 10),
        ),
    ];
    let each = || (1_u8..).zip(&answers);
    let outside = exchanging(each().map(|(n, (answer, _))| (n, vec![Err(*answer)])));
    let mut brought = Vec::new();
    for (n, _) in each() {
        both.admits(n).await;
        brought.push(both.brings(5, n, n.into()).await);
    }

    both.works_over(None, &[10, 10], &outside).await;
    let mut left = Vec::new();
    for ((n, (answer, expected)), consent) in each().zip(brought) {
        let stands = both.stands(consent, n.into()).await;
        left.push((answer, stands, expected));
    }
    both.remove().await;

    assert_eq!(outside.asked(), 10);
    for (answer, stands, expected) in left {
        assert_eq!(stands, *expected, "{answer:?}");
    }
}

/// A consent whose member has lost the right to manage the installations by the time that the engine would ask the forge ends for want of it, and its code is never sent.
///
/// Scenario: a member brings back a consent at 5 s, and loses the right at 6 s. The engine beats at 10 s, over a forge that says that the installation is the person's.
///
/// Expected behavior:
/// - the consent ends at 10 s for want of the right, and the installation is nobody's;
/// - the forge is never asked.
#[tokio::test]
async fn a_right_lost_before_the_exchange_spends_no_code() {
    let both = Both::create().await;
    both.admits(1).await;
    let outside = exchanging([(1, vec![Ok(theirs())])]);

    let consent = both.brings(5, 1, 42).await;
    both.revoked(6, 1).await;
    both.works_over(None, &[10], &outside).await;
    let stands = both.stands(consent, 42).await;
    both.remove().await;

    assert_eq!(stands, Stands::ended(ConsentOutcome::NoRight, 10));
    assert_eq!(outside.asked(), 0);
}

/// A member's right is asked again once the forge has answered, in the unit that would bind: a consent whose member lost it meanwhile ends for want of it, and binds nothing.
///
/// Scenario: a member brings back a consent at 5 s. The engine begins at 10 s to ask the forge, which answers that the installation is the person's, and freezes before it reads anything more; the member loses the right at 11 s; then the engine wakes, and its beat ends.
///
/// Expected behavior:
/// - the forge had been asked before the right was lost, once;
/// - the consent ends for want of the right, the installation is nobody's, and no line says that it is bound.
#[tokio::test]
async fn a_right_lost_as_the_forge_was_asked_binds_nothing() {
    let both = Both::create().await;
    both.admits(1).await;
    let consent = both.brings(5, 1, 42).await;
    let outside = exchanging([(1, vec![Ok(theirs())])]);

    let answered = Stop::Since("keep_effect", 2);
    let meanwhile = async {
        both.revoked(11, 1).await;
        outside.asked()
    };
    let asked = both
        .frozen_over(10, None, answered, &outside, meanwhile)
        .await;
    let stands = both.stands(consent, 42).await;
    both.remove().await;

    assert_eq!((asked, outside.asked()), (1, 1));
    assert_eq!(stands, Stands::ended(ConsentOutcome::NoRight, 10));
}

/// A consent whose code was sent by an engine that died before it kept the answer ends as lost, and the code is not sent again: a code is good once, and what the first asking gave is known to nobody.
///
/// Scenario: a member brings back a consent at 5 s. An engine performs its binding at 10 s, and dies once the forge has answered that the installation is the person's; another beats at 199 s, a second before the next try may begin, and a third at 250 s.
///
/// Expected behavior:
/// - after the second engine's beat the consent waits still, and after the third's it has ended as lost;
/// - the forge was asked once, by the engine that died;
/// - the installation is nobody's.
#[tokio::test]
async fn a_code_spent_before_an_engine_died_ends_the_consent_as_lost() {
    let both = Both::create().await;
    both.admits(1).await;
    let consent = both.brings(5, 1, 42).await;
    let outside = exchanging([(1, vec![Ok(theirs()); 2])]);

    let (key, answered) = (
        EffectKey::BindInstallation(consent),
        Stop::Since("keep_effect", 2),
    );
    both.killed_over(10, key, answered, &outside).await;
    both.works_over(None, &[199], &outside).await;
    let waits = both.stands(consent, 42).await;
    both.works_over(None, &[250], &outside).await;
    let stands = both.stands(consent, 42).await;
    both.remove().await;

    assert_eq!(waits, Stands::waits(200));
    assert_eq!(stands, Stands::ended(ConsentOutcome::Lost, 250));
    assert_eq!(outside.asked(), 1);
}

/// A consent that the engine cannot ask the forge about waits, and is asked of again, until its code would be worth nothing, whether the program was told nothing of its app or the forge fails each time; then it ends as lost, though nobody comes back.
///
/// Scenario: for an engine with no exchange, and for one whose forge cannot be reached, a member brings back a consent at 5 s, whose code is worth nothing from 605 s on. The engine beats at 10 s, and then each time that the consent may be asked of again and its lease has run out: at 60 s, 110 s, 210 s and 410 s.
///
/// Expected behavior:
/// - after the beat at 210 s, the consent waits, and may be asked of again at 410 s;
/// - at 410 s it ends as lost, since the next time would be 810 s;
/// - the forge that cannot be reached was asked five times.
#[tokio::test]
async fn a_consent_that_cannot_be_asked_of_ends_as_lost_by_when_its_code_is_worth_nothing() {
    let unreachable = Err(Unowned::Failed(Failed::Unreachable));
    let failing = exchanging([(1, vec![unreachable; 8])]);
    let ends = async |outside: Outside, askings: usize| {
        let both = Both::create().await;
        both.admits(1).await;
        let consent = both.brings(5, 1, 42).await;

        both.works_over(None, &[10, 60, 110, 210], &outside).await;
        let waits = both.stands(consent, 42).await;
        both.works_over(None, &[410], &outside).await;
        let stands = both.stands(consent, 42).await;
        both.remove().await;

        assert_eq!(waits, Stands::waits(410));
        assert_eq!(stands, Stands::ended(ConsentOutcome::Lost, 410));
        assert_eq!(outside.asked(), askings);
    };

    let (untold, unreached) = (ends(Outside::default(), 0), ends(failing, 5));
    tokio::join!(Box::pin(untold), Box::pin(unreached));
}

/// A consent that waits for a program that was told nothing of its app is bound once it is run with the app, while the code is still good.
///
/// Scenario: a member brings back a consent at 5 s, and an engine with no exchange beats at 10 s and at 60 s. Another, whose forge says that the installation is the person's, beats at 110 s.
///
/// Expected behavior:
/// - after the first engine's beats, the consent waits, and may be asked of again at 110 s;
/// - at 110 s the consent ends as bound.
#[tokio::test]
async fn a_consent_waits_for_a_program_that_is_told_of_its_app() {
    let both = Both::create().await;
    both.admits(1).await;
    let consent = both.brings(5, 1, 42).await;
    let outside = exchanging([(1, vec![Ok(theirs())])]);

    both.works_over(None, &[10, 60], Outside::default()).await;
    let waits = both.stands(consent, 42).await;
    both.works_over(None, &[110], &outside).await;
    let stands = both.stands(consent, 42).await;
    let bound = Stands::bound(&both.organisation, 110);
    both.remove().await;

    assert_eq!(waits, Stands::waits(110));
    assert_eq!(stands, bound);
}

/// A consent that was kept an hour ago ends as lost by the clock alone, though the policy in force does not read, so that nobody could be judged: its code is not kept for as long as the policy stays so.
///
/// Scenario: two members each bring back a consent, at 5 s and at 6 s, and then a policy is kept that does not read. The engine beats at 3 605 s and at 3 655 s, over a forge that says of each that the installation is the person's.
///
/// Expected behavior:
/// - at 3 605 s the first consent ends as lost, and the second, which is a second younger, waits, and may be tried again at 3 615 s;
/// - at 3 655 s the second ends as lost too;
/// - the forge is never asked.
#[tokio::test]
async fn a_consent_an_hour_old_ends_though_no_policy_reads() {
    let both = Both::create().await;
    let outside = exchanging([1, 2].map(|n| (n, vec![Ok(theirs())])));
    both.admits(1).await;
    both.admits(2).await;
    let first = both.brings(5, 1, 41).await;
    let second = both.brings(6, 2, 42).await;
    both.empty.kept(UNREAD).await.unwrap();

    both.works_over(None, &[3_605], &outside).await;
    let an_hour = [both.stands(first, 41).await, both.stands(second, 42).await];
    both.works_over(None, &[3_655], &outside).await;
    let after = both.stands(second, 42).await;
    both.remove().await;

    let lost = |seconds| Stands::ended(ConsentOutcome::Lost, seconds);
    assert_eq!(an_hour, [lost(3_605), Stands::waits(3_615)]);
    assert_eq!(after, lost(3_655));
    assert_eq!(outside.asked(), 0);
}
