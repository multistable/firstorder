// SPDX-License-Identifier: Apache-2.0
//! A person who comes back from their issuer, signed in: their return judged to be of a request that was asked, once; the issuer asked who they are; and the person admitted, which is their token's claims judged, their binding kept where it is their first time, and their browser's sign-in kept, all in one unit.

use access_domain::sign_in::{
    self, Asked, Claims, Draws, Expected, InvitationCode, NotAdmitted, NotProven, NotReturned,
    Return, Returned, SignIn, SignInSecret, judge,
};
use access_ports::{Failure, Issuer, IssuerCode, NotExchanged, SignIns};
use wire::Refusal;
use wire::access::{IdentityLinked, OrganisationId};
use wire::board::ActorId;

/// The browsers of a cell's organisations, as signing in keeps them: each call is one whole unit of a store that keeps the board's log beside access's rows, begun, written and kept before the call answers, so that no unit is held while an issuer is asked. Access keeps no log, so whoever has both implements it, by access's use case of the same name, and appends the line that [`KeptSignIn::owed`] names in the unit that kept the sign-in.
pub trait Browsers: Send + Sync {
    /// Asks to sign in to `organisation`, as [`ask`](crate::ask) says.
    ///
    /// # Errors
    ///
    /// The failure of [`ask`](crate::ask), and that of beginning or of keeping the unit.
    fn ask(
        &self,
        organisation: &OrganisationId,
        invitation: Option<&InvitationCode>,
        draws: &Draws,
    ) -> impl Future<Output = Result<Result<Asked, Refusal>, Failure>> + Send;

    /// Returns the request that `back` is the return of, once it is judged and its use is kept, as [`returned`](crate::returned) says.
    ///
    /// # Errors
    ///
    /// The failure of [`returned`](crate::returned), and that of beginning the unit.
    fn returned(
        &self,
        back: &Return,
    ) -> impl Future<Output = Result<Result<Returned, NotReturned>, Failure>> + Send;

    /// Admits whom `claims` are said of, as [`admitted`] says, and appends the line that is owed for them.
    ///
    /// # Errors
    ///
    /// The failure of [`admitted`], and that of beginning the unit, of appending the line or of keeping the unit. Where it is the keeping that fails, the person may have been admitted: nobody has the secret of that sign-in, and they ask to sign in anew.
    fn admitted(
        &self,
        claims: Claims,
        expected: &Expected,
        returned: &Returned,
        random: &[u8; 32],
    ) -> impl Future<Output = Result<Result<KeptSignIn, NotSignedIn>, Failure>> + Send;

    /// Signs out the browser that shows `secret`, as [`sign_out`](crate::sign_out) says.
    ///
    /// # Errors
    ///
    /// The failure of [`sign_out`](crate::sign_out), and that of beginning or of keeping the unit.
    fn sign_out(&self, secret: &SignInSecret) -> impl Future<Output = Result<(), Failure>> + Send;
}

/// Why a person who came back from their issuer is not signed in: the first of the four judgements that refused them. The cases are for the program's own record, and what the person is told is for its caller to choose, who tells one thing for every case of [`NotReturned`] and one for every case of [`NotAdmitted`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotSignedIn {
    /// The return is of no request that this browser asked and has not used.
    NotReturned(NotReturned),
    /// The issuer gave nothing that says who the person is.
    NotExchanged(NotExchanged),
    /// What the issuer gave is not for this request, or not enough.
    NotProven(NotProven),
    /// The person is known by their issuer, and is signed in as no member.
    NotAdmitted(NotAdmitted),
}

impl From<NotReturned> for NotSignedIn {
    fn from(refused: NotReturned) -> Self {
        Self::NotReturned(refused)
    }
}

impl From<NotExchanged> for NotSignedIn {
    fn from(refused: NotExchanged) -> Self {
        Self::NotExchanged(refused)
    }
}

impl From<NotProven> for NotSignedIn {
    fn from(refused: NotProven) -> Self {
        Self::NotProven(refused)
    }
}

impl From<NotAdmitted> for NotSignedIn {
    fn from(refused: NotAdmitted) -> Self {
        Self::NotAdmitted(refused)
    }
}

/// A person who is signed in from one browser, once their sign-in is kept: which member they are, the secret for that browser alone, and the line of the log that is owed where it is their first time.
///
/// Only [`admitted`] makes one, once the store has kept the sign-in: no code outside this module can build it, so nobody is told that they are signed in whose sign-in is not kept. Of these two, the first compiles, since it gives back the one that it is given, and the second, which forges another from it by filling in its fields, is refused, since every field is private:
///
/// ```
/// use firstorder_access_application::KeptSignIn;
///
/// fn given(one: KeptSignIn) -> KeptSignIn {
///     one
/// }
/// ```
///
/// ```compile_fail,E0451
/// use firstorder_access_application::KeptSignIn;
///
/// fn given(one: KeptSignIn) -> KeptSignIn {
///     KeptSignIn { ..one }
/// }
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct KeptSignIn {
    /// The member who is signed in.
    member: ActorId,
    /// The secret of their sign-in.
    secret: SignInSecret,
    /// The line that is owed, where it is their first time.
    owed: Option<IdentityLinked>,
}

impl KeptSignIn {
    /// Returns the member who is signed in.
    #[must_use]
    pub const fn member(&self) -> ActorId {
        self.member
    }

    /// Returns the secret of the sign-in, for the browser that the person signed in from and for nothing else: nothing answers it again.
    #[must_use]
    pub const fn secret(&self) -> &SignInSecret {
        &self.secret
    }

    /// Returns the payload of the line of the log that is owed for a member who signed in for the first time, `identity.linked`, which is appended in the unit that kept the sign-in; none for one who was bound already.
    #[must_use]
    pub const fn owed(&self) -> Option<&IdentityLinked> {
        self.owed.as_ref()
    }
}

/// Signs in the person who comes back from their issuer by `back`, which brings `code`, the issuer's, and returns their sign-in, kept, its secret written from `random`, 32 bytes that its caller drew at random; or why they are not signed in.
///
/// The order is what keeps one request from signing somebody in twice. The return is judged first, and its use is kept before anything else is done, so that of two returns of one request at most one goes on. Only then is `issuer` asked, once, with no unit held: it may take seconds to answer, and nothing of the store waits for it. What it says is then judged against `expected`, what this cell expects of its tokens, and the person is admitted, in a unit of its own.
///
/// # Errors
///
/// The failure of each of the two calls on `browsers`. The request is used by then, unless it is the first that failed: the person asks to sign in anew.
pub async fn returning<B: Browsers, I: Issuer>(
    browsers: &B,
    issuer: &I,
    expected: &Expected,
    back: &Return,
    code: &IssuerCode,
    random: &[u8; 32],
) -> Result<Result<KeptSignIn, NotSignedIn>, Failure> {
    let returned = match browsers.returned(back).await? {
        Ok(returned) => returned,
        Err(refused) => return Ok(Err(refused.into())),
    };
    let claims = match issuer.exchange(code, &returned.request().verifier).await {
        Ok(claims) => claims,
        Err(refused) => return Ok(Err(refused.into())),
    };
    browsers.admitted(claims, expected, &returned, random).await
}

/// Admits the person whom `claims` are said of, for the request that `returned` holds, in `unit`, a unit of the board's store that its caller began: judges the claims against `expected`, at the unit's time; finds which member the person is, as the domain's judgement says; keeps the binding of a member who signs in for the first time, in place of their invitation; and keeps the sign-in of the browser that they came back by, whose secret is written from `random`, 32 bytes that its caller drew at random. The members are read under the tokens' lock, so that of two who first sign in as one member at once the second is judged on what the first kept.
///
/// It is the one use case that signs anybody in, and it keeps what it answers: the domain's own judgement of who is admitted, which keeps nothing, is published by no name here. Of these two, the first compiles, and the second, which asks for that judgement, does not:
///
/// ```
/// use firstorder_access_application::admitted;
/// ```
///
/// ```compile_fail,E0432
/// use firstorder_access_application::admit;
/// ```
///
/// # Errors
///
/// [`Failure::Misused`] where the request names another organisation than the store's; and the store's failure, as each of its calls says. The unit is then dropped, as where nobody is admitted, and keeps nothing.
pub async fn admitted<S: SignIns>(
    store: &S,
    unit: S::Unit,
    claims: Claims,
    expected: &Expected,
    returned: &Returned,
    random: &[u8; 32],
) -> Result<Result<(S::Unit, KeptSignIn), NotSignedIn>, Failure> {
    if !store.is_of(&returned.request().organisation) {
        return Err(Failure::Misused(
            "The request to sign in names another organisation than the store's: a person signs in to the organisation that they asked to sign in to.",
        ));
    }
    let unit = store.lock_tokens(unit).await?;
    let (unit, now) = store.now(unit).await?;
    let proven = match judge(claims, expected, returned, now) {
        Ok(proven) => proven,
        Err(refused) => return Ok(Err(refused.into())),
    };
    let (unit, members) = store
        .signing_in(unit, proven.identity(), proven.verified())
        .await?;
    let admitted = match sign_in::admit(&proven, returned, &members, now) {
        Ok(admitted) => admitted,
        Err(refused) => return Ok(Err(refused.into())),
    };
    let unit = match admitted.first() {
        Some((bound, _)) => store.keep_binding(unit, admitted.member(), bound).await?,
        None => unit,
    };
    let (sign_in, secret) = SignIn::made(random, &admitted);
    let unit = store.keep_sign_in(unit, &sign_in).await?;
    let kept = KeptSignIn {
        member: admitted.member(),
        secret,
        owed: admitted.first().map(|(_, owed)| owed.clone()),
    };
    Ok(Ok((unit, kept)))
}
