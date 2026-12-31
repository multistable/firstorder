// SPDX-License-Identifier: Apache-2.0
//! A person signed in from a browser, on the board's side: each whole unit of the board's store in which access's use cases of signing in write, and the line of the log that a member's first sign-in is owed, appended in the unit that keeps it.

use access_application::{
    Asked, Browsers, Claims, Draws, Expected, InvitationCode, KeptSignIn, NotReturned, NotSignedIn,
    Return, Returned, SignInSecret, SignIns, admitted, ask, returned, sign_out,
};
use board_ports::{Failure, Line, Store};
use wire::Refusal;
use wire::access::{IdentityLinked, OrganisationId};
use wire::board::Via;
use wire::log::Event;

use crate::policy::none_kept;

/// The two stores of one organisation that signing in from a browser writes in, the board's, which begins each unit, and access's, which shares it: what access's use cases of signing in take as their [`Browsers`].
#[derive(Clone, Debug)]
pub struct BrowserParts<S, A> {
    /// The board's store.
    pub board: S,
    /// Access's store.
    pub access: A,
}

impl<S, A> Browsers for BrowserParts<S, A>
where
    S: Store,
    A: SignIns<Unit = S::Unit>,
{
    async fn ask(
        &self,
        organisation: &OrganisationId,
        invitation: Option<&InvitationCode>,
        draws: &Draws,
    ) -> Result<Result<Asked, Refusal>, access_application::Failure> {
        let unit = self.board.begin().await.map_err(board_failed)?;
        let (unit, asked) = match ask(&self.access, unit, organisation, invitation, draws).await? {
            Ok(asked) => asked,
            Err(refusal) => return Ok(Err(refusal)),
        };
        self.board.finish(unit).await.map_err(board_failed)?;
        Ok(Ok(asked))
    }

    /// Access's use case finishes the unit itself, since the use of the request is kept whatever comes of the return.
    async fn returned(
        &self,
        back: &Return,
    ) -> Result<Result<Returned, NotReturned>, access_application::Failure> {
        let unit = self.board.begin().await.map_err(board_failed)?;
        returned(&self.access, unit, back).await
    }

    /// Access's sign-in finishes the unit itself, once the line that it owes is appended, since only that makes it one that is kept.
    async fn admitted(
        &self,
        claims: Claims,
        expected: &Expected,
        returned: &Returned,
        random: &[u8; 32],
    ) -> Result<Result<KeptSignIn, NotSignedIn>, access_application::Failure> {
        let unit = self.board.begin().await.map_err(board_failed)?;
        let judged = admitted(&self.access, unit, claims, expected, returned, random).await?;
        let (unit, unkept) = match judged {
            Ok(written) => written,
            Err(refused) => return Ok(Err(refused)),
        };
        let unit = match unkept.owed() {
            Some(owed) => append(&self.board, unit, owed)
                .await
                .map_err(board_failed)?,
            None => unit,
        };
        unkept.keep(&self.access, unit).await.map(Ok)
    }

    async fn sign_out(&self, secret: &SignInSecret) -> Result<(), access_application::Failure> {
        let unit = self.board.begin().await.map_err(board_failed)?;
        let unit = sign_out(&self.access, unit, secret).await?;
        self.board.finish(unit).await.map_err(board_failed)
    }
}

/// Appends the line that says that a member is bound, `owed` its payload, to the log of `board` in `unit`, and hands the unit back. The member did it, from the page, and the line names no card. No policy judged it, so it names the last one kept, as each line names the one in force as it was written.
///
/// # Errors
///
/// [`Failure::Corrupt`] where the store keeps no policy; and the store's failure, as each of its calls says.
async fn append<S: Store>(
    board: &S,
    unit: S::Unit,
    owed: &IdentityLinked,
) -> Result<S::Unit, Failure> {
    let (unit, last) = board.policy(unit).await?;
    let policy = last.ok_or_else(none_kept)?.number;
    let (unit, _) = board.now(unit).await?;
    let line = Line {
        card: None,
        event: Event::IdentityLinked(owed.clone()),
        actor: owed.member,
        via: Via::Page,
        policy,
        cause: None,
    };
    let (unit, _) = board.append(unit, &[line]).await?;
    Ok(unit)
}

/// Returns what `failure`, of the board's store, is to whoever signs in, as access's case of the same meaning: a unit that another raced may be begun again, as one that was given no lock.
fn board_failed(failure: Failure) -> access_application::Failure {
    match failure {
        Failure::Busy(_) | Failure::Raced => access_application::Failure::Busy,
        Failure::Lost => access_application::Failure::Lost,
        Failure::Misused(sentence) => access_application::Failure::Misused(sentence),
        Failure::Unread(sentence) | Failure::Corrupt(sentence) => {
            access_application::Failure::Corrupt(sentence)
        }
    }
}
