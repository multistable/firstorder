// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as commands from "../contracts/commands.ts";
import type * as committed from "../contracts/committed.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Creates a new card. It asks `card.take` too where it takes the card, and for each tag that it names what adding that tag asks. It asks the permission `card.create`. */
export function create(
  credentials: Credentials,
  at: parameters.Org & parameters.Key,
  body: commands.Create,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards",
    parts: { org: at.org },
    headers: { "idempotency-key": at.key },
    body,
  });
}

/** Changes a card's title, body, type or priority. It asks the permission `card.edit`. */
export function edit(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Edit,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/edit",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Moves a card to another role. A move that means another act, by anyone but a turn, asks that act's permission in place of `card.move`, as `permissions.json` says of it. An agent on an engineer's laptop that moves a closed card is refused, `person_only`, where anybody but that engineer closed it, or the program. It asks the permission `card.move`. */
export function move(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Move,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/move",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Accepts a card, so that its work may begin. It asks the permission `card.accept`. */
export function accept(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Accept,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/accept",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Declines a card. It asks the permission `card.decline`. */
export function decline(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Decline,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/decline",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Closes a card. It asks the permission `card.close`. */
export function close(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Close,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/close",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Opens a closed card again. An engineer sends it, whoever closed the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer closed it, or the program. It asks the permission `card.reopen`. */
export function reopen(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Reopen,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/reopen",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Splits a card's work among new cards. A paused card is refused `held`: it is split once it is resumed. It asks the permission `card.split`. */
export function split(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Split,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/split",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a card, so that the program stops acting on it. It asks the permission `card.take`. */
export function take(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Take,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/take",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Hands a card back to the program. An engineer sends it, whoever holds the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer does. It asks the permission `card.take`. */
export function handBack(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.HandBack,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/hand-back",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Gives a card an engineer. It asks the permission `card.assign`. */
export function assign(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Assign,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/assign",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Gives a card another owner. It asks the permission `card.assign`. */
export function setOwner(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.SetOwner,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/set-owner",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Adds words to a card. It asks the permission `card.comment`. */
export function comment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Comment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/comment",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Writes a comment again. It asks the permission `card.comment`. */
export function editComment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.EditComment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/edit-comment",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Withdraws a comment. It asks the permission `card.comment`. */
export function withdrawComment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.WithdrawComment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/withdraw-comment",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Passes an agent's held words on, by a comment of the caller's own. It sends them as they were held or changed, for whom the agent meant them where it does not say. The first that does settles the ask to pass them on. It asks the permission `card.pass`. */
export function pass(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Pass,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/pass",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Notes a step that an agent took, for people to see. It asks the permission `card.note`. */
export function note(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Note,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/note",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Adds a tag to a card. A tag that the policy declares asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop. The tag `paused` asks `card.tag` of everyone, and is refused `reserved_tag` to every caller whom the check lets through: `pause` puts it on. It asks the permission `card.tag`. */
export function tag(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Tag,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/tag",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a tag away from a card. A tag in effect on the card, declared by the policy when it was added and declared now, asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop; and so does one that the policy declares and the card does not carry. The tag `paused` asks `card.tag` of everyone, and is refused `reserved_tag` to every caller whom the check lets through: `resume` takes it off. It asks the permission `card.tag`. */
export function untag(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Untag,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/untag",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Pauses a card, so that none of its turns runs until it is resumed. It puts the tag `paused` on the card, and stands beside each pause of somebody else's. It is refused `already_paused` while a pause of the same engineer's stands. An engineer sends it, or an agent on their laptop. It asks the permission `card.pause`. */
export function pause(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Pause,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/pause",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Resumes a paused card, whose work goes on where it stood. It takes the tag `paused` off the card, and ends every pause of it. An engineer sends it, whoever paused the card; an agent on their laptop is refused it, `person_only`, where anybody but that engineer paused it, alone or as well, or the program. It asks the permission `card.pause`. */
export function resume(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Resume,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/resume",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Ties a card to a thing outside it, or to another card. It asks the permission `card.link`. */
export function link(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Link,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/link",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a link away. It asks the permission `card.link`. */
export function unlink(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Unlink,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/unlink",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Attaches a file to a card. It asks the permission `card.attach`. */
export function attach(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Attach,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/attach",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Puts an ask to a person. It asks the permission `card.ask`. */
export function ask(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Ask,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/ask",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Answers an ask. An answer that settles another sort of ask than a question asks that act's permission in place of `card.answer`. It asks the permission `card.answer`. */
export function answer(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Answer,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/answer",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Withdraws an ask. It asks the permission `card.ask`. */
export function withdrawAsk(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.WithdrawAsk,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/withdraw-ask",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Confirms that an ask reached its addressee. A connector alone calls it, or the platform, and it asks no permission. */
export function confirmShown(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.ConfirmShown,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/confirm-shown",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Sets the state of a check. The check `signoff` asks `card.signoff` in place of `card.check`. It asks the permission `card.check`. */
export function check(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Check,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/check",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Waives a check. It asks the permission `card.waive`. */
export function waive(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Key & parameters.Expect,
  body: commands.Waive,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/cards/{card}/waive",
    parts: { org: at.org, card: at.card },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}
