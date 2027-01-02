// SPDX-License-Identifier: Apache-2.0
// What the reader may not do on a piece: how its page draws an act that their role does not hold, and who may take
// none, or the answer of an ask alone; and whose an ask is that they may not answer though their role holds that. By
// which permission each act goes stands in `adapter/given.test.ts`.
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

/** Returns the words of a page's one ask, what stands at its end in place of its answers, and whether the page is lit by it. */
function askIn(port: PiecePort): { says: boolean; ends: string[]; presses: number; lit: boolean } {
  const page = Body({ port, width: "desk", holding: still() });
  const [body = []] = partsAs(page, "k-item");
  return {
    says: body.includes('"When?"'),
    ends: partsAs(page, "k-item-acts")
      .flat()
      .filter((one) => one.startsWith('"')),
    presses: body.filter((one) => one.startsWith("button ")).length,
    lit: waits(port.piece),
  };
}

/** An ask that the server lets its reader not answer: its kind, whom it is for, and how the page says whose it is. */
const WHOSE = [
  ["question", "everyone", "It is everyone's to answer."],
  ["acceptance", "everyone", "It is everyone's to answer."],
  ["question", "engineer", "It is yours to answer."],
] as const;

/**
 * An ask that the reader may not answer, though their role holds the act, has its words, no press, and whose it is.
 *
 * Scenario: a card whose question or whose brief waits for everyone, and one whose question waits for its engineer, is
 * read by the engineer, whom the server tells that they may answer another ask of the card's alone: once where their
 * role holds every act, and once where it holds none that answers.
 *
 * Expected behavior:
 * - the first has the ask's words and no press in it, and says whose it is to answer, and nothing of a role; it has
 *   every other act of the piece, and is not lit, since it waits for somebody else;
 * - the second has the answers in their places, off, and says that the role does not hold them.
 */
test.for(WHOSE)("a %s for %s that is not the reader's to answer", async ([kind, to, says]) => {
  const card = { ...CARD, asks: [ask("k-1", kind, "When?", { to })] };
  const lines = [line(2, PEOPLE.agent, "ask.put", { ask: "k-1" })];
  const held = await read(card, lines, { may: { answers: ["k-9"] } });
  const unheld = await read(card, lines, { may: { holds: READS, answers: [] } });

  expect(askIn(held.port)).toEqual({ says: true, ends: [`"${says}"`], presses: 0, lit: false });
  expect(lacks(held.port)).toEqual([]);
  expect(Object.keys(held.port.acts).toSorted()).toEqual(["close", "comment", "pause", "takeOver"]);
  const { ends, presses } = askIn(unheld.port);
  expect(presses).toBe(2);
  expect(ends.at(-1)).toContain("Your role, member, does not hold");
});

/** Returns the piece that asks its reader something, as one whose ask is this person's to answer. */
function theirs(name: string): PiecePort {
  const { answer: _answer, ...acts } = question.acts;
  const { asks, ...piece } = question.piece;
  const whose = { name, you: false };
  return { ...question, acts, piece: asks ? { ...piece, asks: { ...asks, whose } } : piece };
}

/**
 * An ask that is another person's to answer says so by their name.
 *
 * Scenario: the piece that asks its reader something is drawn where that is Mira Okafor's to answer.
 *
 * Expected behavior:
 * - the ask says so in the place of its answers.
 */
test("an ask that is another person's says whose it is", () => {
  expect(askIn(theirs("Mira Okafor"))).toMatchObject({
    ends: ['"It is Mira Okafor\'s to answer."'],
    presses: 0,
    lit: false,
  });
});
