// SPDX-License-Identifier: Apache-2.0
// The command that each act of a piece's adapter is, the key that it is sent under, and how it ends; and, of
// the acts of Overview's adapter too, that a kept key is of one revision of the card.
import { afterEach, expect, test, vi } from "vitest";

import { overviewOf } from "../../src/pages/overview/adapter/adapter.ts";
import type { Acts as OverviewActs } from "../../src/pages/overview/port.ts";
import { pieceOf } from "../../src/pages/piece/adapter/adapter.ts";
import type { Acts } from "../../src/pages/piece/port.ts";
import { type Send, sender } from "../../src/shell/calls.ts";
import {
  ask,
  BUSY,
  CALLER,
  CARD,
  comment,
  CREATED,
  inTurn,
  lacking,
  line,
  PEOPLE,
  REFUSED,
} from "../helpers/card.ts";
import { AT, CREDENTIALS, read } from "../helpers/read.ts";
import { serve } from "../helpers/serve.ts";
import { askedCard, listed, waiting, working } from "../helpers/work.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Where each command about the card is sent. */
const COMMANDS = "POST /v1/orgs/quillmoor/cards/c-28";

/**
 * Each act is one command of the client's.
 *
 * Scenario: every act of the port is taken once, on a card whose question waits for the reader; Close
 * twice, with a reason and with none.
 *
 * Expected behavior:
 * - each sends its own command about the card, with what it was given, and says that it was done;
 * - a comment carries an id of its own, the command's key; each command has a key of its own.
 */
test("each act is one command of its own", async () => {
  const { port, asked } = await read(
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
  ]);

  expect(ended).toEqual(Array.from({ length: 11 }, () => "done"));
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
    [`${COMMANDS}/pause`, {}],
    [`${COMMANDS}/resume`, {}],
  ]);
  expect(new Set(keys).size).toBe(11);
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
 * - the refusals have the server's message, code and class, not a word changed, and not its mend, which
 *   speaks to a program;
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
    await pieceOf(CREDENTIALS, AT, sender(), lacking()),
    await pieceOf(CREDENTIALS, AT, sender(), lacking()),
  ];

  const refused = {
    message: "A hold on the card stops it.",
    code: "held",
    class: "conflict",
    retryable: false,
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

/** Returns a refusal as the server writes one that has these details. */
function detailed(code: string, details: object): object {
  return { ...REFUSED, error: { ...REFUSED.error, code, details } };
}

/**
 * The facts of a refusal are given each in one line, those of a pause as the page says an instant and a person.
 *
 * Scenario: a pause is refused, since Tomás Reyes paused the piece at 09:12 for a reason; then one is refused
 * with no facts, as of an older program; then the piece is taken over, which the reader may not do. The page
 * says its instants in Tokyo's zone.
 *
 * Expected behavior:
 * - the first has since when in that zone, by whom by their name, and the reason as it was written;
 * - the second has none, and the third each of its own as the server wrote it, several roles in one line, and
 *   an instant and an id among them too, since there they say something of another sort.
 */
test("a refusal's facts are given in one line each", async () => {
  const { port } = await read(CARD, [CREATED], {
    caller: { ...CALLER, organisation: { id: "quillmoor", zone: "Asia/Tokyo" } },
  });
  const at = "2026-12-10T09:12:00Z";
  serve(
    inTurn(
      detailed("already_paused", { since: at, by: PEOPLE.tomas, reason: "The window is shut" }),
      detailed("already_paused", {}),
      detailed("not_permitted", { permission: "card.take", ask: ["admin", "owner"], by: at }),
    ),
  );
  const ended = [
    await port.acts.pause(),
    await port.acts.pause(),
    await port.acts.takeOver(),
  ] as const;

  expect(ended).toMatchObject([
    { details: { since: "18:12", by: "Tomás Reyes", reason: "The window is shut" } },
    { details: {} },
    { details: { permission: "card.take", ask: "admin, owner", by: at } },
  ]);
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
 * A command that nothing answered keeps its key for as long as the page lives.
 *
 * Scenario: a comment is sent and nothing answers it; the piece is read again, with the sender that the
 * page had from the first; and the reader sends the same words once more, which is done.
 *
 * Expected behavior:
 * - the second goes under the key and the comment's id of the first, so that it is written once.
 */
test("a comment that nothing answered keeps its key when the piece is read again", async () => {
  const send = sender();
  const before = await read(CARD, [CREATED], { send });
  const lost = serve(inTurn("nothing"));
  const silent = await before.port.acts.comment("Mind the lag");
  const { port, asked } = await read(CARD, [CREATED], { send });
  asked.length = 0;
  const done = await port.acts.comment("Mind the lag");

  expect([silent, done]).toEqual([{ message: "Nothing answered the call." }, "done"]);
  const key = lost[0]?.key;
  expect(lost).toEqual([
    { to: `${COMMANDS}/comment`, body: { comment: key, body: "Mind the lag" }, key },
  ]);
  expect(asked).toEqual(lost);
});

/**
 * A pause that somebody undid is meant anew, and is no second sending of the one before.
 *
 * Scenario: the reader pauses a piece and nothing answers, though it was written; they press once more, and
 * nothing answers that either. Somebody resumes the piece, so that its card is two lines further on; it is
 * read again, with the sender that the page had from the first, and the reader pauses it.
 *
 * Expected behavior:
 * - the second press goes under the key of the first, so that the pause is written once;
 * - the third has a key of its own, so that the server judges it on the card as it stands, and does not
 *   answer it from what it kept of the first;
 * - no command says the card's revision.
 */
test("a pause that was undone since it was sent goes under a key of its own", async () => {
  const send = sender();
  const before = await read(CARD, [CREATED], { send });
  const lost = serve(() => "nothing");
  await before.port.acts.pause();
  await before.port.acts.pause();
  const undone = { ...CARD, revision: CARD.revision + 2 };
  const { port, asked } = await read(undone, [CREATED], { send });
  asked.length = 0;
  const done = await port.acts.pause();

  expect(done).toBe("done");
  const [first, second] = lost.map(({ key }) => key);
  expect(second).toBe(first);
  expect(asked[0]?.key).not.toBe(first);
  expect([...lost, ...asked].map(({ to, body }) => [to, body])).toEqual(
    [1, 2, 3].map(() => [`${COMMANDS}/pause`, {}]),
  );
});

/** Every act of a piece's page that is a command, but those that send a comment. */
const OF_A_PIECE: Readonly<
  Record<
    Exclude<keyof Acts, "comment" | "askForChanges" | "restart">,
    (acts: Acts) => Promise<unknown>
  >
> = {
  answer: (acts) => acts.answer("night"),
  accept: (acts) => acts.accept(),
  pause: (acts) => acts.pause(),
  resume: (acts) => acts.resume(),
  takeOver: (acts) => acts.takeOver(),
  handBack: (acts) => acts.handBack(),
  close: (acts) => acts.close("Not needed"),
  reopen: (acts) => acts.reopen("It came back"),
};

/** Every act of Overview that is a command, each on an ask that waits there. */
const OF_OVERVIEW: Readonly<
  Record<
    Exclude<keyof OverviewActs, "raise" | "passOn" | "write">,
    (acts: OverviewActs) => Promise<unknown>
  >
> = {
  answer: (acts) => acts.answer("1", "night"),
  accept: (acts) => acts.accept("2"),
  signOff: (acts) => acts.signOff("3"),
  takeOver: (acts) => acts.takeOver("3"),
};

/** Takes acts, which nothing answers, and returns where each was sent and under which key. */
async function unanswered<All>(
  each: Readonly<Record<string, (acts: All) => Promise<unknown>>>,
  acts: All,
): Promise<[to: string | undefined, key: string | null][]> {
  const asked = serve(() => "nothing");
  await Promise.all(Object.values(each).map((act) => act(acts)));
  return asked.map(({ to, key }) => [to.split("?")[0], key]);
}

/** Returns what takes every act of a piece's page, whose card waits so and stands at a revision. */
function onAPiece(role: string, kind: string) {
  return async (revision: number, send: Send) => {
    const card = { ...CARD, revision, role, asks: [ask("k-1", kind, "When?")] };
    const put = line(8, PEOPLE.agent, "ask.put", { ask: "k-1" });
    const { port } = await read(card, [put], { send });
    return unanswered(OF_A_PIECE, port.acts);
  };
}

/** Takes every act of Overview, each on an ask whose card stands at a revision. */
async function onOverview(revision: number, send: Send) {
  const asks = ["question", "acceptance", "signoff"].map((kind, at) =>
    waiting(at + 1, kind, {
      card: { ...askedCard(at + 1), revision },
      options: [{ key: "night", text: "At night" }],
    }),
  );
  serve(working({ cards: [listed(1, "platform", "working")], asks }));
  const { calls } = overviewOf(CREDENTIALS, send, vi.fn<() => void>());
  await calls.who();
  const day = await calls.whole();
  return day.kind === "read" ? unanswered(OF_OVERVIEW, day.facts.acts) : [];
}

/**
 * A kept key is of the card at one revision, whatever the act, but for a comment.
 *
 * Scenario: on each page every act that is a command is taken, and nothing answers; on a piece that waits for
 * an answer, and on one that waits for a yes, where Close is another command. All is read again with the
 * page's sender, as it was, and they are taken again; then once more, when the cards are two lines further on.
 *
 * Expected behavior:
 * - on the cards as they were, each goes under the key that it had;
 * - on the cards as they moved, each is the same command under a key that none had.
 */
test.for([
  ["a piece's page", onAPiece("needs_person", "question"), 8],
  ["a piece that waits for a yes", onAPiece("waiting_for_yes", "acceptance"), 8],
  ["Overview", onOverview, 4],
] as const)("no act of %s goes under a kept key once its card moved", async ([, take, many]) => {
  const send = sender();
  const first = await take(43, send);
  const again = await take(43, send);
  const moved = await take(45, send);

  expect(first).toHaveLength(many);
  expect(again).toEqual(first);
  expect(moved.map(([to]) => to)).toEqual(first.map(([to]) => to));
  expect(new Set([...first, ...moved].map(([, key]) => key)).size).toBe(2 * many);
});

/**
 * A comment is the same one at whatever revision its card stands, since an agent at work moves the card.
 *
 * Scenario: the reader sends a comment and nothing answers, though it was written. A turn notes a step
 * meanwhile, so that the card is read again two lines further on, with the comment on it; and the reader,
 * whose words stand in the box still, sends them once more.
 *
 * Expected behavior:
 * - the second goes under the key and the comment's id of the first, so that it is written once.
 */
test("a comment keeps its key though a turn moved the card meanwhile", async () => {
  const send = sender();
  const before = await read(CARD, [CREATED], { send });
  const lost = serve(inTurn("nothing"));
  await before.port.acts.comment("Mind the lag");
  const key = String(lost[0]?.key);
  const moved = {
    ...CARD,
    revision: CARD.revision + 2,
    comments: [...CARD.comments, comment(key, PEOPLE.jun, "Mind the lag")],
  };
  const { port, asked } = await read(moved, [CREATED], { send });
  asked.length = 0;
  const done = await port.acts.comment("Mind the lag");

  expect(done).toBe("done");
  expect(asked).toEqual([
    { to: `${COMMANDS}/comment`, body: { comment: key, body: "Mind the lag" }, key },
  ]);
  expect(asked).toEqual(lost);
});

/**
 * A kept key is that of one command: to one card, with all that was sent.
 *
 * Scenario: one page's sender sends an answer, a yes to the brief and a take-over, and nothing answers
 * any of them. The piece is read four times more, and the three are taken on each: as it was, then as
 * another card, with another question, and with another revision of its brief.
 *
 * Expected behavior:
 * - on the piece as it was, each goes under the key that it kept;
 * - on another card, none of them does;
 * - the answer to another question, and the yes to another revision, each has a key of its own.
 */
test("an act on another card, question or revision never goes under a kept key", async () => {
  const send = sender();
  const keysOn = async ({ card = "c-28", question = "k-1", revision = 3 }) => {
    const brief = { comment: "m-brief", revision, at: "2026-12-10T09:00:00Z" };
    const asks = [ask(question, "question", "When?")];
    const { port } = await read(
      { ...CARD, id: card, role: "needs_person", brief, asks },
      [line(8, PEOPLE.agent, "ask.put", { ask: question })],
      { send },
    );
    const asked = serve(() => "nothing");
    await port.acts.answer("night");
    await port.acts.accept();
    await port.acts.takeOver();
    const [answer, accept, take] = asked.map(({ key }) => key);
    return { answer, accept, take };
  };
  const kept = await keysOn({});
  const same = await keysOn({});
  const card = await keysOn({ card: "c-29" });
  const question = await keysOn({ question: "k-2" });
  const revision = await keysOn({ revision: 4 });

  expect(same).toEqual(kept);
  expect(new Set([kept.take, card.take]).size).toBe(2);
  expect(new Set([kept.answer, card.answer, question.answer]).size).toBe(3);
  expect(new Set([kept.accept, card.accept, revision.accept]).size).toBe(3);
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
