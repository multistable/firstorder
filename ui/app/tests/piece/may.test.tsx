// SPDX-License-Identifier: Apache-2.0
// What the reader may not do on a piece: how its page draws an act that their role does not hold, and who may take
// none, or the answer of an ask alone; and whose an ask is that they may not answer, whatever their role holds. By which
// permission each act goes stands in `adapter/given.test.ts`.
import { afterEach, expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { waits } from "../../src/pages/piece/drawn.ts";
import {
  answered,
  brief,
  paused,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { ask, CARD, CREATED, line, PEOPLE } from "../helpers/card.ts";
import { partsAs, wordsOf } from "../helpers/markup.ts";
import { still, without } from "../helpers/piece.tsx";
import { pressesOf } from "../helpers/presses.ts";
import { read } from "../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Whether a line of a part is a word of it, but for More, which is no act and stands beside those that are off. */
const SAYS = /^"(?!More"$)/u;

/** Each act, on a piece that offers it, at a width and with what is open: the presses of the act, and what the page calls it. */
const ACTS = [
  ["pause", question, "desk", {}, ["Pause"], "pause"],
  ["resume", paused, "desk", {}, ["Resume"], "resume"],
  ["takeOver", question, "desk", {}, ["Take over"], "take over"],
  ["takeOver", question, "phone", { menu: true }, ["Take over"], "take over"],
  ["handBack", takenOver, "desk", {}, ["Hand back"], "hand back"],
  ["reopen", answered, "phone", {}, ["Reopen"], "reopen"],
  [
    "answer",
    question,
    "desk",
    {},
    ["By the day they settled", "By the day they were made"],
    "answer",
  ],
  ["accept", brief, "desk", {}, ["Accept"], "accept"],
  ["askForChanges", brief, "phone", {}, ["Ask for changes"], "ask for changes"],
  ["restart", waiting, "desk", { menu: true }, ["Restart"], "restart"],
  ["close", waiting, "desk", { menu: true }, ["Close"], "close"],
  ["close", waiting, "desk", { closing: true }, ["Close"], "close"],
] as const;

/**
 * An act that the reader's role does not hold stays in its place, off, and says why: the role, and the act.
 *
 * Scenario: a piece that offers each act is drawn, in its buttons, in its menu and in the second step of
 * Close, for a reader whose role holds every act but that one, and for one whose role holds them all.
 *
 * Expected behavior:
 * - the two pages say the same words in the same order, but for the reason, which stands once, right after
 *   the act's own words, or after the last of them where the act has several, and after More where that stands
 *   beside them;
 * - the act has no press of its own but one of the menu's, which the kit takes nowhere, and every other act
 *   has the press that it had;
 * - the second page says no such thing.
 */
test.for(ACTS)("%s is off where the role does not hold it", ([act, port, width, held, ...says]) => {
  const [words, named] = says;
  const why = `Your role, member, does not hold ${named}.`;
  const [all, less] = [port, without(port, act)].map((one) =>
    Body({ port: one, width, holding: still(held) }),
  );
  const off = partsAs(less, "k-off");

  expect(off.map((lines) => lines.filter((one) => SAYS.test(one)))).toEqual([
    [...words, why].map((one) => `"${one}"`),
  ]);
  expect(wordsOf(less).replace(` ${why}`, "")).toBe(wordsOf(all));
  expect(pressesOf(less).filter((word) => !word.endsWith(why))).toEqual(
    pressesOf(all).filter((word) => !(words as readonly string[]).includes(word)),
  );
  expect(partsAs(all, "k-off")).toEqual([]);
});

/** Returns the words of each part of a page that is off, with its menu open or shut. */
function offIn(port: PiecePort, width: "desk" | "phone", menu = false): string[][] {
  return partsAs(Body({ port, width, holding: still({ menu }) }), "k-off").map((lines) =>
    lines.filter((one) => one.startsWith('"')).map((one) => one.slice(1, -1)),
  );
}

/**
 * Acts that are off for one cause say it once where they stand side by side.
 *
 * Scenario: a piece at which the reader may neither pause nor take over is drawn at a desk, and on a phone
 * with its menu open; and a brief whose two answers they may not give.
 *
 * Expected behavior:
 * - the head has one reason for the two, which names both and stands beneath them and More, and so has the
 *   ask for its answers;
 * - in the menu, where each act is heard by itself, each has its own.
 */
test("acts that are off for one cause say it once", () => {
  const held = without(question, "pause", "takeOver");
  const cause = "Your role, member, does not hold";

  expect(offIn(held, "desk")).toEqual([
    ["Pause", "Take over", "More", `${cause} pause or take over.`],
  ]);
  expect(offIn(without(brief, "accept", "askForChanges"), "desk")).toEqual([
    ["Accept", "Ask for changes", `${cause} accept or ask for changes.`],
  ]);
  expect(offIn(held, "phone", true)).toEqual([
    ["Pause", `${cause} pause.`],
    ["Take over", `${cause} take over.`],
  ]);
});

/**
 * An act that is on its way says so until it ends, though its reader may take it no more by then.
 *
 * Scenario: a piece is paused from its head, and while that is on its way a reading says that its reader may neither
 * pause nor take over.
 *
 * Expected behavior:
 * - the mark of the pause stands in the head, and no act there that is off.
 */
test("an act that is on its way says so, though its reader may take it no more", () => {
  const port = without(waiting, "pause", "takeOver");
  const sending = { at: "head", act: "pause", of: undefined } as const;
  const page = Body({ port, width: "desk", holding: still({}, { sending }) });

  expect(partsAs(page, "k-sent")).toHaveLength(1);
  expect(partsAs(page, "k-off")).toEqual([]);
});

/** Returns whether a comment's field and its Send are off, and the words of its box, of the box's lines. */
function boxOf(lines: readonly string[]): { off: boolean[]; words: string[] } {
  const controls = lines.filter((one) => /^(?:textarea|button) /u.test(one));
  return {
    off: controls.map((one) => / disabled=/u.test(one)),
    words: lines.filter((one) => one.startsWith('"')).map((one) => one.slice(1, -1)),
  };
}

/**
 * Whoever may not comment is not asked to write one.
 *
 * Scenario: a piece that waits to start is drawn for a reader who may not comment, and for one who may, at a
 * desk and on a phone.
 *
 * Expected behavior:
 * - for the first the comment's field is off, and so is Send, which stands last in its row as ever;
 * - the reason stands where the second reads when their words arrive, and nothing says that to the first.
 */
test.for(["desk", "phone"] as const)("a comment that may not be written, on a %s", (width) => {
  const boxes = [waiting, without(waiting, "comment")].map((port) =>
    boxOf(partsAs(Body({ port, width, holding: still() }), "k-comment-box").flat()),
  );

  expect(boxes).toEqual([
    { off: [false, false], words: ["Your words reach the agent when it starts.", "Send"] },
    { off: [true, true], words: ["Your role, member, does not hold comment.", "Send"] },
  ]);
});

/** The permissions of a role that reads what there is and may act on none of it. */
const READS = ["card.read", "board.read", "lake.read", "policy.read"];

/** Returns the acts of the page that a reader may not take. */
function lacks({ may }: PiecePort): string[] {
  return Object.entries(may.holds).flatMap(([act, holds]) => (holds ? [] : [act]));
}

/**
 * Whoever holds nothing on a card may do nothing on it, and the page says that no role of theirs holds it.
 *
 * Scenario: a card that waits to start is read by somebody to whom no grant gives a role there; and a card of a
 * server that does not say what its reader may do is read.
 *
 * Expected behavior:
 * - both may take no act of the page's, and the page names no role.
 */
test("whoever has no role may take no act", async () => {
  const { may: _may, ...silent } = CARD;
  const granted = await read({ ...CARD, may: { holds: [], answers: [] } }, [CREATED]);
  const untold = await read(silent, [CREATED]);

  for (const { port } of [granted, untold]) {
    expect(port.may.role).toBeUndefined();
    expect(lacks(port)).toEqual(Object.keys(port.acts));
    expect(offIn(port, "desk")).toEqual([
      ["Pause", "Take over", "More", "No role of yours holds pause or take over."],
    ]);
  }
});

/**
 * Whoever a question is put to may answer it, though their role holds no permission to answer.
 *
 * Scenario: a card whose question waits for everyone is read by a member, who may do no more than read, and
 * whom the server tells that they may answer that question.
 *
 * Expected behavior:
 * - they may answer, and take no other act of the page's.
 */
test("whoever a question is put to may answer it, whatever their role holds", async () => {
  const card = {
    ...CARD,
    role: "needs_person",
    asks: [ask("k-2", "question", "When?", { to: "everyone" })],
  };
  const { port } = await read(card, [line(2, PEOPLE.agent, "ask.put", { ask: "k-2" })], {
    may: { role: "member", holds: READS, answers: ["k-2"] },
  });

  const { answer, ...others } = port.may.holds;
  expect(answer).toBe(true);
  expect(lacks(port)).toEqual(Object.keys(others));
  expect(port.piece.asks).toMatchObject({ kind: "question", question: "When?" });
});

/** What a page draws of its one ask: whether it has the ask's words; what stands at its end, each answer and then why these are off; how many of its buttons a press or a key can reach; which of its answers the page takes anywhere; and whether it is lit by the ask. */
interface AskDrawn {
  readonly says: boolean;
  readonly ends: readonly string[];
  readonly reached: number;
  readonly taken: readonly string[];
  readonly lit: boolean;
}

/** Returns what a page draws of its one ask, whose words are `When?`. */
function askIn(port: PiecePort): AskDrawn {
  const page = Body({ port, width: "desk", holding: still() });
  const [body = []] = partsAs(page, "k-item");
  const ends = partsAs(page, "k-item-acts")
    .flat()
    .flatMap((one) => (one.startsWith('"') ? [one.slice(1, -1)] : []));
  return {
    says: body.includes('"When?"'),
    ends,
    reached: body.filter((one) => one.startsWith("button ") && !one.includes(" disabled=")).length,
    taken: pressesOf(page).filter((word) => ends.includes(word)),
    lit: waits(port.piece),
  };
}

/** An ask that is off for its reader: its answers, and beneath them why. */
function offFor(...ends: readonly string[]): AskDrawn {
  return { says: true, ends, reached: 0, taken: [], lit: false };
}

/** An ask that the server lets its reader not answer: its kind, whom it is for, its answers, and how the page says whose it is. */
const WHOSE = [
  ["question", "everyone", ["At night", "By day"], "It is everyone's to answer."],
  ["acceptance", "everyone", ["Accept", "Ask for changes"], "It is everyone's to answer."],
  ["question", "engineer", ["At night", "By day"], "It is yours to answer."],
] as const;

/** The acts that a piece which waits to start takes, whatever it asks. */
const OTHERS = ["takeOver", "comment", "pause", "close"];

/** Returns a card with one ask, read by its engineer, who may do this on it. */
async function askedOf(
  [kind, to]: (typeof WHOSE)[number],
  may: { readonly holds?: readonly string[]; readonly answers: readonly string[] },
): Promise<PiecePort> {
  const card = { ...CARD, asks: [ask("k-1", kind, "When?", { to })] };
  const { port } = await read(card, [line(2, PEOPLE.agent, "ask.put", { ask: "k-1" })], { may });
  return port;
}

/**
 * An ask that the reader may not answer, though their role holds the act, has its answers off, and says whose it is.
 *
 * Scenario: a card whose question or whose brief waits for everyone, and one whose question waits for its engineer, is
 * read by the engineer, whose role holds every act, and whom the server tells that they may answer another ask of the
 * card's alone.
 *
 * Expected behavior:
 * - the ask has its words and its answers, in their places, and beneath them whose it is to answer, and nothing of a
 *   role;
 * - no button of it can be pressed, by a key neither, and its answers are pressed nowhere else on the page;
 * - every other act of the piece can be taken, and the page is not lit, since the ask waits for somebody else.
 */
test.for(WHOSE)("a %s for %s that is not the reader's to answer", async (asked) => {
  const [, , answers, says] = asked;
  const port = await askedOf(asked, { answers: ["k-9"] });
  const off = new Set(lacks(port));

  expect(askIn(port)).toEqual(offFor(...answers, says));
  expect(Object.keys(port.acts).filter((act) => !off.has(act))).toEqual(OTHERS);
});

/**
 * Whose an ask is comes before what the reader's role holds, but where the ask is theirs alone.
 *
 * Scenario: the same cards are read by the engineer, whose role holds no act that answers, and whom the server tells
 * that they may answer nothing.
 *
 * Expected behavior:
 * - an ask for everyone says that it is everyone's, and nothing of the role, and no answer can be pressed;
 * - the question that is put to the engineer has its answers off too, and says that the role does not hold them, since
 *   that it is theirs would not say why.
 */
test.for(WHOSE)("a %s for %s that the reader's role does not hold either", async (asked) => {
  const [, to, answers, says] = asked;
  const port = await askedOf(asked, { holds: READS, answers: [] });
  const why = { everyone: says, engineer: "Your role, member, does not hold answer." }[to];

  expect(askIn(port)).toEqual({ ...offFor(...answers, why), lit: to === "engineer" });
});

/** Returns a piece that asks its reader something, as one whose ask is this person's to answer. */
function theirs(port: PiecePort, name: string): PiecePort {
  const { asks, ...piece } = port.piece;
  const whose = { name, you: false };
  return { ...port, piece: asks ? { ...piece, asks: { ...asks, whose } } : piece };
}

/** The two pieces that ask their reader something, each with its answers. */
const THEIRS = [
  ["question", question, ["By the day they settled", "By the day they were made"]],
  ["yes to its brief", brief, ["Accept", "Ask for changes"]],
] as const;

/**
 * An ask that is another person's to answer says so by their name, beneath its answers.
 *
 * Scenario: a piece that asks its reader something is drawn where that is Mira Okafor's to answer, for a reader whose
 * role holds every act, and for one whose role holds none that answers.
 *
 * Expected behavior:
 * - both read whose it is beneath the answers, which are off, and nothing of a role.
 */
test.for(THEIRS)("a %s that is another person's says whose it is", ([, port, answers]) => {
  const whose = theirs(port, "Mira Okafor");
  const says = "It is Mira Okafor's to answer.";

  for (const one of [whose, without(whose, "answer", "accept", "askForChanges")]) {
    expect(askIn(one)).toEqual({ ...offFor(...answers, says), says: false });
  }
});
