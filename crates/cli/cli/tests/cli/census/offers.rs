// SPDX-License-Identifier: Apache-2.0
//! The census of what each command offers to run next: each line that it offers, its placeholders filled, is one that the program takes, its command and its flags, so that no command is offered that the list does not name.

use std::sync::LazyLock;

use client::testing::response;
use client::{Call, Filed, NO_CONNECTION, Response, Stop, Transport, found};
use firstorder_cli::{COMMANDS, Program, takes};
use serde::Serialize;
use serde_json::{Value, json};
use wire::access::{CallerView, TokenView};
use wire::board::{AsksPage, CardView, CardsPage, Committed};
use wire::flow::{CardWhy, OrganisationState};
use wire::log::FeedLine;
use wire::object::{Object, RepositorySpec};
use wire::policy::PolicyWhole;
use wire::{Code, Credentials, CredentialsFile, Envelope, Page, Readiness, Refusal, Sample};

use firstorder_cli::testing::{answered_json, next_lines, program, shell_words};

/// What fills a placeholder that says no closed set of what it takes: a text that each such placeholder of the commands takes.
const FILLED: &str = "example/widgets#12";

/// Returns the body of an answer to `command` that holds `result`.
fn told(command: &str, result: impl Serialize) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&Envelope::answered(command, result, Vec::new()))
}

/// Returns the body of an answer to `command` that holds `page`, which more follow after `after`.
fn cut(command: &str, page: impl Serialize, after: &str) -> serde_json::Result<Vec<u8>> {
    let mut page = serde_json::to_value(page)?;
    page["after"] = json!(after);
    told(command, page)
}

/// The server that answers every call: a read with a card, one of why a card waits with why one does, a list of the cards, of the asks, of the repositories or of the tokens with a page that more follow, a read of the feed with lines of it, the read of the policy with one, that of how the organisation stands with how one does, the read of a repository with one, the end of a token with one, the read of its readiness with its build, that of who the caller is with a caller, and any other with what a command committed, where it holds no code; else each with a refusal of its code, but that of its readiness, which no server refuses and which then fails with that code, as where nothing answers.
struct Server(Option<Code>);

/// The server of these tests, as a credentials file holds the one that `up` brings up.
static CALLED: LazyLock<client::Server> = LazyLock::new(|| {
    let first = Credentials {
        url: "http://127.0.0.1:7171".to_owned(),
        token: "fo_laptop_local_xxxx".to_owned(),
    };
    let credentials = CredentialsFile {
        first,
        others: Vec::new(),
    };
    let path = "/home/ada/credentials.toml".to_owned();
    found(None, None, || Filed::Read { path, credentials }).unwrap()
});

impl Server {
    /// Returns the body that it answers `call` with.
    fn body(&self, call: &Call<'_>) -> Vec<u8> {
        if let Some(code) = self.0 {
            let refusal = Refusal::new(code, "The server's sentence.");
            let refused = Envelope::<()>::refused("card", refusal, "The fix.", Vec::new());
            return serde_json::to_vec(&refused).unwrap();
        }
        let answered = match *call {
            Call::Read { card: _ } => told("card", CardView::samples().remove(0)),
            Call::Why { card: _ } => told("why", CardWhy::samples().remove(0)),
            Call::List {
                filter: _,
                after: _,
                limit: _,
            } => cut("cards", CardsPage::samples().remove(0), "118"),
            Call::Asks {
                card: _,
                after: _,
                limit: _,
            } => cut("asks", AsksPage::samples().remove(0), "118"),
            Call::Feed { after: _, card: _ } => {
                let lines = FeedLine::samples();
                let lines: Result<Vec<String>, _> =
                    lines.iter().map(serde_json::to_string).collect();
                lines.map(|lines| lines.join("\n").into_bytes())
            }
            Call::Policy => told("policy", PolicyWhole::sample()),
            Call::State => told("state", OrganisationState::samples().remove(0)),
            Call::Ready => serde_json::to_vec(&Readiness::sample()),
            Call::Caller => told("caller", CallerView::sample()),
            Call::Repositories { after: _, limit: _ } => {
                let page = Page::<Object<RepositorySpec>>::samples().remove(0);
                cut("repositories", page, "core")
            }
            Call::Repository { repository: _ } => {
                told("repository", Object::<RepositorySpec>::samples().remove(0))
            }
            Call::Tokens { after: _, limit: _ } => {
                let last = "00000000-0000-0000-0000-000000000009";
                cut("tokens", Page::<TokenView>::samples().remove(0), last)
            }
            Call::EndToken { token: _ } => told("end", TokenView::samples().remove(0)),
            Call::Create { create: _, key: _ }
            | Call::Send {
                card: _,
                command: _,
                key: _,
                expect: _,
            } => told("card", Committed::samples().remove(0)),
            Call::Register { pool: _, call: _ }
            | Call::Claim { pool: _, call: _ }
            | Call::Return { pool: _, call: _ }
            | Call::Retire { pool: _, call: _ } => panic!("no command makes a pool's call"),
            Call::Report {
                card: _,
                turn: _,
                call: _,
            }
            | Call::End {
                card: _,
                turn: _,
                call: _,
            } => panic!("no command makes a turn's call"),
        };
        answered.unwrap()
    }
}

impl Transport for Server {
    fn call(&self, call: &Call<'_>) -> Result<Response, Box<Stop>> {
        if let (Call::Ready, Some(code)) = (call, self.0) {
            let refusal = Refusal::new(code, "Nothing answers.").with_reason(NO_CONNECTION);
            return Err(Box::new(Stop::of(refusal, "Ask again.")));
        }
        Ok(response(self.body(call)))
    }

    fn server(&self) -> Result<&client::Server, Box<Stop>> {
        Ok(&CALLED)
    }
}

/// Runs `line`, the words after the program's name, against `server`, and returns the one line that it printed, read as JSON.
fn answered(line: &str, server: &Server) -> Value {
    let program = Program {
        transport: server,
        ..program()
    };
    let words = shell_words(line).unwrap();
    let (_, said) = answered_json(&program, &words, std::io::empty()).unwrap();
    said
}

/// Returns what is wrong with what the answer `said` offers to run next: a placeholder of which it says nothing, or a line that the program does not take once each placeholder is filled, by the first value of its closed set or by [`FILLED`].
fn untaken(said: &Value) -> Vec<&'static str> {
    let mut faults = Vec::new();
    for action in said["next_actions"].as_array().into_iter().flatten() {
        let mut line = action["command"].as_str().unwrap_or_default().to_owned();
        for (name, param) in action["params"].as_object().into_iter().flatten() {
            let value = param["enum"][0].as_str().unwrap_or(FILLED);
            line = line.replace(&format!("<{name}>"), value);
        }
        let mut asked = shell_words(&line).unwrap_or_default().into_iter();
        if line.contains('<') {
            faults.push("a placeholder is offered of which the answer says nothing");
        } else if asked.next().is_none_or(|program| program != "firstorder")
            || !takes(&asked.collect::<Vec<_>>())
        {
            faults.push("what can be run next is a line that the program does not take");
        }
    }
    faults
}

/// Each line that a command of the list offers to run next is one that the program takes, its command one of the list and its flags its own.
///
/// Scenario: each command is run by its words alone and by each of its examples, against a server that answers as asked, one that refuses `away`, after which the same line is offered, and one that refuses `stale`, after which the card is; each placeholder of what is offered is filled by what the answer says that it takes.
///
/// Expected behavior:
/// - no answer offers a line that the program does not take, or a placeholder of which it says nothing;
/// - the card commands' answers are among those read: `card show ABC-1` offers two lines;
/// - so is that of a line that one command alone offers: `doctor` offers `up` where nothing answers at the address that a credentials file holds as `up` leaves it.
#[test]
fn each_command_offers_lines_that_the_program_takes() {
    for command in COMMANDS {
        for line in std::iter::once(&command.words).chain(command.examples) {
            for code in [None, Some(Code::Away), Some(Code::Stale)] {
                let said = answered(line, &Server(code));

                assert_eq!(untaken(&said), [""; 0], "{line}: {said}");
            }
        }
    }
    let shown = answered("card show ABC-1", &Server(None));
    assert_eq!(shown["next_actions"].as_array().map(Vec::len), Some(2));
    let silent = answered("doctor", &Server(Some(Code::Away)));
    assert_eq!(
        next_lines(&silent),
        ["firstorder up", "firstorder describe"]
    );
}

/// The census refuses what is offered and that the program does not take.
///
/// Scenario: what `card show ABC-1` offers, a move to a role and a link to a pull, each with a placeholder, is planted with one fault at a time: a command that the list does not name, `card depict`; a flag that `card link` does not take, `--sort`; a line of another program; and a placeholder of which the answer says nothing.
///
/// Expected behavior:
/// - the answer as it came has no fault;
/// - each plant is refused for its own fault alone.
#[test]
fn a_planted_offer_is_refused() {
    let good = answered("card show ABC-1", &Server(None));
    assert_eq!(untaken(&good), [""; 0], "{good}");
    let planted = |action: usize, line: &str| {
        let mut said = good.clone();
        said["next_actions"][action]["command"] = json!(line);
        said
    };
    let mut unsaid = good.clone();
    unsaid["next_actions"][0]["params"] = json!({});
    let untakes = "what can be run next is a line that the program does not take";
    let plants = [
        (planted(0, "firstorder card depict ABC-1"), untakes),
        (
            planted(1, "firstorder card link ABC-1 --sort pull --address a"),
            untakes,
        ),
        (planted(0, "another card show ABC-1"), untakes),
        (
            unsaid,
            "a placeholder is offered of which the answer says nothing",
        ),
    ];
    for (said, why) in plants {
        assert_eq!(untaken(&said), [why], "{said}");
    }
}
