// SPDX-License-Identifier: Apache-2.0
// What the reader may not do on a piece: how its page draws an act that their role does not hold, and the
// permission by which its adapter says so of each act.
import { PERMISSION_VALUES } from "firstorder/contracts/permissions";
import type { KnownPermission } from "firstorder/contracts/permissions";
import { afterEach, expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import {
  answered,
  brief,
  paused,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import type { Acts, PiecePort } from "../../src/pages/piece/port.ts";
import { ask, CARD, CREATED, line, PEOPLE } from "../helpers/card.ts";
import { partsAs, wordsOf } from "../helpers/markup.ts";
import { still } from "../helpers/piece.tsx";
import { pressesOf } from "../helpers/presses.ts";
import { read } from "../helpers/read.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** Returns a port whose reader's role does not hold some acts. */
function without(port: PiecePort, ...acts: readonly (keyof Acts)[]): PiecePort {
  const off = Object.fromEntries(acts.map((act) => [act, false]));
  return { ...port, may: { role: "member", holds: { ...port.may.holds, ...off } } };
}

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
 *   the act's own words, or after the last of them where the act has several;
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

  expect(off.map((lines) => lines.filter((one) => one.startsWith('"')))).toEqual([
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
 * - the head has one reason for the two, which names both and stands between them and More, and so has the
 *   ask for its answers;
 * - in the menu, where each act is heard by itself, each has its own.
 */
test("acts that are off for one cause say it once", () => {
  const held = without(question, "pause", "takeOver");
  const cause = "Your role, member, does not hold";

  expect(offIn(held, "desk")).toEqual([["Pause", "Take over", `${cause} pause or take over.`]]);
  expect(wordsOf(Body({ port: held, width: "desk", holding: still() }))).toContain(
    `Pause Take over ${cause} pause or take over. More`,
  );
  expect(offIn(without(brief, "accept", "askForChanges"), "desk")).toEqual([
    ["Accept", "Ask for changes", `${cause} accept or ask for changes.`],
  ]);
  expect(offIn(held, "phone", true)).toEqual([
    ["Pause", `${cause} pause.`],
    ["Take over", `${cause} take over.`],
  ]);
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

/** Each permission that an act of the page's asks, with the acts that a reader without it may not take, on a card that waits to start and on one that waits for a yes. */
const ASKS: readonly (readonly [KnownPermission, readonly string[], readonly string[]])[] = [
  ["card.accept", ["accept"], ["accept"]],
  ["card.comment", ["askForChanges", "comment"], ["askForChanges", "comment"]],
  ["card.pause", ["pause", "resume"], ["pause", "resume"]],
  ["card.take", ["takeOver", "handBack"], ["takeOver", "handBack"]],
  ["card.close", ["close"], []],
  ["card.decline", [], ["close"]],
  ["card.reopen", ["reopen"], ["reopen"]],
];

/** The permissions of a role that reads what there is and may act on none of it. */
const READS: readonly KnownPermission[] = ["card.read", "board.read", "lake.read", "policy.read"];

/** Returns the acts of the page that a reader may not take, but the restart, which no permission is published of, so that nobody may. */
function lacks({ may }: PiecePort): string[] {
  const acts = Object.entries(may.holds).filter(([act]) => act !== "restart");
  return acts.flatMap(([act, holds]) => (holds ? [] : [act]));
}

/**
 * Whether the reader may take an act is said by the permission that the server asks for it.
 *
 * Scenario: a card that waits to start, and one that waits for a yes to its brief, are each read by someone
 * who holds every permission but one, in turn, and by someone who holds them all.
 *
 * Expected behavior:
 * - each lacks the acts whose command asks that permission, and no other: Close asks for that of a decline
 *   on the card that waits for a yes, and for that of a close on the other;
 * - whoever holds them all lacks none but the restart, and the page names the role that the reader has.
 */
test.for(ASKS)("whoever does not hold %s lacks the acts that ask it", async (row) => {
  const [permission, toStart, forAYes] = row;
  const waits = {
    ...CARD,
    role: "waiting_for_yes",
    asks: [ask("k-1", "acceptance", "It is small.")],
  };
  const put = line(2, PEOPLE.agent, "ask.put", { ask: "k-1" });
  const may = { role: "viewer", holds: PERMISSION_VALUES.filter((one) => one !== permission) };
  const starting = await read(CARD, [CREATED], { may });
  const pending = await read(waits, [put], { may });
  const all = await read(CARD, [CREATED]);

  expect([lacks(starting.port), lacks(pending.port), lacks(all.port)]).toEqual([
    toStart,
    forAYes,
    [],
  ]);
  expect(all.port.may.holds.restart).toBe(false);
  expect(starting.port.may.role).toBe("viewer");
});

/**
 * Whoever holds nothing on a card may do nothing on it, and their role is said to be none.
 *
 * Scenario: a card that waits to start is read by somebody to whom no grant gives a role there; and a card of a
 * server that does not say what its reader may do is read.
 *
 * Expected behavior:
 * - both may take no act of the page's that a role holds, by the role `none`.
 */
test("whoever has no role may take no act", async () => {
  const { may: _may, ...silent } = CARD;
  const granted = await read({ ...CARD, may: { holds: [], answers: [] } }, [CREATED]);
  const untold = await read(silent, [CREATED]);
  const given = [granted.port, untold.port];

  const { answer: _answer, restart: _restart, ...acts } = granted.port.may.holds;
  expect(given.map(({ may }) => may.role)).toEqual(["none", "none"]);
  expect(given.map((port) => lacks(port))).toEqual([Object.keys(acts), Object.keys(acts)]);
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

  const { answer, restart, ...others } = port.may.holds;
  expect([answer, restart]).toEqual([true, false]);
  expect(lacks(port)).toEqual(Object.keys(others));
  expect(port.piece.asks).toMatchObject({ kind: "question", question: "When?" });
});

/**
 * An ask that the reader may not answer is off, though their role holds the permission to answer.
 *
 * Scenario: a card whose question waits for its engineer, and one whose brief waits for a yes, are read by
 * the engineer, whom the server tells that they may answer another ask of the card's alone.
 *
 * Expected behavior:
 * - both may neither answer nor accept, and may take every other act.
 */
test("an ask that the reader may not answer is off", async () => {
  const may = { answers: ["k-9"] };
  const put = line(2, PEOPLE.agent, "ask.put", { ask: "k-1" });
  const asked = await read(
    { ...CARD, role: "needs_person", asks: [ask("k-1", "question", "When?")] },
    [put],
    { may },
  );
  const wanted = await read(
    { ...CARD, role: "waiting_for_yes", asks: [ask("k-1", "acceptance", "It is small.")] },
    [put],
    { may },
  );

  expect([lacks(asked.port), lacks(wanted.port)]).toEqual([
    ["answer", "accept"],
    ["answer", "accept"],
  ]);
});
