// SPDX-License-Identifier: Apache-2.0
//! Law 32, asked of the forge: what stands on a pull is read, whoever could wake the card's agent is asked about, and a question that fails is never nothing new, over a stand-in forge.

use firstorder_landing_application::testing::{Amiss, Scripted, found, pull};
use firstorder_landing_application::{Came, Landing, News, Told, WordKind, WordNumber};
use landing_domain::{Conflict, OnPull, Runs, Word, Wrote};
use wire::Time;
use wire::landing::{Account, BranchName, ForgeFailure, Login, PullState, RepositoryName};

/// Returns the time `minute` minutes after 9:00 of one day.
fn at(minute: u32) -> Time {
    let nine: Time = serde_json::from_value(serde_json::json!("2026-12-20T09:00:00Z")).unwrap();
    nine.plus_seconds(60 * minute)
}

/// Returns the login `login`.
fn login(login: &str) -> Login {
    login.parse().unwrap()
}

/// Returns the comment numbered `number`, which `by` wrote that many minutes after 9:00.
fn comment(number: u32, by: Account) -> Word {
    Word {
        number: WordNumber::numbered(number.into()),
        by: Some(by),
        at: at(number),
        wrote: Wrote::Comment,
    }
}

/// Returns what stands on a pull that conflicts with its base, with `words` and no run.
fn conflicting(words: Vec<Word>) -> OnPull {
    OnPull {
        latest: found(1, PullState::Open).latest,
        runs: Runs::All(Vec::new()),
        conflict: Conflict::Yes,
        words,
    }
}

/// Returns what landing over `forge` answers of what came on pull 1 since `told`, where the program is the bot `firstorder` and the policy does not say what the repository requires.
async fn came(forge: &Scripted, told: &Told) -> Result<Option<Came>, ForgeFailure> {
    Landing::new(forge.clone())
        .came(&pull(1), told, &login("firstorder"), None)
        .await
}

/// What came on a pull is judged by what stands on it and by who may write to its repository, of whom the forge is asked where a new word of theirs could wake the card's agent, each once a reading, and of nobody else.
///
/// Scenario: on pull 1, which conflicts, `ada`, who may write, wrote the comments 2 and 5, `mallory`, who may not, the comment 3, `lin`, who may write, the comment 1, and the program the comment 4. Landing is asked what came where the newest word read before was the comment 1, and asked again with what came told.
///
/// Expected behavior:
/// - the conflict, a comment of a writer, 5, and that others wrote came, and the newest word read is the comment 5;
/// - the forge was asked of `ada` and of `mallory`, once each;
/// - the second time nothing came, and the forge was asked of nobody more.
#[tokio::test]
async fn what_came_is_judged_by_who_may_write_and_only_who_could_wake_is_asked_about() {
    let person = |name: &str| Account::Person(login(name));
    let mut forge = Scripted::default();
    forge.script_on(
        pull(1),
        Ok(conflicting(vec![
            comment(1, person("lin")),
            comment(2, person("ada")),
            comment(3, person("mallory")),
            comment(4, Account::Bot(login("firstorder"))),
            comment(5, person("ada")),
        ])),
    );
    let repository = pull(1).repository;
    for writer in ["ada", "lin"] {
        forge.script_may_write(repository.clone(), login(writer), Ok(true));
    }
    let told = Told {
        seen: Some(at(1)),
        ..Told::default()
    };

    let first = came(&forge, &told).await.unwrap().unwrap();

    assert_eq!(
        first.news,
        [
            News::Conflict,
            News::Writer(WordKind::Comment, WordNumber::numbered(5)),
            News::Others
        ]
    );
    assert_eq!(first.seen, Some(at(5)));
    let asked = ["ada", "mallory"].map(|person| (repository.clone(), login(person)));
    assert_eq!(forge.people(), asked);
    let told = Told {
        conflict: Some(first.latest),
        seen: first.seen,
        ..Told::default()
    };
    assert_eq!(came(&forge, &told).await, Ok(None));
    assert_eq!(forge.people(), asked);
}

/// A question that fails is that failure (of the forge), and never that nothing came, whether it is of what stands on the pull or of who may write.
///
/// Scenario: for an answer that is late, short and cut off, and for a forge that refuses the program: the answer of what stands on pull 1 goes so; then that answer comes, with a comment of `ada`'s, and the one of whether `ada` may write goes so. Then landing is asked of a pull that the forge does not hold.
///
/// Expected behavior:
/// - late and cut off are a forge that did not answer, and short is an answer that the program cannot read; each is what landing answers, both times;
/// - a pull that the forge does not hold is missing.
#[tokio::test]
async fn an_answer_that_is_late_short_or_cut_off_is_a_failure_and_never_nothing_new() {
    for (failure, expected) in [
        (Amiss::Late.into(), ForgeFailure::Unreachable),
        (Amiss::Short.into(), ForgeFailure::Unreadable),
        (Amiss::CutOff.into(), ForgeFailure::Unreachable),
        (ForgeFailure::Refused, ForgeFailure::Refused),
    ] {
        let mut forge = Scripted::default();
        forge.script_on(pull(1), Err(failure.clone()));

        assert_eq!(
            came(&forge, &Told::default()).await,
            Err(expected.clone()),
            "what stands on it: {failure:?}"
        );
        let ada = comment(1, Account::Person(login("ada")));
        forge.script_on(pull(1), Ok(conflicting(vec![ada])));
        forge.script_may_write(pull(1).repository, login("ada"), Err(failure.clone()));
        assert_eq!(
            came(&forge, &Told::default()).await,
            Err(expected),
            "who may write: {failure:?}"
        );
    }
    assert_eq!(
        came(&Scripted::default(), &Told::default()).await,
        Err(ForgeFailure::Missing)
    );
}

/// The pulls of a branch are answered as the forge holds them, none where it holds none, and a question that fails is its failure.
///
/// Scenario: the forge holds a merged pull 1 and an open pull 2 from the branch `reminder`, and its answer for the branch `later` is cut off; landing is asked for both, and for the branch `never`.
///
/// Expected behavior:
/// - both pulls come from `reminder`, in the forge's order; `later` is unreachable; and `never` has none.
#[tokio::test]
async fn the_pulls_of_a_branch_are_answered_as_the_forge_holds_them() {
    let repository: RepositoryName = pull(1).repository;
    let branch = |name: &str| name.parse::<BranchName>().unwrap();
    let commit = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391".parse().unwrap();
    let pulls = vec![
        found(2, PullState::Open),
        found(1, PullState::Merged { commit }),
    ];
    let mut forge = Scripted::default();
    forge.script_branch(repository.clone(), branch("reminder"), Ok(pulls.clone()));
    forge.script_branch(
        repository.clone(),
        branch("later"),
        Err(Amiss::CutOff.into()),
    );
    let landing = Landing::new(forge);

    for (name, expected) in [
        ("reminder", Ok(pulls)),
        ("later", Err(ForgeFailure::Unreachable)),
        ("never", Ok(Vec::new())),
    ] {
        let answer = landing.of_branch(&repository, &branch(name)).await;

        assert_eq!(answer, expected, "{name}");
    }
}
