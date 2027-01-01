// SPDX-License-Identifier: Apache-2.0
//! A person who comes back from their issuer: admitted once for one request, their sign-in kept before they are told of it, and not at all where their return, their issuer, their token or their invitation says no. The issuer is one that a test answers for, and the browsers' units are the store's own, by the database's clock.

use std::future::ready;
use std::sync::Mutex;

use access_domain::sign_in::{Binding, Invitation, Verifier};
use access_infrastructure::testing::Empty;
use access_ports::suite::{Stores as _, code, identity, invited};
use access_ports::{Away, SignInAddress, Store as _};
use firstorder_access_application::{
    Asked, Browsers, Claims, Draws, Expected, Failure, InvitationCode, Issuer, IssuerCode,
    KeptSignIn, NotAdmitted, NotExchanged, NotOpened, NotProven, NotReturned, NotSignedIn, Once,
    OpeningCode, RequestState, Return, Returned, SignInSecret, admitted, ask, opened, returned,
    returning, sign_out,
};
use wire::access::OrganisationId;

use super::{begun, clock, draws, known, own};
use crate::given::{actor, ours};
use crate::people::{NOBODY, people};
use crate::sign_in::{claims, expected, standing};

/// The browsers of the tests' organisation: each call in a unit of its own, by the database's clock. No log stands beside access's rows here, so nobody appends the line that is owed.
pub(super) struct Here<'a>(pub(super) &'a Empty);

impl Browsers for Here<'_> {
    async fn ask(
        &self,
        organisation: &OrganisationId,
        invitation: Option<&InvitationCode>,
        draws: &Draws,
    ) -> Result<Asked, Failure> {
        let (store, unit) = (self.0.store_of(&ours()), begun(self.0).await);
        let (unit, asked) = ask(&store, unit, organisation, invitation, draws).await?;
        store.finish(unit).await?;
        Ok(asked)
    }

    async fn returned(&self, back: &Return) -> Result<Result<Returned, NotReturned>, Failure> {
        returned(&self.0.store_of(&ours()), begun(self.0).await, back).await
    }

    async fn admitted(
        &self,
        claims: Claims,
        expected: &Expected,
        returned: &Returned,
        random: &[u8; 32],
    ) -> Result<Result<KeptSignIn, NotSignedIn>, Failure> {
        let (store, unit) = (self.0.store_of(&ours()), begun(self.0).await);
        let judged = admitted(&store, unit, claims, expected, returned, random).await?;
        let (unit, unkept) = match judged {
            Ok(written) => written,
            Err(refused) => return Ok(Err(refused)),
        };
        unkept.keep(&store, unit).await.map(Ok)
    }

    async fn opened(
        &self,
        once: &Once,
        code: &OpeningCode,
        random: &[u8; 32],
    ) -> Result<Result<KeptSignIn, NotOpened>, Failure> {
        let (store, unit) = (self.0.store_of(&ours()), begun(self.0).await);
        match opened(&store, unit, once, code, random).await? {
            Ok((unit, unkept)) => unkept.keep(&store, unit).await.map(Ok),
            Err(refused) => Ok(Err(refused)),
        }
    }

    async fn sign_out(&self, secret: &SignInSecret) -> Result<(), Failure> {
        let store = self.0.store_of(&ours());
        let unit = sign_out(&store, begun(self.0).await, secret).await?;
        store.finish(unit).await
    }
}

/// What one exchange brought the issuer that a test answers for: the code, the verifier, and what the return that came again meanwhile was refused for, where one came.
type Exchanged = (String, String, Option<NotReturned>);

/// An issuer that a test answers for: it says the same for each code, and keeps what each exchange brought it.
pub(super) struct Says<'a> {
    /// What it says.
    told: Result<Claims, NotExchanged>,
    /// The browsers, and the return that comes to them again while a code is exchanged.
    again: Option<(Here<'a>, Return)>,
    /// What each exchange brought it, in order.
    exchanged: Mutex<Vec<Exchanged>>,
}

impl<'a> Says<'a> {
    /// Returns the issuer that says `told`.
    pub(super) const fn new(told: Result<Claims, NotExchanged>) -> Self {
        Self {
            told,
            again: None,
            exchanged: Mutex::new(Vec::new()),
        }
    }

    /// Returns the issuer, by which `back` comes to `browsers` again while a code is exchanged.
    fn while_again(self, browsers: Here<'a>, back: Return) -> Self {
        Self {
            again: Some((browsers, back)),
            ..self
        }
    }

    /// Returns what each exchange brought it, in order.
    fn exchanged(&self) -> Vec<Exchanged> {
        self.exchanged.lock().unwrap().clone()
    }
}

impl Issuer for Says<'_> {
    /// Sends no browser anywhere: what these tests ask begins at the return.
    fn begin(&self, _: &Asked) -> impl Future<Output = Result<SignInAddress, Away>> + Send {
        ready(Err(Away::Unreachable))
    }

    async fn exchange(
        &self,
        code: &IssuerCode,
        verifier: &Verifier,
    ) -> Result<Claims, NotExchanged> {
        let refused = match &self.again {
            Some((browsers, back)) => browsers.returned(back).await.unwrap().err(),
            None => None,
        };
        let brought = (
            code.written().to_owned(),
            verifier.written().to_owned(),
            refused,
        );
        self.exchanged.lock().unwrap().push(brought);
        self.told.clone()
    }
}

/// Returns what comes of the return `back`, which brings the code `a-code` of `issuer`'s, to a browser whose sign-in's secret would be written from 32 bytes that are each `random`.
pub(super) async fn comes_back(
    empty: &Empty,
    issuer: &Says<'_>,
    back: &Return,
    random: u8,
) -> Result<KeptSignIn, NotSignedIn> {
    let code = code("a-code");
    returning(
        &Here(empty),
        issuer,
        &expected(),
        back,
        &code,
        &[random; 32],
    )
    .await
    .unwrap()
}

/// Invites the member who holds no grant, now, and returns their code.
async fn invited_now(empty: &Empty) -> InvitationCode {
    let (invitation, code) = Invitation::made(&[1; 32], clock(empty).await);
    invited(empty, &ours(), actor(NOBODY), &invitation).await;
    code
}

/// Asks to sign in from a browser, now, by the values that [`draws`] gives for `n`, showing `shown`.
async fn asks_now(empty: &Empty, n: u8, shown: Option<&InvitationCode>) -> Asked {
    let asked = Here(empty).ask(&ours(), shown, &draws(n)).await;
    asked.unwrap()
}

/// Of the returns of one request one admits a person, whatever came between them: the use of the request is kept before the issuer is asked, and the person's sign-in is kept before they are told of it.
///
/// Scenario: an invited member asks to sign in with their code, and comes back; while the issuer is asked for what their code is worth, the same return comes again; and once they are signed in, it comes a third time.
///
/// Expected behavior:
/// - the first is signed in as the member, who is bound;
/// - their browser is known as the member by the secret that they were answered;
/// - the second is refused as used, while the issuer is still asked, and so is the third;
/// - the issuer was asked once, with the code and the verifier of the request.
#[tokio::test]
async fn whoever_comes_back_from_their_issuer_is_admitted_once() {
    let empty = people().await;
    let shown = invited_now(&empty).await;
    let asked = asks_now(&empty, 1, Some(&shown)).await;
    let now = clock(&empty).await;
    let issuer = Says::new(Ok(claims(&asked.nonce, "nobody", NOBODY, now)))
        .while_again(Here(&empty), own(&asked));

    let kept = comes_back(&empty, &issuer, &own(&asked), 5).await.unwrap();
    let third = comes_back(&empty, &issuer, &own(&asked), 6).await;
    let known = known(&empty, &[kept.secret()]).await;
    let stands = standing(&empty, NOBODY).await;
    let exchanged = issuer.exchanged();
    empty.remove().await.unwrap();

    assert_eq!(kept.member(), actor(NOBODY));
    assert_eq!(stands, Binding::Bound(identity("nobody")));
    assert_eq!(known, [Some(actor(NOBODY))]);
    assert_eq!(third, Err(NotReturned::Used.into()));
    let once = (
        "a-code".to_owned(),
        asked.request.verifier.written().to_owned(),
        Some(NotReturned::Used),
    );
    assert_eq!(exchanged, [once]);
}

/// A return whose state is another request's signs nobody in, by neither request: the issuer is not asked, and the browser that the other request is of still comes back by it.
///
/// Scenario: two browsers ask to sign in, the second with the code of a member who is invited; the first comes back with the state of the second's request, and its own secret; then with a state that no request has; and then the second comes back as its own.
///
/// Expected behavior:
/// - the first is refused as another browser's, and then as of no request, and the issuer is asked nothing;
/// - the second is signed in as the member, and is the first that the issuer is asked for.
#[tokio::test]
async fn a_return_with_another_requests_state_asks_no_issuer() {
    let empty = people().await;
    let shown = invited_now(&empty).await;
    let (first, second) = (
        asks_now(&empty, 1, None).await,
        asks_now(&empty, 11, Some(&shown)).await,
    );
    let mixed = Return {
        state: second.state.clone(),
        ..own(&first)
    };
    let unknown = Return {
        state: RequestState::read(&format!("test_{}", "s".repeat(43))).unwrap(),
        ..own(&first)
    };
    let now = clock(&empty).await;
    let issuer = Says::new(Ok(claims(&second.nonce, "nobody", NOBODY, now)));

    let mut refused = Vec::new();
    for (back, random) in [(mixed, 5), (unknown, 6)] {
        refused.push(comes_back(&empty, &issuer, &back, random).await);
    }
    let asked_before = issuer.exchanged();
    let own = comes_back(&empty, &issuer, &own(&second), 7).await;
    empty.remove().await.unwrap();

    let not_returned = [NotReturned::Browser, NotReturned::State];
    assert_eq!(refused, not_returned.map(|why| Err(why.into())));
    assert_eq!(asked_before, []);
    assert_eq!(own.map(|kept| kept.member()), Ok(actor(NOBODY)));
}

/// Whoever is refused once their return was taken is signed in as nobody and bound to nothing, and asks to sign in anew: their request is used, whichever of the three refused them.
///
/// Scenario: an invited member asks to sign in three times, and comes back from an issuer that is away, then with a token that repeats another request's nonce, and then as one who showed no code; and each return comes again.
///
/// Expected behavior:
/// - each is refused by its own case, and then as used;
/// - no browser is known by the secret that it would have been answered;
/// - the member is invited still.
#[tokio::test]
async fn whoever_is_refused_as_they_come_back_is_neither_signed_in_nor_bound() {
    let empty = people().await;
    let shown = invited_now(&empty).await;
    let now = clock(&empty).await;
    let mut asked = Vec::new();
    for (n, shown) in [(1, Some(&shown)), (11, Some(&shown)), (21, None)] {
        asked.push(asks_now(&empty, n, shown).await);
    }
    let says = |n: usize| Ok(claims(&asked[n].nonce, "nobody", NOBODY, now));
    let cases = [
        (
            Err(NotExchanged::Away(Away::Unreachable)),
            NotSignedIn::from(NotExchanged::Away(Away::Unreachable)),
        ),
        (says(0), NotProven::Nonce.into()),
        (says(2), NotAdmitted::Code.into()),
    ];

    for ((told, why), asked) in cases.into_iter().zip(&asked) {
        let issuer = Says::new(told);
        let refused = comes_back(&empty, &issuer, &own(asked), 7).await;
        assert_eq!(refused, Err(why.clone()));
        let again = comes_back(&empty, &issuer, &own(asked), 7).await;
        assert_eq!(again, Err(NotReturned::Used.into()), "after {why:?}");
    }
    // Each value that is drawn is written from its bytes in the one way.
    let drawn = Invitation::made(&[7; 32], now).1;
    let secret = SignInSecret::read(drawn.written()).unwrap();
    let known = known(&empty, &[&secret]).await;
    let stands = standing(&empty, NOBODY).await;
    empty.remove().await.unwrap();

    assert_eq!(known, [None]);
    assert!(matches!(stands, Binding::Invited(_)), "{stands:?}");
}
