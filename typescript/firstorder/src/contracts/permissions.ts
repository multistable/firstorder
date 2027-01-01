// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/permissions.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

/**
 * One thing that may be done, named once as a noun and a verb, as `card.accept`. The program's list is closed, and every check of it is matched in full; it is published as a set that may grow. A reader that meets a permission that it does not know keeps it as it came, and decides nothing on it until a newer release knows it. Known values: `card.read`: Read a card, its log and its open words. `card.create`: Create a card on a board. A create that takes the card asks `card.take` too, and one that names tags asks for each what adding that tag asks. `card.comment`: Comment on a card. `card.edit`: Edit a card's title, type or priority. `card.move`: Move a card from one column to another. A move that means another act, by anyone but a turn, asks that act's permission in place of this one: the move of a card into dropped by its reporter or its owner, from any role, withdraws it and asks `card.withdraw`; any other move into dropped out of a role that waits for a yes declines it and asks `card.decline`; any other move into done or dropped closes it and asks `card.close`; a move into waiting to start out of a role that waits for a yes accepts it and asks `card.accept`. A turn's own move asks this one whatever its target, also into done, where it closes the card; one that cites a person's words asks `card.withdraw` into dropped, `card.accept` into waiting to start out of a role that waits for a yes, and this one for any other move. `card.take`: Take a card from the program, and hand it back. Whoever holds it from a laptop hands back what that laptop's own person took, and nothing else. `card.assign`: Name a card's engineer or its owner. `card.tag`: Add or remove a tag that the policy does not declare, or remove one that the card carries and that is not in effect; and, from anywhere but a laptop, add or remove any other whose `set_by` names whoever does it; but for `paused`, which `card.pause` alone moves. `card.close`: Close a card, done or dropped with its reason. `card.reopen`: Reopen a closed card. Whoever holds it from a laptop reopens what that laptop's own person closed, and nothing else. `card.own`: Be named a card's owner. `card.answer`: Answer a question put on a card. An answer that settles another sort of ask asks that act's permission in place of this one. `card.split`: Split a card into pieces, each a card of its own. `card.note`: Write a note on a card. `card.link`: Link a card to something outside it, or remove a link. `card.attach`: Attach a file to a card. `card.ask`: Put an ask on a card, or withdraw one. `card.check`: Set a check on a card. The check `signoff` asks `card.signoff` in place of this one. `card.proof`: Give a card's proof, one's word on what ran on its change. `card.restart`: Begin a card's next turn fresh, from its brief. `card.accept`: Accept a card's brief, so that its work may begin. `card.decline`: Decline a card, so that it is not done. `card.waive`: Waive a check, with a reason. `card.raise`: Raise the spending limit of a card or a project. `card.stop`: Stop a card's running turn. `card.pause`: Pause a card or a project, and resume it. Whoever holds it from a laptop resumes what that laptop's own person alone paused, and nothing else. `card.redact`: Blank a text everywhere it was copied. `card.tag_guarded`: Add or remove a tag that the policy declares, but for `paused`, which `card.pause` alone moves, where its `set_by` does not name whoever does it, or from a laptop; but to remove one that the card carries and that is not in effect asks `card.tag`. `card.verdict`: Give a trial's verdict. `card.quarantine`: Quarantine a card. `card.clear`: Clear a card's quarantine. `card.pass`: Send on an agent's words that were held for a member. `card.signoff`: Sign off a card's change. `card.withdraw`: Withdraw a card. `plan.brief`: Write a new revision of a card's brief or of a project's plan. `plan.accept`: Accept a revision of a project's plan. `plan.sign`: Sign a project's milestone. `private.read`: Read a card's private words. `transcript.read`: Read a session's transcript. `lake.read`: Read the lake's tables. `lake.read_fenced`: Read the lake's tables that are fenced. `lake.manage`: Configure the organisation's lake. `board.read`: Read a board and the cards on it. `board.manage`: Configure a board's own object. `channel.manage`: Configure a board's channels. `channel.pause`: Pause a channel, and resume it. `webhook.manage`: Configure a board's webhooks. `grant.give`: Give a grant. `grant.revoke`: Revoke a grant. `policy.read`: Read the organisation's policy. `policy.write`: Write the organisation's policy. `repository.read`: Read the organisation's repositories. `repository.manage`: Configure the organisation's repositories. `pool.read`: Read the organisation's pools. `pool.manage`: Configure the organisation's pools. `installation.read`: Read the organisation's installations. `installation.manage`: Configure the organisation's installations. `extension.read`: Read the organisation's extensions. `extension.manage`: Configure the organisation's extensions. `automation.read`: Read the organisation's automations. `automation.manage`: Configure the organisation's automations. `credential.read`: Read the organisation's model credentials. `credential.manage`: Configure the organisation's model credentials. `secret.read`: Read the organisation's secrets, never their values. `secret.manage`: Configure the organisation's secrets. `member.read`: Read the organisation's members. `member.manage`: Configure the organisation's members. `token.read`: Read the organisation's tokens, never their texts. `token.manage`: Make and revoke the organisation's tokens. `settings.read`: Read the organisation's settings. `settings.manage`: Configure the organisation's settings. `org.pause`: Pause the whole organisation, and resume it. `org.merges`: Say whether the organisation's changes need a person's sign-off to merge. `audit.read`: Read the organisation's audit.
 */
export type Permission = string;

/**
 * Each value of `Permission` that its contract knows.
 */
export const PERMISSION_VALUES = [
  "card.read",
  "card.create",
  "card.comment",
  "card.edit",
  "card.move",
  "card.take",
  "card.assign",
  "card.tag",
  "card.close",
  "card.reopen",
  "card.own",
  "card.answer",
  "card.split",
  "card.note",
  "card.link",
  "card.attach",
  "card.ask",
  "card.check",
  "card.proof",
  "card.restart",
  "card.accept",
  "card.decline",
  "card.waive",
  "card.raise",
  "card.stop",
  "card.pause",
  "card.redact",
  "card.tag_guarded",
  "card.verdict",
  "card.quarantine",
  "card.clear",
  "card.pass",
  "card.signoff",
  "card.withdraw",
  "plan.brief",
  "plan.accept",
  "plan.sign",
  "private.read",
  "transcript.read",
  "lake.read",
  "lake.read_fenced",
  "lake.manage",
  "board.read",
  "board.manage",
  "channel.manage",
  "channel.pause",
  "webhook.manage",
  "grant.give",
  "grant.revoke",
  "policy.read",
  "policy.write",
  "repository.read",
  "repository.manage",
  "pool.read",
  "pool.manage",
  "installation.read",
  "installation.manage",
  "extension.read",
  "extension.manage",
  "automation.read",
  "automation.manage",
  "credential.read",
  "credential.manage",
  "secret.read",
  "secret.manage",
  "member.read",
  "member.manage",
  "token.read",
  "token.manage",
  "settings.read",
  "settings.manage",
  "org.pause",
  "org.merges",
  "audit.read",
] as const;

/**
 * A value of `Permission` that its contract knows.
 */
export type KnownPermission = (typeof PERMISSION_VALUES)[number];
