// SPDX-License-Identifier: Apache-2.0
//! Whose an installation is, asked of a stand-in in memory for GitHub that answers what GitHub's documentation says it may answer, as law 36 of `docs/spec/landing.md` states it. Every code, every token and every client secret here is made up, and no failed assertion writes one.

mod asked;
mod owners;
mod refused;
mod secrets;

use firstorder_landing_infrastructure::{AppClient, ClientSecret, GitHubExchange};
use landing_domain::{AccountId, AccountSort, Covers, InstallationAccount, InstallationId};
use landing_ports::{Exchange as _, ForgeCode, Owned, Unowned};
use outward::{Does, TestServer};
use serde_json::{Value, json};

/// The address of GitHub's own site, as the tests ask it: the stand-in answers at every address, and hears by which one it was asked.
const THE_SITE: &str = "http://127.0.0.1";

/// The address of GitHub's REST API, as the tests ask it.
const THE_API: &str = "http://127.0.0.2";

/// The code that the tests exchange, with characters that a form writes in another way.
const CODE: &str = "made-up/code+of&a=person";

/// The client secret of the tests' app.
const SECRET: &str = "made-up-client-secret";

/// The person's token that the stand-in gives.
const TOKEN: &str = "made-up-token-of-a-person";

/// What the stand-in gives beside the token, which renews it.
const RENEWAL: &str = "made-up-renewal-of-a-token";

/// The number of the installation that the tests ask about.
const INSTALLATION: u64 = 7;

/// The number of the person who brought the code back.
const PERSON: u64 = 11;

/// The number of the organisation.
const ORGANISATION: u64 = 42;

/// Returns what a server answers with `status`, `headers`, each with its line's end, and `body`.
fn replies(status: &str, headers: &str, body: &str) -> Does {
    let head = format!(
        "HTTP/1.1 {status}\r\n{headers}content-length: {}",
        body.len()
    );
    Does::Answers(format!("{head}\r\n\r\n{body}").into_bytes())
}

/// Returns a success whose body is `body`.
fn says(body: &Value) -> Does {
    replies("200 OK", "", &body.to_string())
}

/// Returns the body of GitHub's answer that gives the person's token, and what renews it.
fn given() -> Value {
    json!({
        "access_token": TOKEN,
        "expires_in": 28800,
        "refresh_token": RENEWAL,
        "refresh_token_expires_in": 15_897_600,
        "token_type": "bearer",
        "scope": "",
    })
}

/// Returns the person's own account, as GitHub writes it, numbered `id`.
fn persons(id: u64) -> Value {
    json!({"id": id, "login": "ada", "type": "User"})
}

/// Returns the organisation's account, as GitHub writes it.
fn organisations() -> Value {
    json!({"id": ORGANISATION, "login": "octo-org", "type": "Organization"})
}

/// Returns the installation that the tests ask about, as GitHub lists it, on `account`, which covers the repositories that were chosen.
fn installed_on(account: &Value) -> Value {
    json!({
        "id": INSTALLATION,
        "account": account,
        "repository_selection": "selected",
        "suspended_at": null,
    })
}

/// Returns the body of a whole list of installations, which holds `installations`.
fn list(installations: &[Value]) -> Value {
    json!({"total_count": installations.len(), "installations": installations})
}

/// Returns the body of GitHub's answer that a person is in the organisation numbered `organisation`, by GitHub's words for the membership's state and for the person's role.
fn membership(state: &str, role: &str, organisation: u64) -> Value {
    json!({
        "state": state,
        "role": role,
        "organization": {"id": organisation, "login": "octo-org"},
        "user": {"id": PERSON, "login": "ada"},
    })
}

/// Returns the person's installation, as its owner is told of it.
fn owned_by_the_person() -> Owned {
    owned(PERSON, "ada", AccountSort::Person)
}

/// Returns the organisation's installation, as an owner of it is told of it.
fn owned_by_the_organisation() -> Owned {
    owned(ORGANISATION, "octo-org", AccountSort::Organisation)
}

/// Returns an installation that covers the repositories that were chosen, on the account numbered `id`, of the name `name` and the sort `sort`.
fn owned(id: u64, name: &str, sort: AccountSort) -> Owned {
    Owned {
        account: InstallationAccount {
            id: AccountId::numbered(id),
            name: name.parse().unwrap(),
            sort,
        },
        covers: Covers::Chosen,
    }
}

/// Returns a stand-in for GitHub that does each of `does`, and the exchange that asks it.
fn asked_of(does: Vec<Does>) -> (TestServer, GitHubExchange) {
    let (server, outward) = TestServer::start(does, None).unwrap();
    let client = AppClient::read("made-up-client-id").unwrap();
    let secret = ClientSecret::read(SECRET).unwrap();
    let exchange = GitHubExchange::new(outward, THE_SITE, THE_API, client, secret);
    (server, exchange.ok().unwrap())
}

/// Exchanges the code, and returns whose the installation is.
async fn whose(exchange: &GitHubExchange) -> Result<Owned, Unowned> {
    let code = ForgeCode::read(CODE).unwrap();
    let installation = InstallationId::numbered(INSTALLATION);
    exchange.exchange(&code, installation).await
}

/// Returns what comes of an exchange that GitHub answers with each of `does`, and how many questions it was.
async fn of_answers(does: Vec<Does>) -> (Result<Owned, Unowned>, usize) {
    let (mut server, exchange) = asked_of(does);
    let whose = whose(&exchange).await;
    (whose, server.heard().len())
}
