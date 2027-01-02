// SPDX-License-Identifier: Apache-2.0
//! What the engine asks outside, as a line that names the forge's app, or none, has it built: the exchange (of a code) at GitHub, and that every organisation's parts hold the one.

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::sync::Arc;

use cli::AppGiven;
use flow_application::Organisations as _;
use landing_application::{ForgeCode, InstallationId};
use landing_domain::{AccountId, AccountSort, Covers, InstallationAccount};
use landing_ports::Owned;
use outward::{Does, Outward, Proof, TestServer};
use serde_json::{Value, json};

use super::super::signing::tests::Folder;
use super::super::signing::{Keys, Signer};
use super::super::tests::fresh;
use super::{asked, engine};
use crate::database::tests::issued;
use crate::read::OnGitHub;

/// Returns the program's forge over `outward`, at the address at which the program asks GitHub, by no account.
fn github(outward: &dyn Fn() -> Result<Outward, outward::NoRoots>) -> OnGitHub<'_> {
    OnGitHub {
        address: landing_infrastructure::ADDRESS,
        token: None,
        outward,
    }
}

/// Returns a made-up app as a line gives it, whose client secret stands in a file of `folder` with the end of a line after it, as an editor writes one.
fn given(folder: &Folder) -> AppGiven {
    let secret = folder.path().join("client-secret");
    fs::write(&secret, "made-up-client-secret\n").unwrap();
    fs::set_permissions(&secret, Permissions::from_mode(0o600)).unwrap();
    AppGiven {
        client: "made-up-client-id".to_owned(),
        secret,
    }
}

/// Returns a success whose body is `body`, as GitHub answers one.
fn says(body: &Value) -> Does {
    let body = body.to_string();
    let length = body.len();
    Does::Answers(format!("HTTP/1.1 200 OK\r\ncontent-length: {length}\r\n\r\n{body}").into())
}

/// What GitHub shows at its site and at its API, by a certificate that a test's authority signed.
fn proof() -> Proof {
    let (authority, certificate, key) = issued(&["github.com", "api.github.com"]);
    Proof {
        certificate: certificate.der().to_vec(),
        key: key.serialize_der(),
        believed: authority.der().to_vec(),
    }
}

/// The app that a line names is the one that the engine exchanges a code for: by its client id and the client secret of its file, at GitHub's site, and then at the address of its API.
///
/// Scenario: what the engine asks outside is built for a line that names a made-up app, over a stand-in in memory for GitHub that shows a certificate for its site and its API; a code is exchanged for an installation that the stand-in says is the person's who brought it back.
///
/// Expected behavior:
/// - the stand-in is asked nothing until the code is exchanged, and the installation is then the person's;
/// - the code goes to `github.com` first, in a form that holds the client id, the client secret without the end of its file's line, and the code;
/// - the two questions after it go to `api.github.com`.
#[tokio::test]
async fn the_engine_exchanges_a_code_for_the_app_that_its_line_names() {
    let person = json!({"id": 11, "login": "ada", "type": "User"});
    let installation = json!({
        "id": 7, "account": person, "repository_selection": "selected", "suspended_at": null,
    });
    let does = [
        json!({"access_token": "made-up-token", "token_type": "bearer", "scope": ""}),
        json!({"total_count": 1, "installations": [installation]}),
        person,
    ];
    let does = does.iter().map(says).collect();
    let (mut server, outward) = TestServer::start(does, Some(&proof())).unwrap();
    let folder = Folder::new("exchanges");
    let outward = || Ok(outward.clone());

    let built = asked(&github(&outward), Some(&given(&folder)));
    let unasked = server.heard();
    let exchange = built.ok().and_then(|(_, exchange)| exchange).unwrap();
    let code = ForgeCode::read("made-up-code").unwrap();
    let owned = exchange.owned(&code, InstallationId::numbered(7)).await;

    assert_eq!(unasked, Vec::<String>::new());
    let account = InstallationAccount {
        id: AccountId::numbered(11),
        name: "ada".parse().unwrap(),
        sort: AccountSort::Person,
    };
    let covers = Covers::Chosen;
    assert_eq!(owned, Ok(Owned { account, covers }));
    let heard = server.heard();
    let host = |question: &String| {
        let mut lines = question.lines();
        let host = lines.find_map(|line| line.strip_prefix("host: "));
        host.unwrap().to_owned()
    };
    let hosts: Vec<String> = heard.iter().map(host).collect();
    assert_eq!(hosts, ["github.com", "api.github.com", "api.github.com"]);
    let form = "client_id=made-up-client-id&client_secret=made-up-client-secret&code=made-up-code";
    let (_, body) = heard[0].split_once("\r\n\r\n").unwrap();
    assert!(body == form, "another form was sent");
}

/// Every organisation's parts hold the one exchange of the program, where its line names the forge's app, and none where it names none.
///
/// Scenario: the engine's value is made on an empty test database for a line that names a made-up app, and for one that names none, over a stand-in for GitHub that is not there; each is asked for its parts in two organisations.
///
/// Expected behavior:
/// - with the app, the parts of the two hold one and the same exchange;
/// - with none, neither holds one.
#[tokio::test]
async fn every_organisations_parts_hold_the_one_exchange_of_the_lines_app() {
    let test = fresh().await;
    let (_server, outward) = TestServer::start(Vec::new(), None).unwrap();
    let folder = Folder::new("one exchange");
    let outward = || Ok(outward.clone());
    let organisations = ["acme", "beta"].map(|id| id.parse().unwrap());

    let mut held = Vec::new();
    for app in [Some(given(&folder)), None] {
        let (landing, exchange) = asked(&github(&outward), app.as_ref()).ok().unwrap();
        let keys = Keys::drawn(Signer::Engine).ok().unwrap();
        let made = engine(test.database(), landing, exchange, keys).organisations;
        for organisation in &organisations {
            held.push(made.parts(organisation).await.ok().unwrap().exchange);
        }
    }
    test.remove().await.unwrap();

    let [Some(acmes), Some(betas), None, None] = &held[..] else {
        panic!("the parts of the two hold an exchange with an app alone")
    };
    assert!(Arc::ptr_eq(acmes, betas), "each has an exchange of its own");
}
