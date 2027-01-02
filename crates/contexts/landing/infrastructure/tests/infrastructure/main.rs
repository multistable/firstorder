// SPDX-License-Identifier: Apache-2.0
//! The forge on GitHub, the forge tokens of the program's app, and whose an installation of it is, against two stand-ins for GitHub, one on a port of this machine and one in memory, that answer what GitHub answered and what its documentation says it may answer; what the forge sends by itself, against signatures that a standard publishes and bodies written by hand; what guards a repository, against answers written by hand; and the files of workflows, each written by hand.

#[cfg(test)]
mod app;
#[cfg(test)]
mod deliveries;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod pulls;
#[cfg(test)]
mod recorded;
#[cfg(test)]
mod rules;
#[cfg(test)]
mod spans;
#[cfg(test)]
mod standing;
#[cfg(test)]
mod suite;
#[cfg(test)]
mod token;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod workflows;

#[cfg(test)]
pub(crate) mod stand_in {
    //! The two stand-ins for GitHub, and what the tests ask them.

    use std::sync::LazyLock;

    use firstorder_landing_infrastructure::GitHub;
    use landing_ports::Forge;
    use outward::{Does, Outward, TestServer};
    use serde_json::{Value, json};
    use wire::landing::{ForgeFailure, PullFound, PullRef};
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, Respond, ResponseTemplate};

    /// The address of the stand-in in memory, which answers whatever the address.
    pub(crate) const GITHUB: &str = "http://127.0.0.1";

    /// Returns the pull `n` of `multistable/firstorder`.
    pub(crate) fn pull(n: u32) -> PullRef {
        serde_json::from_value(json!({"repository": "multistable/firstorder", "number": n}))
            .unwrap()
    }

    /// Returns the path of the pull `n` of `multistable/firstorder` on GitHub's REST API.
    pub(crate) fn path_of(n: u32) -> String {
        format!("/repos/multistable/firstorder/pulls/{n}")
    }

    /// Returns a stand-in that gives each answer at its path once, and fails the test where it is asked more.
    pub(crate) async fn answering<A: Respond + 'static>(answers: Vec<(String, A)>) -> MockServer {
        let server = MockServer::start().await;
        for (at, answer) in answers {
            Mock::given(method("GET"))
                .and(path(at))
                .respond_with(answer)
                .expect(0..=1)
                .mount(&server)
                .await;
        }
        server
    }

    /// Returns what asks over the machine's network: one client for all the cases of a test, since making one reads the machine's roots of trust.
    pub(crate) fn outside() -> Outward {
        static ONE: LazyLock<Outward> = LazyLock::new(|| Outward::new().unwrap());
        ONE.clone()
    }

    /// Returns the forge at `server`, asked by no account.
    pub(crate) fn forge_at(server: &MockServer) -> GitHub {
        GitHub::new(outside(), &server.uri(), None).unwrap()
    }

    /// Returns a stand-in in memory that does each of `does`, and the forge that asks it, by no account. It opens no socket, so a test of a wait begins with its clock stopped: nothing but the clock is waited for.
    pub(crate) fn in_memory(does: Vec<Does>) -> (TestServer, GitHub) {
        let (server, outward) = TestServer::start(does, None).unwrap();
        (server, GitHub::new(outward, GITHUB, None).unwrap())
    }

    /// Returns what the stand-in in memory answers with `status`, `headers`, each with its line's end, and `body`.
    pub(crate) fn answers(status: &str, headers: &str, body: &str) -> Does {
        let length = body.len();
        let head = format!("HTTP/1.1 {status}\r\n{headers}content-length: {length}\r\n\r\n");
        Does::Answers(format!("{head}{body}").into_bytes())
    }

    /// Returns what the forge at `server` answers of `pulls`, asked by no account.
    pub(crate) async fn read(
        server: &MockServer,
        pulls: &[PullRef],
    ) -> Vec<Result<PullFound, ForgeFailure>> {
        forge_at(server).read(pulls).await
    }

    /// Returns the answer that the recorded file `name` holds: its status, its headers and its body.
    pub(crate) fn recorded(name: &str) -> ResponseTemplate {
        let file = format!(
            "{}/tests/infrastructure/recorded/{name}",
            env!("CARGO_MANIFEST_DIR")
        );
        let recorded: Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let mut answer =
            ResponseTemplate::new(u16::try_from(recorded["status"].as_u64().unwrap()).unwrap())
                .set_body_raw(recorded["body"].to_string(), "application/json");
        for (name, value) in recorded["headers"].as_object().unwrap() {
            answer = answer.insert_header(name.as_str(), value.as_str().unwrap());
        }
        answer
    }

    /// Returns the recorded body of the open pull, to plant faults in.
    pub(crate) fn open_body() -> Value {
        let file = format!(
            "{}/tests/infrastructure/recorded/pull-18.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let recorded: Value =
            serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        recorded["body"].clone()
    }

    /// Returns an answer of `status` whose body is `body`.
    pub(crate) fn answer(status: u16, body: &Value) -> ResponseTemplate {
        ResponseTemplate::new(status).set_body_raw(body.to_string(), "application/json")
    }
}
