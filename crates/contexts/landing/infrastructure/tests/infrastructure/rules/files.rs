// SPDX-License-Identifier: Apache-2.0
//! The files that say what guards a repository: its workflows and its owners file, and what each is where GitHub does not show it.

use landing_domain::guards::{OwnersAsked, OwnersFile, PullRule, RuleAsks};
use landing_domain::workflows::{WorkflowRead, Workflows};
use serde_json::{Value, json};
use wire::landing::FilePath;

use crate::stand_in::answer;

use super::{
    Answers, BUILD, OWNERS, WORKFLOWS, asked, build, guarded, of_one, raw, read, refusal, well,
    with,
};

/// Returns the path that `text` writes.
fn path(text: &str) -> FilePath {
    text.parse().unwrap()
}

/// Returns an entry of a folder: a file named `name`.
fn file(name: &str) -> Value {
    json!({"name": name, "type": "file"})
}

/// Returns what GitHub answers of the repository where it gives each of `places` of an owners file, and no other.
fn owned(places: &[(&'static str, &str)]) -> Answers {
    let mut answers = guarded();
    answers.remove(OWNERS).unwrap();
    for (place, text) in places {
        answers.insert(place, raw(text));
    }
    answers
}

/// Holds that the owners file says `said`, of a stand-in that gives `answers`, and that `places` of its places were asked for.
async fn assert_owners_say(answers: Answers, said: OwnersFile, places: usize) {
    let (read, heard) = read(answers).await;
    let owners = OwnersAsked::Yes(said);
    let pull = PullRule { owners, ..asked() };
    assert_eq!(read.unwrap().rules, of_one(RuleAsks::Pull(pull)));
    let asked = heard.iter().filter(|asked| asked.contains("CODEOWNERS"));
    assert_eq!(asked.count(), places, "{heard:?}");
}

/// A file of the folder of workflows that GitHub does not show is a workflow that was not read, by its path, and is never left out, as if the repository did not have it.
///
/// Scenario: GitHub lists, in the folder, a workflow that it gives, one that it refuses, 403, one that it says is not there, 404, one that is a link to a file, one that is no workflow's text, a folder that is named as a workflow, and a file that is none, `README.md`.
///
/// Expected behavior:
/// - the first is read whole, and each of the five after it was not read, by its path;
/// - `README.md` is no workflow, and was not asked for, nor were the link and the folder.
#[tokio::test]
async fn a_workflow_that_github_does_not_show_was_not_read_and_is_not_left_out() {
    let listed = json!([
        file("build.yml"),
        file("deploy.yaml"),
        file("gone.yml"),
        {"name": "link.yml", "type": "symlink"},
        file("odd.yml"),
        {"name": "more.yml", "type": "dir"},
        file("README.md"),
    ]);
    let mut answers = guarded();
    answers.insert(WORKFLOWS, answer(200, &listed));
    answers.insert("/contents/.github/workflows/deploy.yaml", refusal(403));
    answers.insert("/contents/.github/workflows/odd.yml", raw("a line"));

    let (read, asked) = read(answers).await;

    let mut workflows = vec![build()];
    for unread in ["deploy.yaml", "gone.yml", "link.yml", "odd.yml", "more.yml"] {
        let path = path(&format!(".github/workflows/{unread}"));
        workflows.push(WorkflowRead::Unread(path));
    }
    assert_eq!(read.unwrap().workflows, Workflows::Read(workflows));
    let files = asked.iter().filter(|asked| asked.contains("/workflows/"));
    assert_eq!(files.count(), 4, "{asked:?}");
}

/// A repository has no workflow only where GitHub says that it has no folder of them, or gives one that holds none: a folder that it does not show may hold some.
///
/// Scenario: GitHub answers the folder 404; gives it with no file; refuses it, 403; gives what is no list, as it does of a file; and gives it with a thousand entries, the most that it lists.
///
/// Expected behavior:
/// - the first two are read as no workflow, and each other was not read.
#[tokio::test]
async fn a_repository_has_no_workflow_only_where_github_says_so() {
    let none = Workflows::Read(Vec::new());
    let full = json!(vec![file("README.md"); 1_000]);
    for (answer, workflows) in [
        (refusal(404), none.clone()),
        (answer(200, &json!([])), none),
        (refusal(403), Workflows::NotRead),
        (answer(200, &file("workflows")), Workflows::NotRead),
        (answer(200, &full), Workflows::NotRead),
    ] {
        let (read, _) = with(WORKFLOWS, answer).await;

        assert_eq!(read.unwrap().workflows, workflows);
    }
}

/// A file is asked for by its own bytes, and a folder by GitHub's list of it.
///
/// Scenario: a well guarded repository is read, where GitHub gives the workflow's file and the owners file only to a question that asks for a file's bytes.
///
/// Expected behavior:
/// - the workflow is read whole, and the owners file gives every path an owner.
#[tokio::test]
async fn a_file_is_asked_for_by_its_own_bytes() {
    use landing_ports::Guards;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer};

    let server = MockServer::start().await;
    let mut answers = guarded();
    for file in [BUILD, OWNERS] {
        let text = answers.remove(file).unwrap();
        Mock::given(method("GET"))
            .and(path(format!("{}{file}", super::CORE)))
            .and(header("accept", "application/vnd.github.raw+json"))
            .respond_with(text)
            .mount(&server)
            .await;
    }
    for (at, answer) in answers {
        Mock::given(method("GET"))
            .and(path(format!("{}{at}", super::CORE)))
            .respond_with(answer)
            .mount(&server)
            .await;
    }

    let forge = super::account_at(&server);
    let read = forge.guards_of(&"acme/core".parse().unwrap()).await;

    assert_eq!(read, Ok(well()));
}

/// The owners file is the first of its three places that holds one, as GitHub takes it, and one place that is not shown may be it.
///
/// Scenario: a repository with an owners file at its root; in `docs`; in `.github`, where it gives some paths no owner, beside one at the root that gives every path one; in no place; and at the root, where GitHub refuses, 403, the place before it.
///
/// Expected behavior:
/// - the first two give every path an owner, after two places and after three were asked for;
/// - the third gives some none, and names its own place, which alone was asked for;
/// - of the fourth there is none, after all three were asked for;
/// - the last was not read, and nothing was asked for after the place that was refused.
#[tokio::test]
async fn the_owners_file_is_the_first_place_that_holds_one() {
    const ROOT: &str = "/contents/CODEOWNERS";
    const DOCS: &str = "/contents/docs/CODEOWNERS";
    let every = "* @acme/core\n";
    let some = OwnersFile::SomePaths(path(".github/CODEOWNERS"));
    let mut refused = owned(&[(ROOT, every)]);
    refused.insert(OWNERS, refusal(403));

    let both = owned(&[(OWNERS, "api/ @acme/core\n"), (ROOT, every)]);

    assert_owners_say(owned(&[(ROOT, every)]), OwnersFile::EveryPath, 2).await;
    assert_owners_say(owned(&[(DOCS, every)]), OwnersFile::EveryPath, 3).await;
    assert_owners_say(both, some, 1).await;
    assert_owners_say(owned(&[]), OwnersFile::Missing, 3).await;
    assert_owners_say(refused, OwnersFile::NotRead, 1).await;
}

/// An owners file gives every path an owner only where a line that matches every path names one, and no later line, which decides over it, leaves the paths that it matches with none.
///
/// Scenario: files of one line, for every path by each form of it, with a team, a person and an address of mail; for some paths; for every path with no owner, and with its owner in a remark; of no line but remarks; and of two lines, where the later names an owner, where it names none, and where a third gives every path one again; of a pattern that holds an escaped space and an `@`, with an owner and with none; and of lines in which another word than an owner's stands in an owner's place: an `@` alone, a name with no `@`, an address with no host, a team with no name, a name with a comma after it, a team inside another team, and an address with a `/` after its host; and the second of these in a later line, with no line after it and with one that gives every path an owner.
///
/// Expected behavior:
/// - each is read as the table says.
#[tokio::test]
async fn an_owners_file_gives_every_path_an_owner_only_where_its_last_word_does() {
    for (text, every) in [
        ("* @acme/core\n", true),
        ("** @ada\n", true),
        ("/** ada@example.com # of all\n", true),
        ("**/* @acme/core", true),
        ("/**/* @acme/core", true),
        ("api/ @acme/core\n", false),
        ("*.rs @acme/core\n", false),
        ("*\n", false),
        ("* # @acme/core\n", false),
        ("# * @acme/core\n\n", false),
        ("", false),
        ("* @acme/core\napi/ @ada\n", true),
        ("* @acme/core\napi/\n", false),
        ("* @acme/core\napi/\n* @ada\n", true),
        ("* @acme/core\n/apps/my\\ site/@2x/ @ada\n", true),
        ("* @acme/core\n/apps/my\\ site/@2x/\n", false),
        ("* @\n", false),
        ("* acme\n", false),
        ("* @acme/core ada@\n", false),
        ("* @acme/\n", false),
        ("* @ada, @acme/core\n", false),
        ("* @acme/platform/core\n", false),
        ("* ada@acme/core\n", false),
        ("* @acme/core\napi/ ada\n", false),
        ("* @acme/core\napi/ ada\n* @ada\n", true),
    ] {
        let said = if every {
            OwnersFile::EveryPath
        } else {
            OwnersFile::SomePaths(path(".github/CODEOWNERS"))
        };
        assert_owners_say(owned(&[(OWNERS, text)]), said, 1).await;
    }
}
