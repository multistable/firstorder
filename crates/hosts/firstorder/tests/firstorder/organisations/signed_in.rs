// SPDX-License-Identifier: Apache-2.0
//! A person signed in from a browser, over both stores of an organisation that `org create` made, as the callers' database role runs them, and a stand-in for their issuer: what one return keeps at once in access's rows and in the board's log, and that a return that fails keeps none of it. Each sign-in here asks the use cases, on stores that a test may have fail where it chooses; one by a browser over HTTP is in `serve`, in `sign_in`.

use access_application::{
    Browsers, Draws, Failure, InvitationCode, KeptSignIn, NotAdmitted, NotSignedIn, Return,
    returning, signed_in_as,
};
use access_domain::sign_in::{Binding, Identity, Subject};
use access_infrastructure::OpenIdIssuer;
use access_infrastructure::bound;
use access_infrastructure::testing::issuer::{Signer, StandIn};
use access_ports::suite;
use board_application::{BrowserParts, keep_policy_files};
use board_infrastructure::PostgresStore;
use board_ports::Busy;
use board_ports::suite::{Twist, Twisted};
use jiff::Timestamp;
use pg::TestDatabase;
use serde_json::json;
use wire::access::IdentityLinked;
use wire::board::{ActorId, Via};
use wire::log::Event;

use super::invited::{code, created, invites, standing};
use super::{acme, files, log};
use crate::policy::folder;

/// Returns the two stores of `acme` on `test`, as the callers' database role runs them.
fn parts(test: &TestDatabase) -> BrowserParts<PostgresStore, access_infrastructure::PostgresStore> {
    let callers = test.as_role(TestDatabase::ROLES.callers).unwrap();
    let organisation = bound(callers, &acme());
    BrowserParts {
        access: access_infrastructure::PostgresStore::new(organisation.clone()),
        board: PostgresStore::new(organisation),
    }
}

/// Returns a database on which `org create` made `acme` and `org invite` invited its first admin, Grace, for the test `name`; her actor; and her code.
async fn invited(name: &str) -> (TestDatabase, ActorId, InvitationCode) {
    let (test, admin, folder) = created(name).await;
    let path = folder.join("code");
    let (exit, answer) = invites(&test, &["acme"], &path);
    assert_eq!(exit, Some(0), "{answer}");
    let code = code(&path);
    (test, admin, code)
}

/// Grace's issuer: a stand-in, which gives a token of hers for whichever request is asked, and the program's own adapter, which asks it.
struct HerIssuer {
    /// The stand-in.
    stand_in: StandIn,
    /// The key that signs its tokens.
    signer: Signer,
    /// The adapter.
    issuer: OpenIdIssuer,
}

impl HerIssuer {
    /// Returns the issuer, which has given nothing yet.
    async fn new() -> Self {
        let signer = Signer::new("one");
        let stand_in = StandIn::publishing(&[signer.published()]).await;
        Self {
            issuer: stand_in.issuer(),
            stand_in,
            signer,
        }
    }

    /// Has Grace ask to sign in to `acme` from a browser of `browsers`, showing `shown`, and come back from the issuer, which says who she is; and returns what that comes to. The request's values and the sign-in's secret are written from `n` and from the numbers after it, so that no two askings on one database take one `n`.
    async fn signs_her_in<B: Browsers>(
        &self,
        browsers: &B,
        shown: Option<&InvitationCode>,
        n: u8,
    ) -> Result<Result<KeptSignIn, NotSignedIn>, Failure> {
        let draws = Draws {
            state: [n; 32],
            secret: [n + 1; 32],
            nonce: [n + 2; 32],
            verifier: [n + 3; 32],
        };
        let asked = browsers.ask(&acme(), shown, &draws).await?;
        let now = Timestamp::from(asked.request.asked).as_second();
        let mut claims = self.stand_in.claims();
        claims["nonce"] = json!(asked.nonce.written());
        claims["iat"] = json!(now);
        claims["exp"] = json!(now + 300);
        self.stand_in.gives(&self.signer.token(&claims));
        let back = Return {
            state: asked.state,
            secret: Some(asked.secret),
        };
        let (expected, code) = (self.stand_in.expected(), suite::code("a-code"));
        returning(browsers, &self.issuer, &expected, &back, &code, &[n; 32]).await
    }
}

/// Asserts that nothing of a sign-in is kept on `test`, where `admin` was invited: the member is invited still, no browser is signed in, and the log holds the two lines of the organisation's making.
async fn nothing_is_kept(test: &TestDatabase, admin: ActorId) {
    let stands = standing(test, admin).await;
    assert!(matches!(stands, Binding::Invited(_)), "{stands:?}");
    let none = test
        .kept(
            "DO $$ BEGIN
                IF EXISTS (SELECT FROM sign_ins) THEN
                    RAISE EXCEPTION 'a browser is signed in';
                END IF;
            END $$",
        )
        .await;
    assert_eq!(none, Ok(()));
    let lines = log(test, &acme()).await;
    assert_eq!(lines.len(), 2, "{lines:?}");
}

/// A member's first sign-in keeps their binding, their browser's sign-in and the line that says that they are bound, at once; a later one, from another browser, keeps its sign-in and no line; and a sign-out ends the one that it is of.
///
/// Scenario: Grace, the first admin, was invited, and a second policy was kept since; she asks to sign in with her code and comes back from her issuer; then she signs in from a second browser with no code; and then the first is signed out.
///
/// Expected behavior:
/// - both are signed in as the first admin, who is bound to the identity that the issuer gave her;
/// - the log holds one line more than it did as the organisation was made, `identity.linked`, of her actor and of the issuer's name, by herself through the page, under the policy that was kept last, 2, with no card and no cause;
/// - each browser is known as her by its secret, until the first is signed out, and then the second alone.
#[tokio::test]
async fn a_members_first_sign_in_is_kept_with_its_line() {
    let (test, admin, code) = invited("signed in whole").await;
    let (parts, issuer) = (parts(&test), HerIssuer::new().await);
    let later = files(&folder("signed in later", "OPS", "grace@example.com"));
    let last = keep_policy_files(&parts.board, &later).await;

    let first = issuer.signs_her_in(&parts, Some(&code), 1).await;
    let second = issuer.signs_her_in(&parts, None, 11).await;
    let [first, second] = [first, second].map(|signed_in| signed_in.unwrap().unwrap());
    let mut known = Vec::new();
    for ends in [false, true] {
        if ends {
            parts.sign_out(first.secret()).await.unwrap();
        }
        for kept in [&first, &second] {
            known.push(signed_in_as(&parts.access, kept.secret()).await.unwrap());
        }
    }
    let stands = standing(&test, admin).await;
    let lines = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!([first.member(), second.member()], [admin; 2]);
    assert_eq!(known, [Some(admin), Some(admin), None, Some(admin)]);
    let expected = issuer.stand_in.expected();
    let identity = Identity {
        issuer: expected.issuer,
        subject: Subject::read("grace").unwrap(),
    };
    assert_eq!(stands, Binding::Bound(identity));
    let [_, _, line] = lines.as_slice() else {
        panic!("three lines: {lines:?}");
    };
    let owed = IdentityLinked {
        member: admin,
        issuer: issuer.stand_in.address(),
    };
    assert_eq!(line.event, Event::IdentityLinked(owed));
    assert_eq!((line.actor, &line.via), (admin, &Via::Page.into()));
    assert_eq!((line.policy.get().get(), last), (2, Ok(line.policy)));
    assert_eq!((line.spot, line.cause), (None, None));
}

/// Whoever is refused as they come back leaves nothing of a sign-in: no binding, no browser's sign-in and no line.
///
/// Scenario: Grace, the first admin, was invited; whoever has her address at the issuer asks to sign in with no code, and comes back.
///
/// Expected behavior:
/// - they are refused for the code;
/// - Grace is invited still, no browser is signed in, and the log holds no line more.
#[tokio::test]
async fn whoever_is_refused_leaves_no_binding_no_sign_in_and_no_line() {
    let (test, admin, _) = invited("signed in refused").await;
    let (parts, issuer) = (parts(&test), HerIssuer::new().await);

    let refused = issuer.signs_her_in(&parts, None, 1).await;

    assert_eq!(refused, Ok(Err(NotAdmitted::Code.into())));
    nothing_is_kept(&test, admin).await;
    test.remove().await.unwrap();
}

/// A first sign-in whose line is not appended is not kept: the binding, the browser's sign-in and the line are one unit's, all kept or none; and the member signs in with the same code once the store answers.
///
/// Scenario: Grace, the first admin, was invited, and comes back from her issuer to a board's store that is busy as the line is to be appended; and then she asks anew, of the store as it is.
///
/// Expected behavior:
/// - the first time the failure is the store's, `Busy`;
/// - then she is invited still, no browser is signed in, and the log holds no line more;
/// - the second time she is signed in, and her line is the log's third.
#[tokio::test]
async fn a_first_sign_in_whose_line_is_not_appended_is_not_kept() {
    let (test, admin, code) = invited("signed in busy").await;
    let (whole, issuer) = (parts(&test), HerIssuer::new().await);
    let busy = Twist::FailedAtNow(board_ports::Failure::Busy(Busy::NotGiven));
    let parts = BrowserParts {
        board: Twisted::new(whole.board.clone(), busy),
        access: whole.access.clone(),
    };

    let failed = issuer.signs_her_in(&parts, Some(&code), 1).await;
    assert_eq!(failed, Err(Failure::Busy));
    nothing_is_kept(&test, admin).await;
    let anew = issuer.signs_her_in(&whole, Some(&code), 11).await;
    let lines = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!((anew.unwrap().unwrap().member(), lines.len()), (admin, 3));
}

/// Refuses each browser's sign-in as its unit is finished, once every statement of the unit has run.
const REFUSE: &str = "CREATE FUNCTION refused() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN
        RAISE EXCEPTION 'refused';
    END $$;
    CREATE CONSTRAINT TRIGGER refused AFTER INSERT ON sign_ins
        DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION refused()";

/// Refuses none from now on.
const ALLOW: &str = "DROP TRIGGER refused ON sign_ins";

/// Nobody is told that they are signed in where the unit fails as it is finished, though all that it keeps was written in it by then: the answer that somebody is signed in is made by the unit's end alone, and the member signs in with the same code once the store keeps what it is given.
///
/// Scenario: Grace, the first admin, was invited, and comes back from her issuer to a database that refuses the unit of her sign-in as it is finished; and then she asks anew, of the database as it was.
///
/// Expected behavior:
/// - the first time the failure is the store's, `Corrupt`, in the place of a sign-in;
/// - then she is invited still, no browser is signed in, and the log holds no line more;
/// - the second time she is signed in, and her line is the log's third.
#[tokio::test]
async fn a_first_sign_in_whose_unit_fails_as_it_is_finished_signs_nobody_in() {
    let (test, admin, code) = invited("signed in unfinished").await;
    let (parts, issuer) = (parts(&test), HerIssuer::new().await);

    test.kept(REFUSE).await.unwrap();
    let failed = issuer.signs_her_in(&parts, Some(&code), 1).await;
    assert!(matches!(failed, Err(Failure::Corrupt(_))), "{failed:?}");
    nothing_is_kept(&test, admin).await;
    test.kept(ALLOW).await.unwrap();
    let anew = issuer.signs_her_in(&parts, Some(&code), 11).await;
    let lines = log(&test, &acme()).await;
    test.remove().await.unwrap();

    assert_eq!((anew.unwrap().unwrap().member(), lines.len()), (admin, 3));
}
