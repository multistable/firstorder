// SPDX-License-Identifier: Apache-2.0
//! The list of what access's migrations grant to its two database roles, each with the calls that need it, which the test of the grants holds the catalogue to.

use pg::TestDatabase;

/// What access's migrations grant to anyone but the tables' owner, each a database role, a table and a privilege, in their order: what each store call of a database role needs, and nothing else.
pub(crate) const GRANTED: [(&str, &str, &str); 32] = [
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.callers, "access_migrations", "SELECT"),
    // `actor`, as the first token keeps its person's actor; and `agent`, as a turn's request
    // keeps the actor of its kind (of session) where the organisation has none.
    (TestDatabase::ROLES.callers, "actors", "INSERT"),
    // `actors`, as a request reads the policy in force; `live` and `keep_token`, which read a
    // token's actor; `signing_in`, `of_member` and `keep_binding`, which read a member's; and
    // `agent`, which reads the one that it kept or found.
    (TestDatabase::ROLES.callers, "actors", "SELECT"),
    // `keep_grant`, as a member is given a role.
    (TestDatabase::ROLES.callers, "grants", "INSERT"),
    // `grants` and `grant`, as a caller's grants are read, and a grant to revoke.
    (TestDatabase::ROLES.callers, "grants", "SELECT"),
    // `keep_binding`, as a member is invited, bound or unbound, and as that is replaced.
    (TestDatabase::ROLES.callers, "member_bindings", "INSERT"),
    // `signing_in` and `of_member`, which read where a member's binding stands.
    (TestDatabase::ROLES.callers, "member_bindings", "SELECT"),
    // `keep_binding`, which replaces what a member's row says, and never whose it is.
    (
        TestDatabase::ROLES.callers,
        "member_bindings.code",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "member_bindings.ends",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "member_bindings.issuer",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "member_bindings.since",
        "UPDATE",
    ),
    (
        TestDatabase::ROLES.callers,
        "member_bindings.subject",
        "UPDATE",
    ),
    // `signing_in` and `of_member`, which find members alone.
    (TestDatabase::ROLES.callers, "members", "SELECT"),
    // `token` and `route`, which read whether the organisation was removed; `signing_in` and
    // `of_member`, which find no member of one that was, `keep_request`, which keeps no
    // request for one, and `sign_in`, which finds no sign-in of one.
    (TestDatabase::ROLES.callers, "organisations", "SELECT"),
    // `revoke_grant`, as a grant is revoked.
    (TestDatabase::ROLES.callers, "revocations", "INSERT"),
    // `grants` and `grant`, which read whether a grant is revoked.
    (TestDatabase::ROLES.callers, "revocations", "SELECT"),
    // `route`, as what an outside service sends is read for whose it is.
    (TestDatabase::ROLES.callers, "routes", "SELECT"),
    // `keep_request`, which takes away its organisation's requests that have ended.
    (TestDatabase::ROLES.callers, "sign_in_requests", "DELETE"),
    // `keep_request`, as a person asks to sign in.
    (TestDatabase::ROLES.callers, "sign_in_requests", "INSERT"),
    // `take_request`, which reads the request that a return is of, and `keep_request`, which
    // finds those that have ended.
    (TestDatabase::ROLES.callers, "sign_in_requests", "SELECT"),
    // `take_request`, which counts the return, and changes nothing else of the request; and
    // `keep_request`, which locks an ended request before it takes it away.
    (
        TestDatabase::ROLES.callers,
        "sign_in_requests.returns",
        "UPDATE",
    ),
    // `end_sign_in`, as a browser is signed out, and `end_sign_ins`, as a member is unbound.
    (TestDatabase::ROLES.callers, "sign_ins", "DELETE"),
    // `keep_sign_in`, as a person signs in from a browser.
    (TestDatabase::ROLES.callers, "sign_ins", "INSERT"),
    // `sign_in`, which reads whose the sign-in of a page's request is; and the two that end
    // one, which find it.
    (TestDatabase::ROLES.callers, "sign_ins", "SELECT"),
    // `sign_in`, which renews the last use, and never whose a sign-in is or when it was made.
    (TestDatabase::ROLES.callers, "sign_ins.used", "UPDATE"),
    // `keep_token`, as the first token is kept, and a pool's as the pool is made.
    (TestDatabase::ROLES.callers, "tokens", "INSERT"),
    // `token`, as a request's token is read; and `live`, as the first token asks whether
    // an owner holds one.
    (TestDatabase::ROLES.callers, "tokens", "SELECT"),
    // The program's start, which reads whether the tables fit its migrations.
    (TestDatabase::ROLES.platform, "access_migrations", "SELECT"),
    // `platform`, as the platform keeps its own actor.
    (TestDatabase::ROLES.platform, "actors", "INSERT"),
    // `platform`, which reads it back; and `actors`, as the platform reads the policy in force.
    (TestDatabase::ROLES.platform, "actors", "SELECT"),
    // `live_grants`, as the platform reads who holds `admin` at the organisation.
    (TestDatabase::ROLES.platform, "grants", "SELECT"),
    // `live_grants`, which reads whether a grant is revoked.
    (TestDatabase::ROLES.platform, "revocations", "SELECT"),
];
