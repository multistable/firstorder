// SPDX-License-Identifier: Apache-2.0
//! Law 32: what came on a card's own pull since it was last told, and whether each news wakes the card's agent, rides, or is told to nobody.

use std::collections::BTreeSet;

use firstorder_landing_domain::{
    Came, Conflict, News, OnPull, Reviewed, Runs, Told, Word, WordKind, WordNumber, Wrote, came,
    unsure,
};
use serde_json::{Value, json};
use wire::Time;
use wire::landing::{Account, Commit, Login, StatusName};

use crate::fixtures::{COMMIT, PROGRAM, bot, person, read, status};

/// A later commit of the pull than [`COMMIT`].
const NEXT: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

/// A review that asks for changes, with nothing in a thread.
const CHANGES: Wrote = Wrote::Review {
    said: Reviewed::ChangesAsked,
    thread: None,
};

/// A review in words alone, with nothing in a thread.
const WORDS: Wrote = Wrote::Review {
    said: Reviewed::Words,
    thread: None,
};

/// Returns the commit `id`.
fn commit(id: &str) -> Commit {
    id.parse().unwrap()
}

/// Returns the login `login`.
fn login(login: &str) -> Login {
    login.parse().unwrap()
}

/// Returns the time `minute` minutes after 9:00 of one day.
fn at(minute: u32) -> Time {
    let nine: Time = read(json!("2026-12-20T09:00:00Z"));
    nine.plus_seconds(60 * minute)
}

/// Returns the word numbered `number`, `wrote`, which `by` gave at the minute `minute`.
fn word(number: u64, by: Account, minute: u32, wrote: Wrote) -> Word {
    Word {
        number: WordNumber::numbered(number),
        by: Some(by),
        at: at(minute),
        wrote,
    }
}

/// Returns an open pull at [`COMMIT`] on which `words` stand, with no run and no conflict.
fn with(words: Vec<Word>) -> OnPull {
    OnPull {
        latest: commit(COMMIT),
        runs: Runs::All(Vec::new()),
        conflict: Conflict::No,
        words,
    }
}

/// Returns an open pull at `latest` on which the runs `runs` stand, each written as the forge's reader writes it, and nothing else.
fn running(latest: &str, runs: &Value) -> OnPull {
    OnPull {
        latest: commit(latest),
        runs: Runs::All(read(runs.clone())),
        ..with(Vec::new())
    }
}

/// Returns what came on the pull of `on` since `told`, where `ada` may write to its repository and nobody else may, and the policy does not say what the repository requires.
fn since(on: &OnPull, told: &Told) -> Option<Came> {
    came(
        on,
        told,
        &BTreeSet::from([login("ada")]),
        &login(PROGRAM),
        None,
    )
}

/// Returns the news that came on the pull of `on`, of which nothing was told, as [`since`] does.
fn news(on: &OnPull) -> Vec<News> {
    since(on, &Told::default()).map_or(Vec::new(), |came| came.news)
}

/// Returns the news of the kind `kind` whose newest word is numbered `number`.
const fn writer(kind: WordKind, number: u64) -> News {
    News::Writer(kind, WordNumber::numbered(number))
}

/// A commit is red once each status that counts has ended and one of them failed: those that the repository requires, where the policy says which, and else each that has reported.
///
/// Scenario: the runs of a pull's latest commit are judged, where the policy does not say what the repository requires, where it says `build`, and where it says that it requires none: nothing reported; `build` passed; `build` failed; `build` failed and `lint` pending; `build` failed and `lint` in a state that the program does not know; `build` failed and `lint` passed; `lint` failed and `build` pending; `lint` failed and `build` passed; `lint` failed alone; `build` failed at 9:00 and passed at 9:05; `build` passed at 9:00 and failed at 9:05; `build` cancelled; `build` skipped. Then a commit with more runs than are read.
///
/// Expected behavior:
/// - where the policy does not say, a run that is pending or not known keeps the commit from being red, whatever failed beside it; and with each ended, one that failed or was cancelled makes it red, the latest run of a name deciding;
/// - where `build` is required, `build` alone decides, whether `lint` failed or still runs; and while `build` has not reported, nothing is red;
/// - where none is required, and where the runs were too many to read, nothing is red.
#[test]
fn a_commit_is_red_once_each_status_that_counts_has_ended_and_one_failed() {
    let run = |name: &str, state: &str| json!({"name": name, "state": state});
    let timed =
        |state: &str, minute: u32| json!({"name": "build", "state": state, "at": at(minute)});
    let table = [
        ("nothing", json!([]), false, false),
        ("passed", json!([run("build", "passed")]), false, false),
        ("failed", json!([run("build", "failed")]), true, true),
        (
            "failed, and one runs",
            json!([run("build", "failed"), run("lint", "pending")]),
            false,
            true,
        ),
        (
            "failed, and one is not known",
            json!([run("build", "failed"), run("lint", "stale")]),
            false,
            true,
        ),
        (
            "failed, and one passed",
            json!([run("build", "failed"), run("lint", "passed")]),
            true,
            true,
        ),
        (
            "another failed, and it runs",
            json!([run("lint", "failed"), run("build", "pending")]),
            false,
            false,
        ),
        (
            "another failed, and it passed",
            json!([run("lint", "failed"), run("build", "passed")]),
            true,
            false,
        ),
        (
            "another failed alone",
            json!([run("lint", "failed")]),
            true,
            false,
        ),
        (
            "failed, and then passed",
            json!([timed("failed", 0), timed("passed", 5)]),
            false,
            false,
        ),
        (
            "passed, and then failed",
            json!([timed("passed", 0), timed("failed", 5)]),
            true,
            true,
        ),
        ("cancelled", json!([run("build", "cancelled")]), true, true),
        ("skipped", json!([run("build", "skipped")]), false, false),
    ];
    let red = |on: &OnPull, required: Option<&[StatusName]>| {
        let told = Told::default();
        let came = came(on, &told, &BTreeSet::new(), &login(PROGRAM), required);
        came.is_some_and(|came| came.news == [News::Red])
    };
    let build = [status("build")];

    for (case, runs, by_each, by_build) in table {
        let on = running(COMMIT, &runs);

        assert_eq!(
            red(&on, None),
            by_each,
            "{case}, and nobody says what counts"
        );
        assert_eq!(red(&on, Some(&build)), by_build, "{case}, and build counts");
        assert!(!red(&on, Some(&[])), "{case}, and none counts");
    }
    let many = OnPull {
        runs: Runs::TooMany,
        ..with(Vec::new())
    };
    assert!(!red(&many, None) && !red(&many, Some(&build)));
}

/// A commit that is the last one told as red, or as in conflict, says it no more, one that the pull comes back to after another was told says it again, and a conflict that the forge has not worked out is none.
///
/// Scenario: a pull whose `build` failed and that conflicts is judged at one commit, of which nothing was told; of which red was told; of which the conflict was told; of which both were, and again with other runs failed since; at the next commit, where both were told of the one before; and back at the first commit, where both were told of the next. Then a pull that conflicts, one that does not, and one of which the forge has not worked that out, none with a run.
///
/// Expected behavior:
/// - both are told first, then the one that was not told, and then nothing at the same commit;
/// - at the next commit both are told again, each news with that commit, and so are they back at the first;
/// - red wakes the card's agent, and a conflict rides;
/// - of the last three, the first alone is news.
#[test]
fn a_red_commit_and_a_conflict_are_each_told_once_a_commit() {
    let failed = json!([{"name": "build", "state": "failed"}]);
    let conflicting = |latest: &str, runs: &Value| OnPull {
        conflict: Conflict::Yes,
        ..running(latest, runs)
    };
    let told = |red: Option<&str>, conflict: Option<&str>| Told {
        red: red.map(commit),
        conflict: conflict.map(commit),
        seen: None,
    };
    let on = conflicting(COMMIT, &failed);
    let more = json!([{"name": "build", "state": "failed"}, {"name": "lint", "state": "failed"}]);
    let both = told(Some(COMMIT), Some(COMMIT));

    for (case, on, told, expected) in [
        (
            "nothing",
            &on,
            told(None, None),
            vec![News::Red, News::Conflict],
        ),
        ("red", &on, told(Some(COMMIT), None), vec![News::Conflict]),
        ("conflict", &on, told(None, Some(COMMIT)), vec![News::Red]),
        ("both", &on, both.clone(), vec![]),
        (
            "both, and more failed",
            &conflicting(COMMIT, &more),
            both.clone(),
            vec![],
        ),
        (
            "both, a commit before",
            &conflicting(NEXT, &failed),
            both,
            vec![News::Red, News::Conflict],
        ),
        (
            "both, a commit after",
            &on,
            told(Some(NEXT), Some(NEXT)),
            vec![News::Red, News::Conflict],
        ),
    ] {
        let came = since(on, &told).map(|came| (came.latest, came.news));

        let expected = (!expected.is_empty()).then(|| (on.latest.clone(), expected));
        assert_eq!(came, expected, "told {case}");
    }
    assert!(News::Red.wakes());
    assert!(!News::Conflict.wakes());
    for (conflict, expected) in [
        (Conflict::Yes, vec![News::Conflict]),
        (Conflict::No, vec![]),
        (Conflict::NotKnown, vec![]),
    ] {
        let on = OnPull {
            conflict,
            ..with(Vec::new())
        };
        assert_eq!(news(&on), expected, "{conflict:?}");
    }
}

/// What a word says decides what it is, and who gave it decides whether it wakes the card's agent, rides or is told to nobody.
///
/// Scenario: each sort of word stands alone on a pull, of which nothing was told: a comment; and a review that approves, one that asks for changes, one in words alone and one that was taken back, each with nothing in a thread and with a comment there numbered 70. Each is given by the program's own account; by `ada`, who may write; by `mallory`, a person who may not; by another bot, whose login is `ada` too; by a person whose login is the program's; and by an account that the forge does not name.
///
/// Expected behavior:
/// - of the program's own account, none is news;
/// - of `ada`, a comment, a request for changes and a review in words alone are each news of their kind, by their own number; a review that holds a comment in a thread is words in a thread, by the comment's number, unless it asks for changes; and an approval, and a review taken back, with nothing there are no news;
/// - of the others, each that would be news of `ada`'s is that others wrote, and no other is;
/// - every news of `ada`'s wakes the card's agent, and that others wrote wakes nobody.
#[test]
fn who_gave_a_word_decides_whether_it_wakes_rides_or_is_told_to_nobody() {
    let review = |said: Reviewed, thread: Option<u64>| Wrote::Review {
        said,
        thread: thread.map(WordNumber::numbered),
    };
    let sorts = [
        (Wrote::Comment, Some(writer(WordKind::Comment, 7))),
        (review(Reviewed::Approved, None), None),
        (
            review(Reviewed::Approved, Some(70)),
            Some(writer(WordKind::Thread, 70)),
        ),
        (
            review(Reviewed::ChangesAsked, None),
            Some(writer(WordKind::ChangesAsked, 7)),
        ),
        (
            review(Reviewed::ChangesAsked, Some(70)),
            Some(writer(WordKind::ChangesAsked, 7)),
        ),
        (
            review(Reviewed::Words, None),
            Some(writer(WordKind::Review, 7)),
        ),
        (
            review(Reviewed::Words, Some(70)),
            Some(writer(WordKind::Thread, 70)),
        ),
        (review(Reviewed::TakenBack, None), None),
        (
            review(Reviewed::TakenBack, Some(70)),
            Some(writer(WordKind::Thread, 70)),
        ),
    ];

    for (wrote, expected) in sorts {
        let by = |account: Option<Account>| {
            news(&with(vec![Word {
                by: account,
                ..word(7, bot(PROGRAM), 0, wrote)
            }]))
        };
        let others: Vec<News> = expected.iter().map(|_| News::Others).collect();

        assert_eq!(by(Some(bot(PROGRAM))), [], "the program's {wrote:?}");
        assert_eq!(
            by(Some(person("ada"))),
            expected.into_iter().collect::<Vec<_>>(),
            "ada's {wrote:?}"
        );
        for (who, account) in [
            ("mallory's", Some(person("mallory"))),
            ("another bot's", Some(bot("ada"))),
            ("a person's of the program's login", Some(person(PROGRAM))),
            ("nobody's", None),
        ] {
            assert_eq!(by(account), others, "{who} {wrote:?}");
        }
        assert!(expected.is_none_or(News::wakes), "{wrote:?}");
    }
    assert!(!News::Others.wakes());
}

/// A word is new where it was given after the newest that was read before, whatever its number, and each kind is told once, by its newest.
///
/// Scenario: a pull on which, by 9:10, `ada` asked for changes in the review 20 at 9:04 and in the review 18 at 9:06, which she began first and submitted last; wrote the comments 31 at 9:05 and 30 at 9:02; and a stranger wrote two comments, at 9:07 and at 9:08. It is judged where nothing was told, and where the newest word read before was given at 9:05, at 9:06, at 9:07 and at 9:08.
///
/// Expected behavior:
/// - where nothing was told, the request for changes 18 and the comment 31 are news, and that others wrote, once; and the newest word read is 9:08's;
/// - after 9:05, the request 18 is news and the comment 31, of that same time, is not; after 9:06, and after 9:07, that others wrote alone is;
/// - after 9:08 nothing came.
#[test]
fn a_word_is_new_where_it_was_given_after_the_newest_that_was_read() {
    let on = with(vec![
        word(18, person("ada"), 6, CHANGES),
        word(20, person("ada"), 4, CHANGES),
        word(30, person("ada"), 2, Wrote::Comment),
        word(31, person("ada"), 5, Wrote::Comment),
        word(32, person("mallory"), 7, Wrote::Comment),
        word(33, person("mallory"), 8, Wrote::Comment),
    ]);
    let asked = writer(WordKind::ChangesAsked, 18);

    for (seen, expected) in [
        (
            None,
            vec![asked, writer(WordKind::Comment, 31), News::Others],
        ),
        (Some(5), vec![asked, News::Others]),
        (Some(6), vec![News::Others]),
        (Some(7), vec![News::Others]),
        (Some(8), vec![]),
    ] {
        let told = Told {
            seen: seen.map(at),
            ..Told::default()
        };
        let came = since(&on, &told).map(|came| (came.news, came.seen));

        let expected = (!expected.is_empty()).then(|| (expected, Some(at(8))));
        assert_eq!(came, expected, "after {seen:?}");
    }
}

/// A pull on which nothing changed since it was told says nothing, and nor does one on which the program alone wrote.
///
/// Scenario: a pull that is red and in conflict, with a review of `ada`'s, a stranger's comment and an approval after them, is judged; then judged again, where what came the first time was told; then once more with a later comment of the program's own; and then with the comments that were the newest gone, as the forge lets whoever wrote one remove it, where a run of the same commit ended since.
///
/// Expected behavior:
/// - the first time each is news, and the newest word read is the approval;
/// - after it, nothing came, each time.
#[test]
fn a_pull_that_did_not_change_since_it_was_told_says_nothing() {
    let approval = Wrote::Review {
        said: Reviewed::Approved,
        thread: None,
    };
    let words = vec![
        word(18, person("ada"), 1, WORDS),
        word(30, person("mallory"), 2, Wrote::Comment),
        word(19, person("ada"), 3, approval),
    ];
    let on = OnPull {
        conflict: Conflict::Yes,
        words: words.clone(),
        ..running(COMMIT, &json!([{"name": "build", "state": "failed"}]))
    };

    let first = since(&on, &Told::default()).unwrap();

    assert_eq!(
        first,
        Came {
            latest: commit(COMMIT),
            news: vec![
                News::Red,
                News::Conflict,
                writer(WordKind::Review, 18),
                News::Others
            ],
            seen: Some(at(3)),
        }
    );
    let told = Told {
        red: Some(first.latest.clone()),
        conflict: Some(first.latest),
        seen: first.seen,
    };
    assert_eq!(since(&on, &told), None);
    let mut ours = words.clone();
    ours.push(word(31, bot(PROGRAM), 4, Wrote::Comment));
    assert_eq!(
        since(
            &OnPull {
                words: ours,
                ..on.clone()
            },
            &told
        ),
        None
    );
    let fewer = OnPull {
        words: words[..1].to_vec(),
        ..running(
            COMMIT,
            &json!([{"name": "build", "state": "failed"}, {"name": "lint", "state": "passed"}]),
        )
    };
    assert_eq!(since(&fewer, &told), None);
}

/// The forge is asked only of people whose words are new and would wake the card's agent, each once; and a person of whom it did not say that they may write wakes nobody.
///
/// Scenario: on a pull, `ada` gave a comment and a review in words, `grace` an approval, `mallory` a comment that was read before, `lin` a comment, the program and another bot a comment each, and an account that the forge does not name another. The people to ask of are taken, and the pull is judged with nobody said to be a writer.
///
/// Expected behavior:
/// - the people to ask of are `ada` and `lin`;
/// - with no writer, that others wrote is the one news.
#[test]
fn the_forge_is_asked_only_of_people_whose_new_words_could_wake() {
    let approval = Wrote::Review {
        said: Reviewed::Approved,
        thread: None,
    };
    let on = with(vec![
        word(1, person("mallory"), 1, Wrote::Comment),
        word(2, person("lin"), 2, Wrote::Comment),
        word(3, person("ada"), 2, Wrote::Comment),
        word(4, person("ada"), 3, WORDS),
        word(5, person("grace"), 3, approval),
        word(6, bot(PROGRAM), 3, Wrote::Comment),
        word(7, bot("reviewer"), 3, Wrote::Comment),
        Word {
            by: None,
            ..word(8, bot(PROGRAM), 3, Wrote::Comment)
        },
    ]);
    let told = Told {
        seen: Some(at(1)),
        ..Told::default()
    };
    let program = login(PROGRAM);

    let asked = unsure(&on, &told, &program);

    assert_eq!(asked, BTreeSet::from([&login("ada"), &login("lin")]));
    let came = came(&on, &told, &BTreeSet::new(), &program, None);
    assert_eq!(came.map(|came| came.news), Some(vec![News::Others]));
}
