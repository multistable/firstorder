// SPDX-License-Identifier: Apache-2.0
//! Whose an installation is, asked of GitHub: the code that a person's browser brought back is exchanged for the person's token, and by that token GitHub is asked for the installations that it lists for them, and then for who they are, or for what they are in the organisation.
//!
//! GitHub lists for a person each installation of which they may read one repository, so that being listed proves no ownership, and the account is asked about by itself. What a person is in an organisation GitHub tells the app only where the organisation lets the app read its members: `GitHubExchange::membership` is the one place of the program that asks with that right.
//!
//! GitHub refuses an exchange with a success, whose body names an `error`, and any other question with a status. What it wrote is read into ours here, and goes no further.

use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use bytes::Bytes;
use form_urlencoded::Serializer;
use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use http::{HeaderMap, HeaderValue, StatusCode};
use landing_domain::{
    AccountId, AccountSort, Covers, InstallationAccount, InstallationId, Membership,
    MembershipRole, MembershipState,
};
use landing_ports::{Exchange, Failed, ForgeCode, Owned, Unowned};
use outward::{Answer, Called, Outward, Question, Redirects, called};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use wire::landing::Login;

use crate::Unbuilt;
use crate::failure::{Unanswered, succeeded};
use crate::github::{GREATEST, asked_at, bearer, headers};
use crate::proof::AppClient;

/// The address of GitHub's own site, where a code is exchanged.
pub const SITE: &str = "https://github.com";

/// How long GitHub has for each question, to the last byte of its answer: 10 seconds, so that the most that one exchange asks, seven questions, take 70.
const LONGEST: Duration = Duration::from_secs(10);

/// How many installations a page of the list holds: the most that GitHub gives.
const A_PAGE: u32 = 100;

/// How many pages of the list are read at the most, so that a list that never ends ends the asking. An installation past them is one that is not listed.
const MOST_PAGES: u32 = 5;

/// A success that the adapter cannot read: GitHub may have taken the code by it, to whichever question it is.
const UNREADABLE: Unowned = Unowned::Spent(Failed::Unreadable);

/// The client secret (of the app), which shows GitHub, beside the client id, that it is the program that exchanges a code. Its `Debug` writes nothing of it.
pub struct ClientSecret(String);

impl ClientSecret {
    /// Returns the client secret that `text` is, or none where it is empty or holds anything but the visible characters of ASCII, a space and a line's end among it, as a file that it was read from may end with: GitHub would refuse every exchange that holds one.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        let visible = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic());
        visible.then(|| Self(text.to_owned()))
    }
}

impl Debug for ClientSecret {
    /// Writes the type, and nothing of the secret.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("ClientSecret(…)")
    }
}

/// The person's token, as the one header that it is ever written in, which is marked as one that nothing writes. It lives in one exchange, and its `Debug` writes nothing of it.
struct PersonToken(HeaderValue);

impl PersonToken {
    /// Returns the token that `text` is, or none where it is empty or holds anything but the visible characters of ASCII. GitHub gives tokens of more than one form, so nothing is asked of how it begins.
    fn read(text: &str) -> Option<Self> {
        let visible = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_graphic());
        visible.then(|| bearer(text)).flatten().map(Self)
    }
}

impl Debug for PersonToken {
    /// Writes the type, and nothing of the token.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("PersonToken(…)")
    }
}

/// The exchange (of a code) at GitHub, for the program's app. It keeps no code and no token.
pub struct GitHubExchange {
    /// What asks.
    outward: Outward,
    /// The address of the site, with no `/` at its end.
    site: String,
    /// The address of the REST API, with no `/` at its end.
    address: String,
    /// The app's client id.
    client: AppClient,
    /// The app's client secret.
    secret: ClientSecret,
}

impl GitHubExchange {
    /// Returns the exchange of the app whose client id is `client` and whose client secret is `secret`, asked for by `outward`: a code is exchanged at `site`, [`SITE`] for GitHub itself, and the rest is asked at `address`, [`ADDRESS`](crate::ADDRESS) for GitHub itself.
    ///
    /// # Errors
    ///
    /// [`Unbuilt::Address`] where either address may not be asked, as [`GitHub::new`](crate::GitHub::new) says.
    pub fn new(
        outward: Outward,
        site: &str,
        address: &str,
        client: AppClient,
        secret: ClientSecret,
    ) -> Result<Self, Unbuilt> {
        Ok(Self {
            outward,
            site: asked_at(site)?,
            address: asked_at(address)?,
            client,
            secret,
        })
    }

    /// Exchanges `code` for the person's token.
    async fn token(&self, code: &ForgeCode) -> Result<PersonToken, Unowned> {
        let form = Serializer::new(String::new())
            .extend_pairs([
                ("client_id", self.client.as_str()),
                ("client_secret", &self.secret.0),
                ("code", code.reveal()),
            ])
            .finish();
        let mut headers = headers();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        let answer = self
            .ask(
                called!(POST, "/login/oauth/access_token"),
                &format!("{}/login/oauth/access_token", self.site),
                headers,
                form.into(),
            )
            .await;
        parsed::<Exchanged>(&taken(answer)?)?.token()
    }

    /// Returns the installation `installation` as GitHub lists it for the person whose token is `token`. Each page says how many the whole list holds, by which the last one is known.
    async fn listed(
        &self,
        token: &PersonToken,
        installation: InstallationId,
    ) -> Result<Listed, Unowned> {
        for page in 1..=MOST_PAGES {
            let path = format!("/user/installations?per_page={A_PAGE}&page={page}");
            let answer = self
                .get(called!(GET, "/user/installations"), &path, token)
                .await;
            let list: Page = read(answer)?;
            let mut each = list.installations.into_iter();
            if let Some(found) = each.find(|one| one.id == installation.get()) {
                return Ok(found);
            }
            if u64::from(page * A_PAGE) >= list.total_count {
                break;
            }
        }
        Err(Unowned::NotListed)
    }

    /// Returns the number of the person whose token is `token`.
    async fn person(&self, token: &PersonToken) -> Result<AccountId, Unowned> {
        let answer = self.get(called!(GET, "/user"), "/user", token).await;
        let person: Numbered = read(answer)?;
        Ok(AccountId::numbered(person.id))
    }

    /// Returns what the person whose token is `token` is in `organisation`.
    ///
    /// GitHub says that it knows no such membership of a person who is none of the organisation's; and it forbids the question where the organisation does not let the app read its members, or has its people sign in by itself first and this person has not, which says nothing of the person. A limit, which it may say by the same status, is told from that, as of any answer.
    async fn membership(
        &self,
        token: &PersonToken,
        organisation: &Login,
    ) -> Result<Membership, Unowned> {
        let path = format!("/user/memberships/orgs/{organisation}");
        let called = called!(GET, "/user/memberships/orgs/{org}");
        let answer = self.get(called, &path, token).await;
        let status = answer.as_ref().ok().map(|answer| answer.status);
        let answer = succeeded(answer).map_err(|unanswered| {
            let limited_or_away = Failed::of(&unanswered.failure()).is_some();
            match status {
                Some(StatusCode::FORBIDDEN) if !limited_or_away => Unowned::MembersUnread,
                Some(StatusCode::NOT_FOUND) => Unowned::NotTheirs,
                _ => Unowned::Spent(failed(&unanswered)),
            }
        })?;
        let held: Held = parsed(&answer)?;
        Ok(held.membership())
    }

    /// Asks the REST API `called` at `path`, as the person whose token is `token`.
    async fn get(
        &self,
        called: Called,
        path: &str,
        token: &PersonToken,
    ) -> Result<Answer, outward::Unanswered> {
        let mut headers = headers();
        headers.insert(AUTHORIZATION, token.0.clone());
        let address = format!("{}{path}", self.address);
        self.ask(called, &address, headers, Bytes::new()).await
    }

    /// Asks `called` at `address` with `headers` and `body`, once. No question is led on elsewhere, since each holds what opens the person's account or the app.
    async fn ask(
        &self,
        called: Called,
        address: &str,
        headers: HeaderMap,
        body: Bytes,
    ) -> Result<Answer, outward::Unanswered> {
        let address = address.parse().map_err(|_| outward::Unanswered::Address)?;
        let question = Question {
            called,
            address,
            headers,
            body,
            longest: LONGEST,
            greatest: GREATEST,
            redirects: Redirects::None,
        };
        self.outward.ask(question).await
    }
}

impl Exchange for GitHubExchange {
    /// Asks for the token, then for the list, and only of an installation that is listed for whose its account is, by the one question that its sort needs.
    async fn exchange(
        &self,
        code: &ForgeCode,
        installation: InstallationId,
    ) -> Result<Owned, Unowned> {
        let token = self.token(code).await?;
        let owned = self.listed(&token, installation).await?.read()?;
        let account = &owned.account;
        let theirs = match account.sort {
            AccountSort::Person => account.is_own_of(self.person(&token).await?),
            AccountSort::Organisation => {
                account.is_owned_by(self.membership(&token, &account.name).await?)
            }
        };
        if theirs {
            Ok(owned)
        } else {
            Err(Unowned::NotTheirs)
        }
    }
}

/// GitHub's answer to an exchange: a token, or the error that says why there is none. Where the app's tokens end it gives what renews one beside it, which has no field here, since nothing renews one.
#[derive(Deserialize)]
struct Exchanged {
    /// The person's token.
    access_token: Option<String>,
    /// GitHub's word for why it gave none.
    error: Option<String>,
}

impl Exchanged {
    /// Returns the token, or what the error means. One that GitHub's documentation of an exchange does not name cannot be read.
    fn token(self) -> Result<PersonToken, Unowned> {
        match self.error.as_deref() {
            None => self
                .access_token
                .and_then(|text| PersonToken::read(&text))
                .ok_or(UNREADABLE),
            Some("bad_verification_code") => Err(Unowned::Lost),
            Some("unverified_user_email") => Err(Unowned::Unverified),
            Some("incorrect_client_credentials" | "redirect_uri_mismatch") => {
                Err(Unowned::Misconfigured)
            }
            Some(_) => Err(UNREADABLE),
        }
    }
}

/// A page of the installations that GitHub lists for a person.
#[derive(Deserialize)]
struct Page {
    /// How many the whole list holds.
    total_count: u64,
    /// Those of this page.
    installations: Vec<Listed>,
}

/// An installation as GitHub lists it.
#[derive(Deserialize)]
struct Listed {
    /// Its number.
    id: u64,
    /// Its account.
    account: Option<Account>,
    /// GitHub's word for which repositories it covers.
    repository_selection: Option<String>,
}

/// The account of an installation, as GitHub writes it. An enterprise, which GitHub lets an app be installed on too, has neither of the last two.
#[derive(Deserialize)]
struct Account {
    /// Its number.
    id: u64,
    /// Its name.
    login: Option<String>,
    /// GitHub's word for its sort.
    #[serde(rename = "type")]
    sort: Option<String>,
}

impl Listed {
    /// Returns the installation in the program's words, as one whose account is owned, which is still to be asked. An account of another sort than a person's or an organisation's is nobody's that could be asked about.
    fn read(self) -> Result<Owned, Unowned> {
        let covers = match self.repository_selection.as_deref() {
            Some("all") => Covers::All,
            Some("selected") => Covers::Chosen,
            _ => return Err(UNREADABLE),
        };
        let account = self.account.ok_or(Unowned::NotTheirs)?;
        let sort = match account.sort.as_deref() {
            Some("User") => AccountSort::Person,
            Some("Organization") => AccountSort::Organisation,
            _ => return Err(Unowned::NotTheirs),
        };
        // The name is written into the path of a question, so it holds nothing but what a name on GitHub may.
        let name = account.login.filter(|name| {
            name.chars()
                .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character))
        });
        let name = name.and_then(|name| Login::try_from(name).ok());
        let account = InstallationAccount {
            id: AccountId::numbered(account.id),
            name: name.ok_or(UNREADABLE)?,
            sort,
        };
        Ok(Owned { account, covers })
    }
}

/// A person or an organisation, of whom only the number is read.
#[derive(Deserialize)]
struct Numbered {
    /// Its number.
    id: u64,
}

/// What GitHub says that a person is in an organisation.
#[derive(Deserialize)]
struct Held {
    /// GitHub's word for whether the membership stands.
    state: String,
    /// GitHub's word for the person's role.
    role: String,
    /// The organisation.
    organization: Numbered,
}

impl Held {
    /// Returns the membership in the program's words. A word of GitHub's that the program does not know makes no owner.
    fn membership(&self) -> Membership {
        Membership {
            organisation: AccountId::numbered(self.organization.id),
            state: match self.state.as_str() {
                "active" => MembershipState::Active,
                _ => MembershipState::Inactive,
            },
            role: match self.role.as_str() {
                "admin" => MembershipRole::Owner,
                _ => MembershipRole::Lesser,
            },
        }
    }
}

/// Returns `answer`, GitHub's to the question that holds the code, where it is a success; and else why there is none, with whether the code is spent.
///
/// GitHub took no code that it was not sent, as where no connection to it was made, nor one that it answered with a status that is no success. Where a connection broke before the whole answer came, or none came in time, it may have taken the code. No token was shown yet, so that it refuses this question, or says that it holds nothing there, can only be of the app that asks: either is told as what whoever runs the program has to mend.
fn taken(answer: Result<Answer, outward::Unanswered>) -> Result<Answer, Unowned> {
    let (status, left): (Option<StatusCode>, fn(Failed) -> Unowned) = match &answer {
        Ok(answer) => (Some(answer.status), Unowned::Failed),
        Err(outward::Unanswered::TooLong { status, headers: _ }) if status.is_success() => {
            (None, Unowned::Spent)
        }
        Err(outward::Unanswered::TooLong { status, headers: _ }) => {
            (Some(*status), Unowned::Failed)
        }
        Err(
            outward::Unanswered::Address
            | outward::Unanswered::Unconnected
            | outward::Unanswered::Unbelieved,
        ) => (None, Unowned::Failed),
        Err(outward::Unanswered::Late | outward::Unanswered::Unreachable) => (None, Unowned::Spent),
    };
    succeeded(answer).map_err(|unanswered| match status {
        Some(StatusCode::UNAUTHORIZED | StatusCode::NOT_FOUND) => Unowned::Misconfigured,
        _ => left(failed(&unanswered)),
    })
}

/// Returns what `answer` holds, GitHub's to a question that the person's token is shown with, where it is a success that reads as a `T`: the code is spent by then, whatever it is.
fn read<T: DeserializeOwned>(answer: Result<Answer, outward::Unanswered>) -> Result<T, Unowned> {
    let answer = succeeded(answer).map_err(|unanswered| Unowned::Spent(failed(&unanswered)))?;
    parsed(&answer)
}

/// Returns what the body of `answer` holds. Nothing of a body that does not read is kept, since it may hold the token.
fn parsed<T: DeserializeOwned>(answer: &Answer) -> Result<T, Unowned> {
    serde_json::from_slice(&answer.body).map_err(|_| UNREADABLE)
}

/// Returns the failure of a question to which GitHub gave nothing. Where it says that it holds no such thing, or forbids it, that is no answer that the adapter can read, since each question but that of a membership asks for what every person has.
fn failed(unanswered: &Unanswered) -> Failed {
    Failed::of(&unanswered.failure()).unwrap_or(Failed::Unreadable)
}

#[cfg(test)]
mod tests {
    //! What no caller can show, since the person's token is given to none: that no form writes it.

    use http::HeaderMap;
    use http::header::AUTHORIZATION;

    use super::PersonToken;

    /// The person's token is written by no `Debug`, of its own or of the headers that it stands in.
    ///
    /// Scenario: a made-up token is read, and put among the headers of a question.
    ///
    /// Expected behavior:
    /// - the token's `Debug` is `PersonToken(…)`;
    /// - the headers' is `{"authorization": Sensitive}`, and nothing of the token.
    #[test]
    fn a_persons_token_is_written_by_no_debug() {
        let token = PersonToken::read("made-up-token-of-a-person").unwrap();
        let headers = HeaderMap::from_iter([(AUTHORIZATION, token.0.clone())]);

        assert!(format!("{token:?}") == "PersonToken(…)", "it is written");
        assert!(
            format!("{headers:?}") == r#"{"authorization": Sensitive}"#,
            "its header is written"
        );
    }
}
