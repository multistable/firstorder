// SPDX-License-Identifier: Apache-2.0
//! Which member whoever proved an identity is: the invitation by which a member first signs in, the binding that ties them to one identity from then on, what a first time is refused for, in order, and a member's unbinding.

use firstorder_access_domain::Email;
use firstorder_access_domain::sign_in::{
    Admitted, Binding, ClaimedAddress, Claims, Digest, Identity, Invitation, InvitationCode,
    Issuer, Linked, Member, NotAdmitted, NotBound, NotDrawn, Subject, Unbound, Unlinked, Use,
    admit, unbind,
};
use wire::policy;

use crate::checks::actor;
use crate::sign_in_claims::{judged, right};
use crate::sign_in_requests::{NINES, after, asked_showing, own};
use crate::tokens::{counted, hexadecimal};

/// The characters of the bytes 0 to 31, from which the tests draw an invitation's code.
const COUNTED: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

/// The address of the member whom the tests invite.
const HERS: &str = "someone@example.com";

/// Returns the address `text`, as access keeps it.
fn address(text: &str) -> Email {
    let written: policy::Email = text.parse().unwrap();
    Email::read(&written)
}

/// Returns the identity by which the issuer named `issuer` knows its subject `subject`.
fn identity(issuer: &str, subject: &str) -> Identity {
    Identity {
        issuer: Issuer::read(issuer).unwrap(),
        subject: Subject::read(subject).unwrap(),
    }
}

/// Returns the identity that the tests' claims prove: the tests' issuer and its subject `Person-1`.
fn proved() -> Identity {
    identity("https://issuer.example", "Person-1")
}

/// Returns the code whose text is `text`.
fn code(text: &str) -> InvitationCode {
    InvitationCode::read(text).unwrap()
}

/// Returns an invitation made at noon, whose code is the characters of the bytes 0 to 31.
fn invitation() -> Invitation {
    Invitation::made(&counted(), after(0)).0
}

/// Returns the member numbered `n`, of the address `text`, whose binding is `binding`.
fn member(n: u8, text: &str, binding: Binding) -> Member {
    Member {
        actor: actor(n),
        address: address(text),
        binding,
    }
}

/// Asks who of `members` is signed in, `seconds` after noon, by what `claims` prove, where the person showed `shown` as they asked to sign in.
fn admitted_as(
    claims: Claims,
    shown: Option<&str>,
    members: &[Member],
    seconds: u32,
) -> Result<Admitted, NotAdmitted> {
    let asked = asked_showing(shown.map(code).as_ref());
    let returned = asked
        .request
        .returned(Use::Unused, &own(&asked), after(60))
        .unwrap();
    admit(&judged(claims).unwrap(), &returned, members, after(seconds))
}

/// Asks who of `members` is signed in a minute after noon by the tests' identity and verified address, where the person showed `shown`.
fn admitted(shown: Option<&str>, members: &[Member]) -> Result<Admitted, NotAdmitted> {
    admitted_as(right(), shown, members, 60)
}

/// An invitation holds its code by its digest alone, and ends 7 days after it was made.
///
/// Scenario: an invitation is made at noon from the bytes 0 to 31. The characters and the digest that the test writes were worked out apart from the code of the program.
///
/// Expected behavior:
/// - its code is the 43 characters of the bytes;
/// - it holds the sha256 of those characters, `ea866a75…afffd0`, and so does the code's own digest;
/// - it ends 604,800 seconds after noon, and that is how long an invitation lasts.
#[test]
fn an_invitation_holds_its_code_by_its_digest_and_ends_after_seven_days() {
    let (invitation, code) = Invitation::made(&counted(), after(0));

    assert_eq!(code.written(), COUNTED);
    assert_eq!(
        hexadecimal(invitation.code.bytes()),
        "ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0"
    );
    assert_eq!(code.digest(), invitation.code);
    assert_eq!(invitation.ends, after(604_800));
    assert_eq!(Invitation::LASTS, 604_800);
}

/// An invitation's code reads back from its own text, a text of any other form is read as none, and its `Debug` writes none of it.
///
/// Scenario: the characters of the bytes 0 to 31 are read as a code; then the same with one character fewer, with one more, and with one outside the URL-safe alphabet.
///
/// Expected behavior:
/// - the code is written as it was read, and its `Debug` is `InvitationCode(…)`;
/// - each of the other three is `NotDrawn`.
#[test]
fn a_code_reads_back_from_its_own_form_alone() {
    let short = COUNTED.get(1..).unwrap();

    assert_eq!(code(COUNTED).written(), COUNTED);
    assert_eq!(format!("{:?}", code(COUNTED)), "InvitationCode(…)");
    for text in [short.to_owned(), format!("{COUNTED}A"), format!("{short}+")] {
        assert_eq!(InvitationCode::read(&text), Err(NotDrawn), "{text}");
    }
}

/// A member who was invited is bound to the identity that is proven as they first sign in, and is signed in by it alone from then on.
///
/// Scenario: the member numbered 2, invited at noon, signs in a minute later by their verified address and their invitation's code, among two members; then what is said to be kept is kept of them, and they sign in again, showing no code, long after the invitation would have ended.
///
/// Expected behavior:
/// - the first time binds them to the issuer and its subject `Person-1`, in place of the invitation, and owes the line that says the member and the issuer;
/// - the second time signs in the member numbered 2, and nothing else is to be kept.
#[test]
fn a_member_is_bound_once_and_is_then_signed_in_by_their_identity() {
    let other = member(3, "other@example.com", Binding::Uninvited);
    let invited = member(2, HERS, Binding::Invited(invitation()));

    let first = admitted(Some(COUNTED), &[other.clone(), invited]);
    let bound = member(2, HERS, Binding::Bound(proved()));
    let next = admitted_as(right(), None, &[other, bound], 700_000);

    assert_eq!(
        first,
        Ok(Admitted::First {
            binding: Binding::Bound(proved()),
            owed: Linked {
                member: actor(2),
                issuer: Issuer::read("https://issuer.example").unwrap(),
            },
        })
    );
    assert_eq!(next, Ok(Admitted::Known(actor(2))));
}

/// An identity signs in the member who is bound to it, whatever is said of an address and whatever code is shown, and in whatever order the members are found.
///
/// Scenario: the member numbered 2 is bound to the identity that is proven, and the member numbered 3 is invited at another address. The identity is proven with the first's address verified, with the second's, with one of nobody's, with one that is not verified, and with nothing said of one; each with no code shown and with the second's code shown; and each with the two members in either order.
///
/// Expected behavior:
/// - each of the twenty signs in the member numbered 2, and binds nobody.
#[test]
fn an_identity_signs_in_its_own_member_whatever_comes_with_it() {
    let bound = member(2, HERS, Binding::Bound(proved()));
    let invited = member(3, "other@example.com", Binding::Invited(invitation()));
    let orders = [
        [bound.clone(), invited.clone()],
        [invited.clone(), bound.clone()],
    ];

    for said in [
        ClaimedAddress::Verified(address(HERS)),
        ClaimedAddress::Verified(address("other@example.com")),
        ClaimedAddress::Verified(address("nobody@example.com")),
        ClaimedAddress::Unverified,
        ClaimedAddress::Unsaid,
    ] {
        for shown in [None, Some(COUNTED)] {
            for members in &orders {
                let claims = Claims {
                    address: said.clone(),
                    ..right()
                };
                assert_eq!(
                    admitted_as(claims, shown, members, 60),
                    Ok(Admitted::Known(actor(2))),
                    "{said:?}, {shown:?}, {members:?}"
                );
            }
        }
    }
}

/// Whoever signs in for the first time and differs in one thing from a member who was invited is refused for it, and is not bound.
///
/// Scenario: what binds the member numbered 2, who was invited at noon, is asked with one thing changed: the address not verified, and nothing said of it; the invited member's address another; the member bound to the same issuer's subject `Person-2`, to the subject `person-1`, and to the subject `Person-1` of another issuer; the member not invited; no code shown, and another code; and the second at which the invitation ends.
///
/// Expected behavior:
/// - the refusals are, in that order, `Unverified` twice, `NoMember`, `BoundToAnother` three times, `NotInvited`, `Code` twice and `CodeEnded`.
#[test]
fn whoever_differs_in_one_thing_is_refused_for_it() {
    let claims = |address| Claims { address, ..right() };
    let verified = || claims(ClaimedAddress::Verified(address(HERS)));
    let invited = || Binding::Invited(invitation());
    let hers = |binding| member(2, HERS, binding);
    let bound = |issuer, subject| hers(Binding::Bound(identity(issuer, subject)));
    let cases = [
        (
            claims(ClaimedAddress::Unverified),
            Some(COUNTED),
            hers(invited()),
            60,
            NotAdmitted::Unverified,
        ),
        (
            claims(ClaimedAddress::Unsaid),
            Some(COUNTED),
            hers(invited()),
            60,
            NotAdmitted::Unverified,
        ),
        (
            verified(),
            Some(COUNTED),
            member(2, "other@example.com", invited()),
            60,
            NotAdmitted::NoMember,
        ),
        (
            verified(),
            Some(COUNTED),
            bound("https://issuer.example", "Person-2"),
            60,
            NotAdmitted::BoundToAnother,
        ),
        (
            verified(),
            Some(COUNTED),
            bound("https://issuer.example", "person-1"),
            60,
            NotAdmitted::BoundToAnother,
        ),
        (
            verified(),
            Some(COUNTED),
            bound("https://other.example", "Person-1"),
            60,
            NotAdmitted::BoundToAnother,
        ),
        (
            verified(),
            Some(COUNTED),
            hers(Binding::Uninvited),
            60,
            NotAdmitted::NotInvited,
        ),
        (verified(), None, hers(invited()), 60, NotAdmitted::Code),
        (
            verified(),
            Some(NINES),
            hers(invited()),
            60,
            NotAdmitted::Code,
        ),
        (
            verified(),
            Some(COUNTED),
            hers(invited()),
            604_800,
            NotAdmitted::CodeEnded,
        ),
    ];

    assert!(admitted_as(verified(), Some(COUNTED), &[hers(invited())], 60).is_ok());
    for (claims, shown, member, seconds, refused) in cases {
        let case = format!("{claims:?}, {shown:?}, {member:?}, {seconds}");
        assert_eq!(
            admitted_as(claims, shown, &[member], seconds),
            Err(refused),
            "{case}"
        );
    }
}

/// Whoever signs in for the first time with several things wrong is refused for the first, in one order.
///
/// Scenario: a first time is asked at the second that the invitation ends, with everything wrong that can be at once: the address not verified, no member of it, and no code shown; then each thing is put right in turn, the first refused first, the member of the address being bound to another identity, then not invited, then invited.
///
/// Expected behavior:
/// - the refusals are `Unverified`, `NoMember`, `BoundToAnother`, `NotInvited`, `Code` and `CodeEnded`, and the last, a second sooner, is bound.
#[test]
fn whoever_first_signs_in_is_refused_for_the_first_thing_that_is_wrong() {
    let unverified = Claims {
        address: ClaimedAddress::Unverified,
        ..right()
    };
    let hers = |binding| vec![member(2, HERS, binding)];
    let another = Binding::Bound(identity("https://issuer.example", "Person-2"));
    let invited = || hers(Binding::Invited(invitation()));
    let end = 604_800;
    let refused = [
        (unverified, None, Vec::new(), end),
        (right(), None, Vec::new(), end),
        (right(), None, hers(another), end),
        (right(), None, hers(Binding::Uninvited), end),
        (right(), None, invited(), end),
        (right(), Some(COUNTED), invited(), end),
        (right(), Some(COUNTED), invited(), end - 1),
    ]
    .map(|(claims, shown, members, seconds)| admitted_as(claims, shown, &members, seconds).err());

    assert_eq!(
        refused,
        [
            Some(NotAdmitted::Unverified),
            Some(NotAdmitted::NoMember),
            Some(NotAdmitted::BoundToAnother),
            Some(NotAdmitted::NotInvited),
            Some(NotAdmitted::Code),
            Some(NotAdmitted::CodeEnded),
            None,
        ]
    );
}

/// An address that the issuer did not verify is refused alike whoever the members are, so that the refusal tells nothing of who is one.
///
/// Scenario: an identity is proven with an address that is not verified, and with nothing said of one, and is asked of an organisation with no member, of one whose member was not invited, of one whose member was invited, and of one whose member is bound to another identity.
///
/// Expected behavior:
/// - each of the eight is refused as `Unverified`.
#[test]
fn an_address_that_is_not_verified_is_refused_alike_for_a_member_and_for_nobody() {
    let another = identity("https://issuer.example", "Person-2");
    let organisations = [
        Vec::new(),
        vec![member(2, HERS, Binding::Uninvited)],
        vec![member(2, HERS, Binding::Invited(invitation()))],
        vec![member(2, HERS, Binding::Bound(another))],
    ];

    for members in organisations {
        for said in [ClaimedAddress::Unverified, ClaimedAddress::Unsaid] {
            let claims = Claims {
                address: said,
                ..right()
            };
            assert_eq!(
                admitted_as(claims, Some(COUNTED), &members, 60),
                Err(NotAdmitted::Unverified),
                "{members:?}"
            );
        }
    }
}

/// An invitation is taken until the second that it ends.
///
/// Scenario: a member who was invited at noon signs in for the first time 604,799 and 604,800 seconds after.
///
/// Expected behavior:
/// - at 604,799 seconds they are bound;
/// - at 604,800 they are refused as `CodeEnded`.
#[test]
fn an_invitation_is_taken_until_the_second_that_it_ends() {
    let members = [member(2, HERS, Binding::Invited(invitation()))];
    let judged = [604_799, 604_800]
        .map(|seconds| admitted_as(right(), Some(COUNTED), &members, seconds).err());

    assert_eq!(judged, [None, Some(NotAdmitted::CodeEnded)]);
}

/// An unbinding takes a member who is bound to a new invitation, by which whoever has their address is bound next.
///
/// Scenario: the member numbered 2, bound to the identity that the tests prove, is unbound with an invitation whose code is another than their first; then their address, verified, is proven by the same identity and by the subject `Person-2`, each with no code, with the first code and with the new one.
///
/// Expected behavior:
/// - the member's binding is the new invitation, and the line that is owed says the member and the issuer;
/// - either identity is refused as `Code` with no code and with the first;
/// - either is bound with the new code.
#[test]
fn an_unbinding_takes_a_member_to_a_new_invitation() {
    let bound = member(2, HERS, Binding::Bound(proved()));
    let (new, _) = Invitation::made(&[9; 32], after(0));
    let unbound = unbind(&bound, new.clone()).unwrap();

    assert_eq!(
        unbound,
        Unbound {
            binding: Binding::Invited(new),
            owed: Unlinked {
                member: actor(2),
                issuer: Issuer::read("https://issuer.example").unwrap(),
            },
        }
    );
    let members = [member(2, HERS, unbound.binding)];
    for subject in ["Person-1", "Person-2"] {
        let asked = |shown| {
            let claims = Claims {
                subject: Subject::read(subject).unwrap(),
                ..right()
            };
            admitted_as(claims, shown, &members, 60)
        };
        assert_eq!(asked(None), Err(NotAdmitted::Code), "{subject}");
        assert_eq!(asked(Some(COUNTED)), Err(NotAdmitted::Code), "{subject}");
        assert_eq!(
            asked(Some(NINES)),
            Ok(Admitted::First {
                binding: Binding::Bound(identity("https://issuer.example", subject)),
                owed: Linked {
                    member: actor(2),
                    issuer: Issuer::read("https://issuer.example").unwrap(),
                },
            }),
            "{subject}"
        );
    }
}

/// A member who is not bound is not unbound, and so keeps the invitation that they have.
///
/// Scenario: a member who was not invited, and one who was, are unbound with a new invitation.
///
/// Expected behavior:
/// - each is refused as `NotBound`.
#[test]
fn a_member_who_is_not_bound_is_not_unbound() {
    let new = Invitation {
        code: Digest::kept([1; 32]),
        ends: after(60),
    };
    for binding in [Binding::Uninvited, Binding::Invited(invitation())] {
        let unbound = unbind(&member(2, HERS, binding.clone()), new.clone());
        assert_eq!(unbound, Err(NotBound), "{binding:?}");
    }
}
