// SPDX-License-Identifier: Apache-2.0
//! Access's use cases, each on the store that it is handed: an organisation's making and its first admin's grant, in a unit that its caller began bound to no organisation; the first token, in the unit of the board's store that its caller began; a grant given and a grant revoked, in such a unit too, each judged by the check (of a permission), which writes one log line where it refuses, and each answered with the line that the board's log is owed; the same check of whoever sends a command to a context above, [`permitted`], on the grants that the command's unit reads, and what a caller holds, to be told to them, by [`holding`]; a member invited, by [`invite`], and unbound, by [`unbind`], each in such a unit, and judged by that check; a member invited by [`invite_unjudged`] too, as an organisation's first admin is, which is asked by no caller, and judged by no check: only the command of whoever runs the program calls it; an automation made, with its token, by [`make_automation`], in such a unit and asked in the same way; a request to sign in, asked, by [`ask`], in such a unit, and returned, by [`returned`], in one of its own; the person who comes back from their issuer, signed in, by [`returning`], on the units that [`Browsers`] begins and the port of the issuer, and admitted, by [`admitted`], in the one that keeps their browser's sign-in, which signs them in only once [`UnkeptSignIn::keep`] has finished it; the person who runs `up`, whose opening is made by [`opening`], and who is signed in by [`opened`], once, in such a unit too; that browser signed out, by [`sign_out`], and whom it is signed in as, by [`signed_in_as`], outside any unit, once [`sign_in_at`] has held its sign-in to the organisation that a request's address names, with the refusal of a browser that is signed in as nobody there, [`NoSignIn`]; who holds `admin` at the organisation, outside any unit; an installation (of an app) bound to an organisation by the consent of a member, by [`bind_installation`], in such a unit, once the member's own right is asked in it, as [`may_bind`] asks it alone, before the service is asked anything; whose an installation is, by [`route_of`], before any organisation is known; and whose a token is, outside any unit, once [`token_at`] has held the token to the types that the request's endpoint takes and to the organisation that its address names: the actor of a laptop's, by [`actor_of`], that of an automation's, by [`automation_of`], and the pool of a pool's, by [`pool_of`], with the refusal of a request that has no bearer, [`no_organisation`] among it, that of an address that names none of the caller's; the live tokens, by [`live_tokens`], in such a unit, every one to whom that check permits and to anybody else their own; a token ended by its id before its time, by [`end_token`], in such a unit, by whoever it is given to, or by whom that check permits, and answered with the line that the log is owed, both of them asked by an endpoint through [`TokenCalls`], which a context above meets; whether whoever calls is the workload that is expected, by [`is_workload`], on the port of the issuers of workloads, by a time that is handed in; and who calls, told to the caller alone, outside any unit, for the organisation that the credential itself names: to whoever shows a token, as [`own_token`] reads it, by [`caller_by_token`], and to a browser that is signed in, as [`own_sign_in`] reads what it shows, by [`caller_by_sign_in`], with what the policy in force calls them, [`Called`], which a context above gives as [`Names`].
//!
//! A caller reaches through here what the use cases take and answer: what an organisation is made from, a token, its type and its bearer, a person's address and each actor's role, a resource as the check reads it, with its board, its card and the relations to it, the parts of the check's refusal, what the judgements of signing in take and answer, the port of the issuer, the address that it signs people in at, its code and why one is not exchanged, an installation and its app, a consent as it is brought back and as it is kept, its code and its outcome, what the service says of an installation that is bound, the port of the routes (of an installation), what is expected of a workload, the port of the issuers of workloads and why one is not who is expected, the store's port, the parts of it that a check needs, that signing in does, that the making of an automation does, that telling a caller who they are does, that binding an installation does and that ending a token does, what it finds of a token, by its hash and by its id, and its failure.

mod automations;
mod bearer;
mod browser;
mod caller;
mod check;
mod first;
mod grant;
mod installation;
mod organisation;
mod returning;
mod routes;
mod sign_in;
mod unjudged;
mod workload;

pub use access_domain::check::{Board, Card, Missing, Resource, Step, Target};
/// An issuer, by its name: the domain's type, which goes by this word here, beside the port [`Issuer`], by which one is asked.
pub use access_domain::sign_in::Issuer as IssuerName;
pub use access_domain::sign_in::{
    Asked, Challenge, Claims, Client, Draws, Expected, InvitationCode, Nonce, NotAdmitted,
    NotOpened, NotProven, NotReturned, OpeningCode, RequestState, Return, Returned, Secret,
    SignInSecret, Subject,
};
pub use access_domain::workload::{Workload, has_signed_form};
pub use access_domain::{
    Bearer, ConsentOutcome, DefaultRole, Email, Relation, Token, TokenEnding, TokenType, owners,
    role, roles,
};
/// What an issuer refused: the port's type, which goes by this word here, beside the check's [`Refused`].
pub use access_ports::Refused as IssuerRefused;
pub use access_ports::{
    App, Automations, Away, Callers, Consent, ConsentCode, Failure, Found, Grants, Installation,
    Installations, Installed, Issuer, IssuerCode, KeptToken, NewConsent, NewOrganisation,
    NotExchanged, Routes, Selection, SignInAddress, SignIns, Store, Tokens, Untrusted, Unvouched,
    WorkloadIssuers,
};
pub use automations::{Unmakeable, make_automation};
pub use bearer::tokens::{EndAsked, Ended, NotEnded, TokenCalls, end_token, live_tokens};
pub use bearer::{
    NoBearer, actor_of, automation_of, no_organisation, own_token, pool_of, token_at,
};
pub use browser::{NoSignIn, ask, own_sign_in, returned, sign_in_at, sign_out, signed_in_as};
pub use caller::{Called, Names, SignedIn, caller_by_sign_in, caller_by_token, signed_in_by};
pub use check::{Asker, Holding, Refused, holding, permitted};
pub use first::{First, When, first_token};
pub use grant::{NewGrant, NotGiven, NotRevoked, Place, admins, give, revoke};
pub use installation::{Bound, bind_installation, may_bind};
pub use organisation::{Founders, Made, give_first_admin, make_organisation};
pub use returning::{Browsers, KeptSignIn, NotSignedIn, UnkeptSignIn, admitted, returning};
pub use routes::route_of;
pub use sign_in::{NotInvited, NotUnbound, Once, invite, opened, opening, unbind};
pub use unjudged::{Invited, Uninvitable, invite_unjudged};
pub use workload::{NotWorkload, is_workload};
