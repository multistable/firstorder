// SPDX-License-Identifier: Apache-2.0
//! The login to a database by a token in the place of a password: the workload's credentials, asked again each time that a token is signed; the token, signed for the address's host, port and user and for the region that the environment names; and why a command that logs in so was refused. The database's crate asks for the first token before it connects, and for a new one every five minutes, for the connections that it opens from then on.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use aws::{Chain, Credentials, Https, Login, NoCredentials, Region, Token, Unsigned};
use cli::Refused;
use jiff::Timestamp;
use pg::{Address, NoPassword, Password, PasswordSource, Unopened};
use serde_json::Value;
use tokio::time::timeout;
use tracing::Dispatch;
use tracing::dispatcher::with_default;
use wire::Code;

use super::Opener;
use crate::refusals::unopened;

/// The variables of the program's environment that name the region that the database stands in, in the order in which they are read: the first that is set is taken. The cloud sets both for a workload that it gives an identity.
pub(crate) const REGION_VARIABLES: [&str; 2] = ["AWS_REGION", "AWS_DEFAULT_REGION"];

/// How long one ask for the workload's credentials may take, over every place that the chain looks in, so that a place that never answers neither holds a start nor lets the last token run out.
const BOUND: Duration = Duration::from_secs(10);

/// No token, since the workload has no identity.
const MISSING: NoPassword = NoPassword {
    code: "no_credentials",
};

/// No token, since what was asked for the workload's credentials did not give them in time, or at all.
const FAILED: NoPassword = NoPassword {
    code: "credentials_failed",
};

/// No token, since the signer refused the login.
const UNSIGNED: NoPassword = NoPassword { code: "unsigned" };

/// What an ask for a workload's credentials gives, once it is waited for.
type Given<'a> = Pin<Box<dyn Future<Output = Result<Credentials, NoCredentials>> + Send + 'a>>;

/// Who gives the workload's credentials: a port, since they stand outside the program, and a test gives its own.
pub(crate) trait Identity: Send + Sync {
    /// Returns the credentials that the workload has now, for a service in `region`.
    ///
    /// # Errors
    ///
    /// [`NoCredentials`] where there are none, or what was asked did not give them.
    fn credentials<'a>(&'a self, region: &'a Region) -> Given<'a>;
}

/// The identity that the cloud gives the workload that the program is, found where it runs. Each ask looks again from the start and keeps nothing, so that credentials that end, or that are changed, are never signed with after.
pub(crate) struct Workload;

impl Identity for Workload {
    fn credentials<'a>(&'a self, region: &'a Region) -> Given<'a> {
        Box::pin(async move {
            Chain::of_the_workload(region, &Https::of_the_system())
                .await
                .credentials()
                .await
        })
    }
}

/// The source of a database's password that signs a token at each ask, with the credentials that the workload has then and at the time that the program's clock says.
pub(super) struct TokenSource {
    /// What each token is signed for.
    login: Login,
    /// The region that the database stands in.
    region: Region,
    /// Who gives the credentials.
    identity: Arc<dyn Identity>,
    /// The program's clock.
    clock: fn() -> Timestamp,
}

impl PasswordSource for TokenSource {
    async fn password(&self) -> Result<Password, NoPassword> {
        let credentials = timeout(BOUND, self.identity.credentials(&self.region))
            .await
            .unwrap_or(Err(NoCredentials::Failed))
            .map_err(|why| match why {
                NoCredentials::Missing => MISSING,
                NoCredentials::Failed => FAILED,
            })?;
        // The signer writes what it signs in a line at `trace`, and the credentials' session token is in it, so it signs with no logger.
        let signed = with_default(&Dispatch::none(), || {
            Token::sign(&self.login, &credentials, (self.clock)())
        });
        let token = signed.map_err(|Unsigned| UNSIGNED)?;
        Ok(Password::new(token.reveal().to_owned()))
    }
}

impl Opener {
    /// Returns the source of the tokens that log in at `address`, for `command`.
    ///
    /// # Errors
    ///
    /// `usage` where the environment names no region, or `address` no host that a token can be signed for.
    pub(super) fn source(
        &self,
        address: &Address,
        command: &str,
    ) -> Result<TokenSource, Box<Refused>> {
        let refused = |why: &str, fix: &str| refused(why, fix, address, command);
        let region = self.region().map_err(|why| {
            let [first, _] = REGION_VARIABLES;
            refused(
                &why,
                &format!(
                    "Set `{first}`, in the environment of the command, to the region of AWS that the database stands in, as `eu-west-2`."
                ),
            )
        })?;
        let pg::Login { host, port, user } = address
            .login()
            .map_err(|why| refused(&why.to_string(), why.fix()))?;
        let login = Login::new(&host, port, &user, region.clone()).map_err(|why| {
            refused(
                &why.to_string(),
                "Name the server in the database's address by the name of its host.",
            )
        })?;
        Ok(TokenSource {
            login,
            region,
            identity: Arc::clone(&self.identity),
            clock: self.clock,
        })
    }

    /// Returns the region that the first of [`REGION_VARIABLES`] that is set names, an empty one being read as one that is not set.
    ///
    /// # Errors
    ///
    /// Why there is none, a sentence that names the variables and never says what one holds.
    fn region(&self) -> Result<Region, String> {
        let [first, second] = REGION_VARIABLES;
        let mut set = REGION_VARIABLES
            .iter()
            .zip(&self.regions)
            .filter_map(|(name, value)| Some((name, value.as_ref()?)))
            .filter(|(_, value)| !value.is_empty());
        let (name, value) = set.next().ok_or_else(|| {
            format!(
                "A token is signed for the region that the database stands in, and neither `{first}` nor `{second}` names one."
            )
        })?;
        value
            .to_str()
            .and_then(|text| Region::read(text).ok())
            .ok_or_else(|| format!("`{name}` holds no region of AWS, as `eu-west-2` is one."))
    }
}

/// Reads why the database at `address` was not opened for `command` by a token: an address that checks no server, a workload with no identity, and a login that cannot be signed, `usage`, each with what mends it; credentials that were not given, `away`, since the same line may pass later; a server that refused the login with a code of Postgres's, `usage`, with what such a server asks of a login by a token; and any other failure as [`unopened`] reads it, for a login by a password.
pub(super) fn unasked(why: Unopened, address: &Address, command: &str) -> Box<Refused> {
    let refused = |why: &str, fix: &str| refused(why, fix, address, command);
    match why {
        Unopened::Unchecked => refused(
            &Unopened::Unchecked.to_string(),
            "Give the address `sslmode=verify-full` and, as `sslrootcert`, the file of the certificate of the authority that signed the server's.",
        ),
        Unopened::NoPassword(MISSING) => refused(
            &NoCredentials::Missing.to_string(),
            "Run the command as a workload that the cloud gives an identity, as it does a pod whose service account has a role, or leave `--database-login` out to log in by a password.",
        ),
        Unopened::NoPassword(UNSIGNED) => refused(
            &Unsigned.to_string(),
            "See that the address's user is the name of a role of the database, and that this machine's clock is right.",
        ),
        // Every other code is of credentials that were asked for and did not come, the crate's own for an ask that took too long among them.
        Unopened::NoPassword(NoPassword { code: _ }) => Refused::new(
            Code::Away,
            &format!(
                "The database at `{address}` was not opened. {}",
                NoCredentials::Failed
            ),
            &format!(
                "Run `{command}` again. Where it is refused so again, see that what gives the workload its credentials answers where the command runs, and that the workload may take the role that it is given."
            ),
        )
        .told([("database", Value::from(address.to_string()))]),
        Unopened::Failed(pg::Failure::Reported {
            code: Some(code),
            words: _,
        }) => refused(
            &format!("Its server refused a login by a token, with `{code}`."),
            "See that the server lets the address's user log in by a token, as a member of `rds_iam` does; that the workload's identity may connect as that user, by the right `rds-db:connect`; that the region that the environment names is the database's own; that this machine's clock is right; and that the server holds the database that the address names.",
        )
        .told([
            ("database", Value::from(address.to_string())),
            ("postgres_code", Value::from(code)),
        ]),
        Unopened::Failed(failure) => unopened(&failure, address, command),
    }
}

/// The refusal `usage` of a login by a token to the database at `address`, which `command` asked for, saying `why`, with `fix`, each a sentence of the program's own.
fn refused(why: &str, fix: &str, address: &Address, command: &str) -> Box<Refused> {
    Refused::usage(
        &format!("The database at `{address}` was not opened. {why}"),
        &format!("{fix} Then run `{command}` again."),
    )
    .told([("database", Value::from(address.to_string()))])
}

#[cfg(test)]
mod tests;
