// SPDX-License-Identifier: Apache-2.0
//! What stands on a pull, as GitHub's GraphQL API answers it, read into landing's words.
//!
//! The question asks for no word that anybody wrote, so that none is ever held here. A field that the answer lacks, an item that it leaves out, and a value that landing does not know, where taking it for another could wake an agent or hide what should, make the answer unreadable: it never reads as a pull on which nothing stands.

use http::HeaderMap;
use landing_domain::{Conflict, OnPull, Reviewed, Runs, Word, WordNumber, Wrote};
use serde::Deserialize;
use wire::landing::{Account, Commit, ForgeFailure, StatusRun, StatusState};
use wire::{Open, Time};

use crate::deliveries::states::state;
use crate::failure::{Unanswered, limit_said};
use crate::pull::{given, read};

/// The question: a pull's latest commit with the first hundred runs reported on it, whether it conflicts, and its last hundred reviews, each with its newest comment in a thread, and comments. A hundred is the most that GitHub gives of one list. By GitHub's own count it costs one point of an hour's.
pub(crate) const QUERY: &str = "\
query($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    pullRequest(number: $number) {
      headRefOid
      mergeable
      statusCheckRollup {
        commit { oid }
        contexts(first: 100) {
          pageInfo { hasNextPage }
          nodes {
            __typename
            ... on CheckRun { name status conclusion completedAt }
            ... on StatusContext { context state createdAt }
          }
        }
      }
      reviews(last: 100) {
        nodes {
          fullDatabaseId
          state
          submittedAt
          author { __typename login }
          comments(last: 1) { nodes { fullDatabaseId } }
        }
      }
      comments(last: 100) {
        nodes { fullDatabaseId createdAt author { __typename login } }
      }
    }
  }
}";

/// How GitHub's REST API ends the login of every bot, which is how the program's own is known. What GitHub publishes of its GraphQL API does not say whether a login ends so there, so one that does not is given it.
const BOT: &str = "[bot]";

/// What an answer of GitHub's GraphQL API says went wrong, read before what it holds and whatever that is.
#[derive(Deserialize)]
struct Erred {
    /// Each thing that went wrong.
    #[serde(default)]
    errors: Vec<Wrong>,
}

/// One thing that went wrong.
#[derive(Deserialize)]
struct Wrong {
    /// What sort of thing it is, in GitHub's word; none where GitHub says none.
    #[serde(rename = "type", default)]
    kind: Option<String>,
    /// What GitHub wrote of it for a person.
    message: String,
}

/// What an answer of GitHub's GraphQL API holds.
#[derive(Deserialize)]
struct Answered {
    /// What was asked; null where nothing of it could be given.
    #[serde(default)]
    data: Option<Data>,
}

/// What was asked.
#[derive(Deserialize)]
struct Data {
    /// The repository; null where GitHub shows none.
    #[serde(deserialize_with = "given")]
    repository: Option<Repository>,
}

/// The repository that was asked for.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    /// The pull; null where GitHub holds none.
    #[serde(deserialize_with = "given")]
    pull_request: Option<Pull>,
}

/// The pull that was asked for.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    /// Its latest commit.
    head_ref_oid: String,
    /// Whether it can be merged, by its conflicts alone.
    mergeable: String,
    /// The runs on its latest commit; null where none is reported.
    #[serde(deserialize_with = "given")]
    status_check_rollup: Option<Rollup>,
    /// Its reviews.
    reviews: Listed<Review>,
    /// Its comments.
    comments: Listed<Comment>,
}

/// A list of GitHub's, each item of which is there: null in its place makes the answer unreadable.
#[derive(Deserialize)]
struct Listed<T> {
    /// The items.
    nodes: Vec<T>,
}

/// The runs on one commit.
#[derive(Deserialize)]
struct Rollup {
    /// The commit.
    commit: Oid,
    /// The runs.
    contexts: Contexts,
}

/// A commit, by its id.
#[derive(Deserialize)]
struct Oid {
    /// The id.
    oid: String,
}

/// The first hundred runs on a commit, and whether there are more.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contexts {
    /// What GitHub says of the list beside its items.
    page_info: PageInfo,
    /// The runs.
    nodes: Vec<Run>,
}

/// What GitHub says of a list beside its items.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    /// Whether the list goes on.
    has_next_page: bool,
}

/// One run: a check run's, or a commit's status.
#[derive(Deserialize)]
#[serde(tag = "__typename", rename_all_fields = "camelCase")]
enum Run {
    /// A check run.
    CheckRun {
        /// Its name.
        name: String,
        /// Whether it ended.
        status: String,
        /// How it ended; null where it did not.
        #[serde(deserialize_with = "given")]
        conclusion: Option<String>,
        /// When it ended; null where it did not.
        #[serde(deserialize_with = "given")]
        completed_at: Option<Time>,
    },
    /// A commit's status.
    StatusContext {
        /// Its name.
        context: String,
        /// Its state.
        state: String,
        /// When it was reported.
        created_at: Time,
    },
}

/// A review.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Review {
    /// Its number.
    full_database_id: String,
    /// What it says now.
    state: Said,
    /// When it was submitted; null where it was not.
    #[serde(deserialize_with = "given")]
    submitted_at: Option<Time>,
    /// Who gave it; null where GitHub names nobody.
    #[serde(deserialize_with = "given")]
    author: Option<Actor>,
    /// The newest of its comments in threads, or none.
    comments: Listed<Threaded>,
}

/// What GitHub says that a review says.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Said {
    /// It lets the pull merge.
    Approved,
    /// It asks for changes.
    ChangesRequested,
    /// It does neither.
    Commented,
    /// It was taken back.
    Dismissed,
    /// It was not submitted yet.
    Pending,
}

/// A comment of a review, in a thread.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Threaded {
    /// Its number.
    full_database_id: String,
}

/// A comment on the pull, beside its reviews.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Comment {
    /// Its number.
    full_database_id: String,
    /// When it was written.
    created_at: Time,
    /// Who wrote it; null where GitHub names nobody.
    #[serde(deserialize_with = "given")]
    author: Option<Actor>,
}

/// An account that can do things on GitHub.
#[derive(Deserialize)]
struct Actor {
    /// What sort of account it is.
    #[serde(rename = "__typename")]
    kind: String,
    /// Its login.
    login: String,
}

/// Reads `body`, GitHub's answer to [`QUERY`] with `headers`, into what stands on the pull, or says why it cannot be: a limit, where an error or a header beside one says it; a pull that is missing, where nothing of it is there and each error says so; and else an answer that cannot be read, whatever part of it came beside an error.
pub(crate) fn stands(headers: &HeaderMap, body: &[u8]) -> Result<OnPull, Unanswered> {
    let unreadable = || Unanswered::Failed(ForgeFailure::Unreadable);
    let Erred { errors } = serde_json::from_slice(body).map_err(|_| unreadable())?;
    let messages = errors.iter().map(|wrong| wrong.message.as_str());
    if !errors.is_empty()
        && let Some(limit) = limit_said(headers, messages)
    {
        return Err(limit);
    }
    let answered: Answered = serde_json::from_slice(body).map_err(|_| unreadable())?;
    let asked = answered.data.ok_or_else(unreadable)?;
    match asked.repository.and_then(|held| held.pull_request) {
        Some(pull) if errors.is_empty() => pull.stands().map_err(Unanswered::Failed),
        None if errors.iter().all(Wrong::withholds) => {
            Err(Unanswered::Failed(ForgeFailure::Missing))
        }
        Some(_) | None => Err(unreadable()),
    }
}

impl Wrong {
    /// Returns whether it says that GitHub does not hold what was asked for, or does not show it to the account that asks, as its REST API says by a 404 and by a 403.
    fn withholds(&self) -> bool {
        matches!(self.kind.as_deref(), Some("NOT_FOUND" | "FORBIDDEN"))
    }
}

impl Pull {
    /// Returns what stands on the pull, or says that the answer cannot be read.
    fn stands(self) -> Result<OnPull, ForgeFailure> {
        let latest: Commit = read(&self.head_ref_oid)?;
        let runs = self
            .status_check_rollup
            .map_or(Ok(Runs::All(Vec::new())), |rollup| rollup.runs(&latest))?;
        let reviews = self.reviews.nodes.into_iter().filter_map(Review::word);
        let comments = self.comments.nodes.into_iter().map(Comment::word);
        Ok(OnPull {
            latest,
            runs,
            conflict: match self.mergeable.as_str() {
                "CONFLICTING" => Conflict::Yes,
                "MERGEABLE" => Conflict::No,
                _ => Conflict::NotKnown,
            },
            words: reviews.chain(comments).collect::<Result<_, _>>()?,
        })
    }
}

impl Rollup {
    /// Returns the runs, which are those of `latest`; an answer that gives another commit's, as one may while a push arrives, cannot be read as the pull's.
    fn runs(self, latest: &Commit) -> Result<Runs, ForgeFailure> {
        if self.commit.oid != latest.as_str() {
            return Err(ForgeFailure::Unreadable);
        }
        if self.contexts.page_info.has_next_page {
            return Ok(Runs::TooMany);
        }
        let runs = self.contexts.nodes.into_iter().map(Run::run);
        runs.collect::<Result<_, _>>().map(Runs::All)
    }
}

impl Run {
    /// Returns the run in landing's words. One that GitHub says ended, and not how, is kept as its word, which landing does not know, and so waits for it.
    fn run(self) -> Result<StatusRun, ForgeFailure> {
        let (name, word, at) = match self {
            Self::CheckRun {
                name,
                status,
                conclusion,
                completed_at,
            } => {
                let ended = status == "COMPLETED";
                let word = conclusion.filter(|_| ended).unwrap_or(status);
                (name, word, completed_at)
            }
            Self::StatusContext {
                context,
                state,
                created_at,
            } => (context, state, Some(created_at)),
        };
        let state = state(&word.to_ascii_lowercase());
        Ok(StatusRun {
            name: read(&name)?,
            at: at.filter(|_| state != Open::Known(StatusState::Pending)),
            state,
        })
    }
}

impl Review {
    /// Returns the review as a word (on a pull), or none where it was not submitted yet, which GitHub shows to nobody but whoever writes it.
    fn word(self) -> Option<Result<Word, ForgeFailure>> {
        let said = match self.state {
            Said::Approved => Reviewed::Approved,
            Said::ChangesRequested => Reviewed::ChangesAsked,
            Said::Commented => Reviewed::Words,
            Said::Dismissed => Reviewed::TakenBack,
            Said::Pending => return None,
        };
        let threaded = self.comments.nodes.first();
        let thread = threaded.map(|comment| number(&comment.full_database_id));
        Some(thread.transpose().and_then(|thread| {
            Ok(Word {
                number: number(&self.full_database_id)?,
                by: account(self.author)?,
                at: self.submitted_at.ok_or(ForgeFailure::Unreadable)?,
                wrote: Wrote::Review { said, thread },
            })
        }))
    }
}

impl Comment {
    /// Returns the comment as a word (on a pull).
    fn word(self) -> Result<Word, ForgeFailure> {
        Ok(Word {
            number: number(&self.full_database_id)?,
            by: account(self.author)?,
            at: self.created_at,
            wrote: Wrote::Comment,
        })
    }
}

/// Returns the account of `author`; none where GitHub names nobody, or an account that is neither a person's nor a bot's, such as the placeholder that it puts for an author whom it does not know.
fn account(author: Option<Actor>) -> Result<Option<Account>, ForgeFailure> {
    let Some(author) = author else {
        return Ok(None);
    };
    match author.kind.as_str() {
        "User" => read(&author.login).map(|login| Some(Account::Person(login))),
        "Bot" => {
            let name = author.login.strip_suffix(BOT).unwrap_or(&author.login);
            read(&format!("{name}{BOT}")).map(|login| Some(Account::Bot(login)))
        }
        _ => Ok(None),
    }
}

/// Reads `text`, which GitHub writes a number as, since it may be greater than a JSON number holds.
fn number(text: &str) -> Result<WordNumber, ForgeFailure> {
    text.parse()
        .map(WordNumber::numbered)
        .map_err(|_| ForgeFailure::Unreadable)
}
