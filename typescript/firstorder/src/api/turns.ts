// SPDX-License-Identifier: Apache-2.0
// Written from `contracts/api.json`, and never by hand, by:
//     pnpm --dir typescript/firstorder run generate

import type * as commands from "../contracts/commands.ts";
import type * as committed from "../contracts/committed.ts";
import type * as turnHost from "../contracts/turn-host.ts";
import { type Credentials, send } from "../send.ts";
import type * as parameters from "./parameters.ts";

/** Answers the card that the turn works on, as the turn may read it, with the people whom it names and the number of its last line, as often as it is asked while the attempt whose token the request shows is live. Private words for somebody else are left out. Every text is told without the characters that hide text, by the one list that the crate `hidden-text` holds: a character that shows nothing and is not on it is told as it stands. The title, the body, a comment and an ask, with what settled it, each stand beside a mark where the text held some as it was given; any other text has no mark. It keeps nothing. It is refused `not_live` once the program asked the attempt to go, or holds that its claim lapsed, or that it is gone. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function card(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
): Promise<turnHost.CardAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "GET",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/card",
    parts: { org: at.org, card: at.card, turn: at.turn },
  });
}

/** Keeps what the turn does now, but words that hold a credential, and what the attempt whose token the request shows has spent so far, and that the attempt was heard to run, the first time. It answers whether the attempt is to stop, and does so too once the attempt is not live, where another endpoint refuses. While the attempt goes on, it gives a token anew once less than half of the life of the one that is shown is left. A spend that is less than an earlier report's leaves that one as it was. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function report(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.ReportCall,
): Promise<turnHost.ReportAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/report",
    parts: { org: at.org, card: at.card, turn: at.turn },
    body,
  });
}

/** Says how the attempt whose token the request shows has ended, with what it spent, once nothing of it runs. It is taken once the attempt is not live too. Sent again it is answered the same, and nothing more is kept. The attempt's turn host alone calls it, with the attempt's token, and it asks no permission. */
export function end(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn,
  body: turnHost.EndCall,
): Promise<turnHost.EndAnswered | turnHost.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/end",
    parts: { org: at.org, card: at.card, turn: at.turn },
    body,
  });
}

/** Creates a new card. It asks `card.take` too where it takes the card, and for each tag that it names what adding that tag asks. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function create(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key,
  body: commands.Create,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/create",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    body,
  });
}

/** Changes a card's title, body, type or priority. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function edit(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Edit,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/edit",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Moves a card to another role. A move that means another act asks that act's permission in place of `card.move`, as `permissions.json` says of it. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function move(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Move,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/move",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Accepts a card, so that its work may begin. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function accept(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Accept,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/accept",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Declines a card. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function decline(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Decline,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/decline",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Closes a card. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function close(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Close,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/close",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Opens a closed card again. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function reopen(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Reopen,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/reopen",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Splits a card's work among new cards. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function split(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Split,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/split",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a card, so that the program stops acting on it. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function take(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Take,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/take",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Hands a card back to the program. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function handBack(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.HandBack,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/hand-back",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Gives a card an engineer. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function assign(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Assign,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/assign",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Gives a card another owner. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function setOwner(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.SetOwner,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/set-owner",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Adds words to a card. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function comment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Comment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/comment",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Writes a comment again. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function editComment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.EditComment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/edit-comment",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Withdraws a comment. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function withdrawComment(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.WithdrawComment,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/withdraw-comment",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Notes a step that an agent took, for people to see. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function note(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Note,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/note",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Adds a tag to a card. A tag that the policy declares asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function tag(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Tag,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/tag",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a tag away from a card. A tag in effect on the card, declared by the policy when it was added and declared now, asks `card.tag_guarded` in place of `card.tag`, but of a caller whom its `set_by` names, who is no laptop; and so does one that the policy declares and the card does not carry. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function untag(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Untag,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/untag",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Ties a card to a thing outside it, or to another card. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function link(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Link,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/link",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Takes a link away. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function unlink(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Unlink,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/unlink",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Attaches a file to a card. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function attach(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Attach,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/attach",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Puts an ask to a person. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function ask(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Ask,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/ask",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Answers an ask. An answer that settles another sort of ask than a question asks that act's permission in place of `card.answer`. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function answer(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Answer,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/answer",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Withdraws an ask. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function withdrawAsk(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.WithdrawAsk,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/withdraw-ask",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Confirms that an ask reached its addressee. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function confirmShown(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.ConfirmShown,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/confirm-shown",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Sets the state of a check. The check `signoff` asks `card.signoff` in place of `card.check`. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function check(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Check,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/check",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Waives a check. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function waive(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Waive,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/waive",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}

/** Gives a card's proof: what whoever gives it says ran on the card's change, one entry for each repository that it names. The attempt's turn host alone calls it, with the attempt's token, and the turn sends the command: on its own card, which the path names, or, where the command makes a card, on that card's board. It is judged as the same command to a card is, by the permission that one asks and by who may act on the card. */
export function proof(
  credentials: Credentials,
  at: parameters.Org & parameters.Card & parameters.Turn & parameters.Key & parameters.Expect,
  body: commands.Proof,
): Promise<committed.Answered | committed.Refused> {
  return send(credentials, {
    method: "POST",
    path: "/v1/orgs/{org}/turns/{card}/{turn}/commands/proof",
    parts: { org: at.org, card: at.card, turn: at.turn },
    headers: { "idempotency-key": at.key },
    query: { expect: at.expect },
    body,
  });
}
