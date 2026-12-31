// SPDX-License-Identifier: Apache-2.0
//! What a sign-in over HTTP is made of: the program, which serves an organisation whose first admin was invited; a stand-in for their issuer, which the program is told of; and a browser, which keeps the cookies that it is given and shows them, as a person's does.

use std::collections::BTreeMap;
use std::net::SocketAddr;

use access_api::{BACK, LOGIN};
use access_application::{SignInSecret, SignIns as _, signed_in_as};
use access_infrastructure::bound;
use access_infrastructure::testing::issuer::{CLIENT, Signer, StandIn};
use board_application::keep_policy_files;
use board_infrastructure::PostgresStore;
use board_ports::Store as _;
use cli::LOG_VARIABLE;
use jiff::Timestamp;
use pg::{Bound, TestDatabase};
use serde_json::{Value, json};
use wire::board::ActorId;

use crate::calls::{answer_text, parsed};
use crate::logged::logged;
use crate::organisations::{acme, code, created, invites};
use crate::running::Running;
use crate::serve::{front_of, started, stopped_with_errors};

/// The address at which people's browsers reach the program, as it is told.
pub(super) const PUBLIC: &str = "https://cards.example";

/// The name of the cookie of a browser that is signed in.
pub(super) const SIGN_IN: &str = "__Host-firstorder";

/// The name of the cookie of a browser that asked to sign in.
pub(super) const REQUEST: &str = "__Host-firstorder-request";

/// The subject by which the issuer knows Grace, the first admin.
pub(super) const SUBJECT: &str = "the-subject-of-grace";

/// The program, with all that a person signs in to it by.
pub(super) struct Cell {
    /// The database, until a test takes it from the program.
    pub(super) test: Option<TestDatabase>,
    /// The first admin of `acme`, Grace.
    pub(super) admin: ActorId,
    /// The code of her invitation.
    pub(super) code: String,
    /// The stand-in for her issuer.
    pub(super) stand_in: StandIn,
    /// The key that signs its tokens.
    signer: Signer,
    /// The program.
    running: Running,
    /// Where it listens.
    pub(super) listen: SocketAddr,
}

impl Cell {
    /// Returns the program, for the test `name`, which serves `acme`, whose first admin was invited, is told of a stand-in for an issuer, and logs all that it can.
    pub(super) async fn of(name: &str) -> Self {
        Self::logging(name, "trace").await
    }

    /// Returns the program as [`Self::of`] does, but that it logs what is of `level` alone. All that it writes is read as it stops, so one that is asked much must write little: once it has written more than a pipe holds, it waits, and answers nobody.
    pub(super) async fn logging(name: &str, level: &str) -> Self {
        let (test, admin, folder) = created(name).await;
        let path = folder.join("code");
        let (exit, answer) = invites(&test, &["acme"], &path);
        assert_eq!(exit, Some(0), "{answer}");
        let signer = Signer::new("one");
        let stand_in = StandIn::publishing(&[signer.published()]).await;
        let issuer = stand_in.address();
        let mut command = front_of(&test);
        command
            .args(["--issuer", &issuer, "--client", CLIENT])
            .args(["--public-address", PUBLIC])
            .env(LOG_VARIABLE, level);
        let (running, listen) = started(&mut command);
        Self {
            test: Some(test),
            admin,
            code: code(&path).written().to_owned(),
            stand_in,
            signer,
            running,
            listen,
        }
    }

    /// Returns the program's database bound to `acme`.
    pub(super) fn bound(&self) -> Bound {
        let test = self.test.as_ref().unwrap();
        bound(test.database().clone(), &acme())
    }

    /// Puts `policy` in force in `acme`, each of its files by its name.
    pub(super) async fn is_under(&self, policy: &BTreeMap<String, String>) {
        let store = PostgresStore::new(self.bound());
        keep_policy_files(&store, policy).await.unwrap();
    }

    /// Removes the program's database, which runs on without it.
    pub(super) async fn is_without_its_store(&mut self) {
        self.test.take().unwrap().remove().await.unwrap();
    }

    /// Returns what the issuer says of Grace, whose address it verified, in answer to the request that was `sent` to it, now.
    pub(super) async fn says_of_grace(&self, sent: &Sent) -> Value {
        let store = access_infrastructure::PostgresStore::new(self.bound());
        let unit = PostgresStore::new(self.bound()).begin().await.unwrap();
        let (_, now) = store.now(unit).await.unwrap();
        let now = Timestamp::from(now).as_second();
        let mut claims = self.stand_in.claims();
        claims["sub"] = json!(SUBJECT);
        claims["nonce"] = json!(sent.nonce);
        claims["iat"] = json!(now);
        claims["exp"] = json!(now + 300);
        claims
    }

    /// Has the issuer give a token of `claims` for each code from now on, and returns that token.
    pub(super) fn gives(&self, claims: &Value) -> String {
        let token = self.signer.token(claims);
        self.stand_in.gives(&token);
        token
    }

    /// Returns whom the browser that holds `held` is signed in to `acme` as, by the program's own store.
    pub(super) async fn whom(&self, held: &str) -> Option<ActorId> {
        let (_, secret) = SignInSecret::read_beside(held).unwrap();
        let store = access_infrastructure::PostgresStore::new(self.bound());
        signed_in_as(&store, &secret).await.unwrap()
    }

    /// Stops the program, removes its database, and returns all that it wrote to standard error, and each line of that which says that somebody was not signed in, by its level, its organisation and its case.
    pub(super) async fn told(self) -> (String, Vec<[Value; 3]>) {
        let (exit, answer, errors) = stopped_with_errors(self.running, "TERM");
        if let Some(test) = self.test {
            test.remove().await.unwrap();
        }
        assert_eq!(exit, Some(0), "{answer}");
        let lines = errors.iter().map(|line| logged(line));
        let refused = lines
            .filter(|line| line["event"] == "access.sign_in")
            .map(|line| ["level", "org", "case"].map(|name| line[name].clone()))
            .collect();
        (errors.join("\n"), refused)
    }
}

/// A person's browser: the cookies that it keeps, each by its name.
#[derive(Default)]
pub(super) struct Browser(BTreeMap<String, String>);

impl Browser {
    /// Goes to `path` of `cell`, as a person's browser does from a link of another site and from the issuer's page, and returns what it is answered.
    pub(super) fn goes(&mut self, cell: &Cell, path: &str) -> Answered {
        let elsewhere = [("Sec-Fetch-Site", "cross-site")];
        self.sends(cell, "GET", path, &elsewhere, "")
    }

    /// Sends `body` to `path` of `cell`, as a page of the program's own does.
    pub(super) fn calls(&mut self, cell: &Cell, path: &str, body: &str) -> Answered {
        let ours = [("Sec-Fetch-Site", "same-origin")];
        self.sends(cell, "POST", path, &ours, body)
    }

    /// Sends `method` to `path` of `cell` with `headers`, `body` and the cookies that it keeps, and keeps those that it is given: each only where a browser would, by the opening of its name, and none that has ended.
    pub(super) fn sends(
        &mut self,
        cell: &Cell,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &str,
    ) -> Answered {
        let kept = self.0.iter().map(|(name, value)| format!("{name}={value}"));
        let shown = kept.collect::<Vec<_>>().join("; ");
        let mut headers = headers.to_vec();
        if !shown.is_empty() {
            headers.push(("Cookie", &shown));
        }
        let answered = Answered(answer_text(cell.listen, method, path, &headers, body));
        for given in answered.header("set-cookie") {
            let (pair, attributes) = given.split_once("; ").unwrap();
            let (name, value) = pair.split_once('=').unwrap();
            let attributes: Vec<&str> = attributes.split("; ").collect();
            assert!(name.starts_with("__Host-"), "{given}");
            assert!(attributes.contains(&"Secure") && attributes.contains(&"Path=/"));
            if attributes.contains(&"Max-Age=0") {
                self.0.remove(name);
            } else {
                self.0.insert(name.to_owned(), value.to_owned());
            }
        }
        answered
    }

    /// Keeps `value` under `name`, as a cookie that another program of the same site gave it.
    pub(super) fn keeps(&mut self, name: &str, value: &str) {
        self.0.insert(name.to_owned(), value.to_owned());
    }

    /// Returns the cookie that it keeps under `name`.
    pub(super) fn cookie(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }

    /// Asks to sign in to `acme` by going there, and returns what goes to the issuer.
    pub(super) fn asks(&mut self, cell: &Cell) -> Sent {
        let begun = self.goes(cell, "/v1/login?org=acme");
        Sent::read(begun.location())
    }

    /// Signs Grace in to `acme` for the first time, by the code of her invitation, and returns what it holds of her sign-in.
    pub(super) async fn signs_grace_in(&mut self, cell: &Cell) -> String {
        let code = json!({"organisation": "acme", "code": cell.code}).to_string();
        let (_, begun) = self.calls(cell, LOGIN, &code).json();
        let sent = Sent::read(begun["result"]["address"].as_str().unwrap());
        cell.gives(&cell.says_of_grace(&sent).await);
        self.goes(cell, &sent.back("one"));
        self.cookie(SIGN_IN).unwrap().to_owned()
    }
}

/// What a browser was answered: the whole text of the answer, but for when it was sent.
pub(super) struct Answered(pub(super) String);

impl Answered {
    /// Returns its status.
    pub(super) fn status(&self) -> u16 {
        self.0.split(' ').nth(1).unwrap().parse().unwrap()
    }

    /// Returns its status, and its body as JSON.
    pub(super) fn json(&self) -> (u16, Value) {
        parsed(&self.0)
    }

    /// Returns the value of each header `name`, in their order.
    pub(super) fn header(&self, name: &str) -> Vec<&str> {
        let (head, _) = self.0.split_once("\r\n\r\n").unwrap();
        let lines = head.lines().filter_map(|line| line.split_once(": "));
        lines
            .filter(|(named, _)| *named == name)
            .map(|(_, value)| value)
            .collect()
    }

    /// Returns the address that it sends the browser to, which it does as each answer of these addresses does: so that nothing keeps the answer, and the browser names its address to nobody.
    pub(super) fn location(&self) -> &str {
        assert_eq!(self.status(), 303, "{}", self.0);
        self.is_unshared();
        let [location] = self.header("location")[..] else {
            panic!("An answer sends a browser to one address: {}", self.0);
        };
        location
    }

    /// Asserts that nothing between is to keep the answer, and that the browser is to name its address to nobody.
    pub(super) fn is_unshared(&self) {
        assert_eq!(self.header("cache-control"), ["no-store"]);
        assert_eq!(self.header("referrer-policy"), ["no-referrer"]);
    }
}

/// What a browser takes to the issuer in the address that it is sent to.
pub(super) struct Sent {
    /// The request's state.
    pub(super) state: String,
    /// The request's nonce.
    pub(super) nonce: String,
}

impl Sent {
    /// Reads it from `address`.
    pub(super) fn read(address: &str) -> Self {
        let (_, query) = address.split_once('?').unwrap();
        let named = |name: &str| {
            let mut pairs = query.split('&').filter_map(|pair| pair.split_once('='));
            pairs
                .find(|(named, _)| *named == name)
                .unwrap()
                .1
                .to_owned()
        };
        Self {
            state: named("state"),
            nonce: named("nonce"),
        }
    }

    /// Returns the path, of the program, that the issuer sends the browser back to with `code`, beside what an issuer adds there of its own.
    pub(super) fn back(&self, code: &str) -> String {
        let state = &self.state;
        format!("{BACK}?iss=https%3A%2F%2Fid.example&code={code}&state={state}&session_state=1")
    }
}
