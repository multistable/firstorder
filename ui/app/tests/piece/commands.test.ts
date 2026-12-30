// SPDX-License-Identifier: Apache-2.0
// The command that each act of a piece's adapter is, the key that it is sent under, and how it ends.
import { afterEach, expect, test, vi } from "vitest";

import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import {
  ask,
  BUSY,
  CARD,
  CREATED,
  inTurn,
  lacking,
  line,
  PEOPLE,
  REFUSED,
} from "../helpers/card.ts";
import { AT, CREDENTIALS, read } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Where each command about the card is sent. */
const COMMANDS = "POST /v1/orgs/quillmoor/cards/c-28";

/**
 * Each act is one command of the client's, and those that the server does not answer send none.
 *
 * Scenario: every act of the port is taken once, on a card whose question waits for the reader; Close
 * twice, with a reason and with none.
 *
 * Expected behavior:
 * - each sends its own command about the card, with what it was given, and says that it was done;
 * - a comment carries an id of its own, the command's key; each command has a key of its own;
 * - Pause, Resume and Clear send nothing: they are what the adapter was given.
 */
test("each act is one command of its own", async () => {
  const { port, asked, called } = await read(
    { ...CARD, role: "needs_person", asks: [ask("k-2", "question", "When?")] },
    [line(8, PEOPLE.agent, "ask.put", { ask: "k-2" })],
  );
  const { acts } = port;
  asked.length = 0;
  const ended = await Promise.all([
    acts.answer("night"),
    acts.accept(),
    acts.takeOver(),
    acts.handBack(),
    acts.close("Not needed"),
    acts.close(""),
    acts.reopen("It came back"),
    acts.comment("Mind the lag"),
    acts.askForChanges("Say the undo"),
    acts.pause(),
    acts.resume(),
    acts.clear(),
  ]);

  expect(ended).toEqual(Array.from({ length: 12 }, () => "done"));
  const keys = asked.map(({ key }) => key);
  expect(asked.map(({ to, body }) => [to, body])).toEqual([
    [`${COMMANDS}/answer`, { ask: "k-2", option: "night" }],
    [`${COMMANDS}/accept`, { brief_revision: 3 }],
    [`${COMMANDS}/take`, {}],
    [`${COMMANDS}/hand-back`, {}],
    [`${COMMANDS}/close`, { how: "not_planned", words: "Not needed" }],
    [`${COMMANDS}/close`, { how: "not_planned" }],
    [`${COMMANDS}/reopen`, { reason: "It came back" }],
    [`${COMMANDS}/comment`, { comment: keys[7], body: "Mind the lag" }],
    [`${COMMANDS}/comment`, { comment: keys[8], body: "Say the undo" }],
  ]);
  expect(new Set(keys).size).toBe(9);
  expect(called).toEqual(["pause", "resume", "clear"]);
  expect(acts.restart).toBeUndefined();
});

/**
 * Close on a piece that waits for a yes is the no that the server asks for there.
 *
 * Scenario: Close is taken with a reason on a card that waits for its brief to be accepted, and on one
 * that was paused where it came in, before it had a brief.
 *
 * Expected behavior:
 * - the first declines the brief, by the revision that was read, for the reason given;
 * - the second declines the card for its reason, and names the first revision, as the server judges a
 *   card with no brief on none.
 */
test("Close on a piece that waits for a yes declines it", async () => {
  const { brief: _brief, ...unbriefed } = CARD;
  const bodies = [];
  for (const { card, lines } of [
    {
      card: { ...CARD, role: "waiting_for_yes", asks: [ask("k-1", "acceptance", "It is small.")] },
      lines: [line(2, PEOPLE.agent, "ask.put", { ask: "k-1" })],
    },
    {
      card: { ...unbriefed, role: "intake", tags: [{ tag: "paused", plain: false }] },
      lines: [line(2, PEOPLE.mira, "tag.added", { tag: "paused", plain: false })],
    },
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each card has a server of its own
    const { port, asked } = await read(card, lines);
    // oxlint-disable-next-line eslint/no-await-in-loop -- as above
    await port.acts.close("Not needed");
    bodies.push([asked.at(-1)?.to, asked.at(-1)?.body]);
  }

  expect(bodies).toEqual([
    [`${COMMANDS}/decline`, { brief_revision: 3, reason: "Not needed" }],
    [`${COMMANDS}/decline`, { brief_revision: 1, reason: "Not needed" }],
  ]);
});

/**
 * A refusal is given as the server wrote it, and a call that nothing answers in the client's words.
 *
 * Scenario: a card is taken over three times: nothing answers the first, the second is refused, and the
 * third is refused again; then the card itself cannot be read, once refused and once not answered.
 *
 * Expected behavior:
 * - the refusals have the server's message, code, class and mend, not a word changed;
 * - what was not answered says so, and nothing thrown reaches the page;
 * - the act that was not answered is sent again under the same key, and one that was answered is not.
 */
test("a refusal is the server's own, and a call with no answer keeps its key", async () => {
  const { port } = await read(CARD, [CREATED]);
  const asked = serve(inTurn("nothing", REFUSED, REFUSED, REFUSED, "nothing"));
  const ended = [
    await port.acts.takeOver(),
    await port.acts.takeOver(),
    await port.acts.takeOver(),
    await pieceOf(CREDENTIALS, AT, lacking()),
    await pieceOf(CREDENTIALS, AT, lacking()),
  ];

  const refused = {
    message: "A hold on the card stops it.",
    code: "held",
    class: "conflict",
    retryable: false,
    fix: "Clear the hold first.",
  };
  const silent = { message: "Nothing answered the call." };
  expect(ended).toEqual([
    silent,
    refused,
    refused,
    { kind: "refused", refused },
    { kind: "refused", refused: silent },
  ]);
  const [first, second, third] = asked.map(({ key }) => key);
  expect(second).toBe(first);
  expect(third).not.toBe(second);
});

/**
 * A command whose refusal says that it is worth trying again is sent again under its own key.
 *
 * Scenario: a comment is sent whose answer is `busy`, since the store went as it was being kept; it is
 * sent again as that answer asks, and done; then the reader sends the same words once more.
 *
 * Expected behavior:
 * - the second goes under the key and the comment's id of the first, so that it is written once;
 * - the third is a comment of its own, under another key.
 */
test("a command that may be tried again keeps its key", async () => {
  const { port } = await read(CARD, [CREATED]);
  const done = { ok: true, command: "comment", result: {}, next_actions: [] };
  const asked = serve(inTurn(BUSY, done, done));
  const ended = [
    await port.acts.comment("Mind the lag"),
    await port.acts.comment("Mind the lag"),
    await port.acts.comment("Mind the lag"),
  ];

  expect(ended).toMatchObject([{ code: "busy", retryable: true }, "done", "done"]);
  const [first, second, third] = asked;
  expect(second).toEqual(first);
  expect(third?.key).not.toBe(first?.key);
  expect(third?.body).toEqual({ comment: third?.key, body: "Mind the lag" });
});

/**
 * An act never rejects, and is taken in a page that is served over plain http too.
 *
 * Scenario: a piece is taken over in a browser that gives no `crypto.randomUUID`, as each does to a page
 * served over plain http; then in one that gives no random bytes at all.
 *
 * Expected behavior:
 * - the first is done, under a key that is a UUID of version 4;
 * - the second ends as a refusal in the fault's own words, and sends nothing.
 */
test("an act is taken over plain http, and never rejects", async () => {
  const { port, asked } = await read(CARD, [CREATED]);
  asked.length = 0;
  const { crypto } = globalThis;
  vi.stubGlobal("crypto", {
    getRandomValues: (bytes: Uint8Array<ArrayBuffer>) => crypto.getRandomValues(bytes),
  });
  const plain = await port.acts.takeOver();
  vi.stubGlobal("crypto", {
    getRandomValues: () => {
      throw new Error("no random bytes");
    },
  });
  const none = await port.acts.takeOver();

  expect(plain).toBe("done");
  expect(asked.map(({ key }) => key)).toEqual([
    expect.stringMatching(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/u),
  ]);
  expect(none).toEqual({ message: "no random bytes" });
});
