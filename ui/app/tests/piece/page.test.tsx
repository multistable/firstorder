// SPDX-License-Identifier: Apache-2.0
// The page of a piece, held by its markup to its signed boards, as the list of departures has a page draw
// them, and what the page adds to them once its reader opens something.
import { expect, test } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import {
  answered,
  atWork,
  brief,
  commentSent,
  paused,
  quarantined,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import type { Piece, PiecePort } from "../../src/pages/piece/port.ts";
import { boardAt, pageAs, partsAs, partsAt, wordsOf } from "../helpers/markup.ts";
import { DARK } from "../helpers/page.tsx";
import { framed, still } from "../helpers/piece.tsx";
import { keysIn } from "../helpers/presses.ts";

/**
 * The height of a page that is laid out as one screen. A board writes that of the window that it was
 * drawn in, and the page that of its reader's: the command `screens` holds that the two are one.
 */
const HEIGHT = /(?<=^div \.col )(?:min-)?height: calc\([^;]*\)/u;

/** Returns an outline that says of a screen that it has a height, and not which. */
function anyHeight(lines: readonly string[]): string[] {
  return lines.map((line) => line.replace(HEIGHT, "a screen's height"));
}

/** Each state that was signed at both widths, by its board. */
const STATES = [
  ["piece-10-at-work", atWork],
  ["piece-22-comment-sent", commentSent],
  ["piece-16-question", question],
  ["piece-24-waiting", waiting],
  ["piece-26-brief", brief],
  ["piece-30-paused", paused],
  ["piece-34-quarantined", quarantined],
  ["piece-36-answered", answered],
] as const;

/**
 * Each state of a piece's page is drawn as its signed board draws it, at both widths.
 *
 * Scenario: each of the eight states that were signed at a desk and on a phone is drawn from the data of
 * its board, at both widths, in light.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test.for(STATES)("%s is drawn as its signed board draws it", ([board, port]) => {
  expect(anyHeight(pageAs(framed(port, "desk")))).toEqual(anyHeight(boardAt(board, 1440)));
  expect(anyHeight(pageAs(framed(port, "phone")))).toEqual(anyHeight(boardAt(board, 390)));
});

/**
 * The state that was signed in dark too is drawn in dark as its boards there draw it.
 *
 * Scenario: the piece whose agent is at work is drawn in dark, at both widths.
 *
 * Expected behavior:
 * - the page has every element and every text of the dark board, in its order, and no other, its theme
 *   among them.
 */
test("a piece at work is drawn in dark as its signed boards draw it", () => {
  const board = "piece-10-at-work";

  const desk = pageAs(framed(atWork, "desk", still(), DARK));
  const phone = pageAs(framed(atWork, "phone", still(), DARK));

  expect(anyHeight(desk)).toEqual(anyHeight(boardAt(board, 1440, "dark")));
  expect(anyHeight(phone)).toEqual(anyHeight(boardAt(board, 390, "dark")));
  expect(desk[0]).toContain("data-theme=dark");
});

/**
 * A piece that its reader took over is drawn as its signed board draws it.
 *
 * Scenario: the state, which was signed at a desk alone, is drawn from the data of its board.
 *
 * Expected behavior:
 * - the page has every element and every text of the board, in its order, and no other.
 */
test("a piece taken over is drawn as its signed board draws it", () => {
  expect(pageAs(framed(takenOver, "desk"))).toEqual(boardAt("piece-32-taken-over", 1440));
});

/**
 * On a phone, what the page leaves out at first is what the board of the desk draws there.
 *
 * Scenario: the paused piece is drawn on a phone with its earlier lines and its checks opened.
 *
 * Expected behavior:
 * - its first line and its three checks are the desk's, and stand in the desk's words.
 */
test("a phone opens what the board of the desk draws", () => {
  const shut = wordsOf(framed(paused, "phone"));
  const opened = wordsOf(framed(paused, "phone", still({ earlier: true, proof: true })));

  const lines = ["Running the migration on the replica 10\u00A0Dec\u00A016:10"];
  const checks = ["the billing tests on 17 passed", "billing read-only under a minute pending"];
  expect([...lines, ...checks].filter((words) => shut.includes(words))).toEqual([]);
  expect([...lines, ...checks].filter((words) => !opened.includes(words))).toEqual([]);
});

/** What the menu More and Close open, each by the board that was signed for it alone and the part that draws it there. */
const OPENED = [
  ["piece-40-more-open", "floats", { menu: true }],
  ["piece-42-close-confirm", "k-preview", { closing: true }],
] as const;

/**
 * The open menu and the second step of Close are drawn as their signed boards draw them, at both widths.
 *
 * Scenario: the piece that asks its reader something, which takes the acts of the boards' piece, is drawn
 * with its menu open, and then with the second step of Close, at both widths.
 *
 * Expected behavior:
 * - each board draws the part once;
 * - the page's part has every element and every text of the board's, in its order, and no other: the acts
 *   of the menu, More as it stands open, what closing does, and the label of its reason.
 */
test.for(OPENED)("%s is drawn as its signed board draws it", ([board, part, held]) => {
  const desk = partsAt(board, 1440, part);
  const phone = partsAt(board, 390, part);

  expect([desk.length, phone.length]).toEqual([1, 1]);
  expect(partsAs(framed(question, "desk", still(held)), part)).toEqual(desk);
  expect(partsAs(framed(question, "phone", still(held)), part)).toEqual(phone);
});

/** Returns the paused piece's port, with other facts in the place of its own. */
function pausedWith(facts: Partial<Piece>): PiecePort {
  return { ...paused, piece: { ...paused.piece, ...facts } };
}

/**
 * A brief that is drawn whole has its paragraphs apart, and no press beside it.
 *
 * Scenario: a brief of three paragraphs is drawn: unfolded, on a piece that is paused, and as it waits for
 * the reader to accept it.
 *
 * Expected behavior:
 * - each paragraph is an element of its own, in their order, one after the other;
 * - the press that unfolds a brief is gone.
 */
test("a whole brief is drawn a paragraph each", () => {
  const whole = { opens: "Move the writes.", rest: ["Keep the last number.", "Write the undo."] };
  const pages = [
    framed(pausedWith({ brief: whole }), "desk", still({ brief: true })),
    framed(pausedWith({ brief: whole, standing: brief.piece.standing }), "desk"),
  ].map((page) => pageAs(page));

  const paragraphs = [whole.opens, ...whole.rest].flatMap((says) => [
    "p .k-text-m .now",
    `"${says}"`,
  ]);
  expect(pages.map((page) => page.slice(page.indexOf(`"${whole.opens}"`) - 1).slice(0, 6))).toEqual(
    [paragraphs, paragraphs],
  );
  expect(pages.flat()).not.toContain('"more"');
});

/**
 * Two lines that say the same are two lines.
 *
 * Scenario: the paused piece is drawn with two notes that say one thing at one instant.
 *
 * Expected behavior:
 * - React is given a key for each, which no other line has.
 */
test("two equal lines have a key each", () => {
  const note = { kind: "note", at: "2026-12-11T10:45:00Z", says: "Running the tests" } as const;
  const port = pausedWith({ activity: [note, note] });

  expect(new Set(keysIn(Body({ port, width: "desk", holding: still() }), "k-trace")).size).toBe(2);
});

/**
 * What someone wrote is drawn as a person's words or as an agent's.
 *
 * Scenario: the paused piece is drawn with a person's comment that has not reached the agent, one that
 * has, their question for one person, and a comment and a question for everyone from the piece's agent
 * and from the agent on Jun Hale's laptop.
 *
 * Expected behavior:
 * - a person's words stand under their initials and their name, and their comment says whether it
 *   reached the agent, and their question whom it asks;
 * - an agent's stand under no initials, are said to be the agent's or a person's agent's, and say
 *   nothing of reaching the agent.
 */
test("what someone wrote is drawn as theirs", () => {
  const at = "2026-12-11T12:00:00Z";
  const says = "Mind the lag.";
  const tomas = { kind: "person", name: "Tomás Reyes" } as const;
  const agent = { kind: "agent" } as const;
  const juns = { kind: "agent", of: "Jun Hale" } as const;
  const port = pausedWith({
    activity: [
      { kind: "comment", at, by: tomas, says },
      { kind: "comment", at, by: tomas, says, reached: "2026-12-11T12:30:00Z" },
      { kind: "asked", at, by: tomas, to: "Mira Okafor", says },
      { kind: "comment", at, by: agent, says },
      { kind: "asked", at, by: juns, to: undefined, says },
    ],
  });
  const words = partsAs(framed(port, "desk"), "k-comment").map((lines) =>
    lines.filter((one) => one.startsWith('"')).map((one) => one.slice(1, -1)),
  );

  expect(words).toEqual([
    ["TR", "Tomás Reyes", "12:00", says, "not yet reached"],
    ["TR", "Tomás Reyes", "12:00", says, "reached the agent at 12:30"],
    ["TR", "Tomás Reyes asked Mira Okafor", "12:00", says],
    ["The agent", "12:00", says],
    ["Jun Hale's agent asked", "12:00", says],
  ]);
});

/**
 * A page says "you" of its reader, and of nobody else who has their name.
 *
 * Scenario: the paused piece is drawn for Jun Hale, paused by them, then by another Jun Hale.
 *
 * Expected behavior:
 * - the first says that you paused it, and the second that Jun Hale did.
 */
test("another person of the reader's name is not you", () => {
  const says = [true, false].map((you) => {
    const at = "2026-12-11T11:34:00Z";
    const port = pausedWith({ standing: { kind: "paused", by: { name: "Jun Hale", you }, at } });
    return wordsOf(framed(port, "desk"));
  });

  expect(says.map((words) => /Paused by (?:you|Jun Hale)/u.exec(words)?.[0])).toEqual([
    "Paused by you",
    "Paused by Jun Hale",
  ]);
});

/**
 * A refusal stands where its act was taken, and says what the server wrote and no word of the page's.
 *
 * Scenario: the page is drawn four times with one refusal: of an act of the head, of an answer, of the
 * second step of Close and of a comment.
 *
 * Expected behavior:
 * - each page holds one alert more than the page without it, whose words are the refusal's own;
 * - each stands after the last thing that its act's place holds, or before the two presses of Close's
 *   second step.
 */
test("a refusal says the server's words, where the act was taken", () => {
  const refused = {
    message: "The ask is settled already.",
    code: "already_settled",
    class: "conflict",
    retryable: false,
    fix: "Read the card again.",
  };
  const alert = [
    "div role=alert",
    "div .k-problem",
    "div .k-problem-head",
    "span .k-problem-title",
    '"The ask is settled already."',
    "span .k-problem-meta",
    '"conflict · already_settled · retryable: no"',
    "span .k-problem-fix",
    '"Read the card again."',
  ];
  const before = (["head", "ask", "closing", "comment"] as const).map((at) => {
    const closing = at === "closing";
    const without = pageAs(framed(question, "desk", still({ closing })));
    const page = pageAs(framed(question, "desk", still({ closing }, { refusal: { at, refused } })));
    const stands = page.indexOf("div role=alert");
    expect(page.toSpliced(stands, alert.length)).toEqual(without);
    expect(page.slice(stands, stands + alert.length)).toEqual(alert);
    return [at, page[stands - 1], page[stands + alert.length]];
  });

  expect(before).toEqual([
    ["head", '"More"', "div .grid"],
    ["ask", '"By the day they were made"', "p .k-text-m .now"],
    ["closing", "textarea .k-input .k-input--multi rows=2", "div .k-preview-acts"],
    ["comment", '"Send"', "aside .col"],
  ]);
});
