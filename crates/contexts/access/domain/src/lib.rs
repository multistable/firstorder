// SPDX-License-Identifier: Apache-2.0
//! Access's rules, as pure functions and types: a token of ours, written as `fo_`, its type, `_`, its organisation, `_`, 43 characters and its checksum, its bearer, an actor or a pool, and the hash by which alone it is kept; a person's email address as access keeps it, its ASCII case folded; the owners of a policy, for the first of whom a first token can be kept, though no command asks for that, since `org create` has one kept for its first admin and `up` for the person who runs it; each actor's role, a guest's where the policy does not list them; the default roles, each a set of permissions; what each relation to a card gives; what each kind of session declares; what an automation may do; the check of a permission, with its permit; a request to sign in, with the judgement of its return and of what its identity token claims; a member's binding to the one identity by which they sign in, with the invitation that comes before it; a browser's sign-in, made for whoever was signed in, with how long it lasts; the judgement of what a workload's identity token claims; and what came of a consent, one outcome of a closed set.
//!
//! Nothing here reads a clock, the network, a file or randomness: the random bytes of a token, of a request to sign in, of an invitation's code and of a sign-in's secret come from their caller; whether a token or a browser's sign-in has ended is the store's to say, by the database's clock; and the time at which the return of a request to sign in, an identity token, a person's or a workload's, and an invitation are judged is handed in.

mod automation;
pub mod check;
mod consent;
mod drawn;
mod kind;
mod people;
mod relation;
mod role;
pub mod sign_in;
mod token;
pub mod workload;

pub use automation::{automation_holds, automations_grant};
pub use consent::ConsentOutcome;
pub use kind::declares;
pub use people::{Email, owners, role, roles};
pub use relation::Relation;
pub use role::DefaultRole;
pub use token::{Bearer, Hash, NotAToken, Token, TokenType};
