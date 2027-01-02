// SPDX-License-Identifier: Apache-2.0
// The page of a piece, held by its markup to its signed boards, as the list of departures has a page draw
// them, and what the page adds to them once its reader opens something.
import { expect, test, vi } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import {
  answered,
  atWork,
  brief,
  commentSent,
  inLine,
  paused,
  quarantined,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import { Without } from "../../src/pages/piece/piece.tsx";
import type { NoPiece, Piece, PiecePort } from "../../src/pages/piece/port.ts";
import { boardAt, less, pageAs, partsAs, partsAt, wordsOf } from "../helpers/markup.ts";
import { DARK, told } from "../helpers/page.tsx";
import { framed, headActs, LATE, recorded, still } from "../helpers/piece.tsx";
import { keysIn, press } from "../helpers/presses.ts";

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
  ["piece-50-why", inLine],
  ["piece-26-brief", brief],
  ["piece-30-paused", paused],
  ["piece-36-answered", answered],
] as const;

/**
 * Each state of a piece's page is drawn as its signed board draws it, at both widths.
 *
 * Scenario: each of the eight states that were signed at a desk and on a phone, but for that of a piece
 * that was put aside, is drawn from the data of its board, at both widths, in light.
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

/** Returns the board of a piece that was put aside without what a page that is only read has not: its acts, the ask for its reader's word, so that nothing is lit, and the comment's box; and without its last line, which says that the platform stopped it. */
function unacted(columns: 390 | 1440): string[] {
  const board = "piece-34-quarantined";
  return less(
    boardAt(board, columns),
    headActs(partsAt(board, columns, "row")),
    ...partsAt(board, columns, "k-event").slice(-1),
    ...["k-items", "k-comment-box"].flatMap((part) => partsAt(board, columns, part)),
  ).map((line) => line.replace("data-lit=yes", "data-lit=no"));
}

/**
 * A piece that was put aside says so in the server's words, and is drawn as its signed board for the rest.
 *
 * Scenario: the piece is drawn at both widths, from a port that gives no act, with as many lines as its board has
 * there. Its board has the platform stop it, and asks its reader to clear it or to close it.
 *
 * Expected behavior:
 * - under the title stands the server's own sentence, whole;
 * - the rest of the page has every element and every text of the board, in its order, and no other, but for the
 *   acts, what the board asks, and the line that the platform stopped it, which nothing says.
 */
test.for([
  ["desk", 1440, 3],
  ["phone", 390, 2],
] as const)("a piece that was put aside says so in the server's words, on a %s", (given) => {
  const [width, columns, many] = given;
  const { piece } = quarantined;
  const activity = piece.activity.slice(-many);
  const page = pageAs(framed({ ...quarantined, acts: {}, piece: { ...piece, activity } }, width));
  const says =
    'The tag "quarantined" keeps agents off the card. One can work on it again once the tag is taken off.';
  const at = page.indexOf(`"${says}"`) - 1;

  expect(page.slice(at - 1, at + 2)).toEqual([
    '"Import the old orders"',
    "p .k-text-m .now",
    `"${says}"`,
  ]);
  expect(page.toSpliced(at, 2)).toEqual(unacted(columns));
});

/** That the server is out of reach, and was from the first. */
const AWAY = { kind: "out-of-reach", read: undefined, tryAgain: vi.fn<() => void>() } as const;

/** What a page says that has no piece to draw, by what its port has of that. */
const NONE: readonly (readonly [string, Partial<NoPiece>, string])[] = [
  ["is read", {}, "Reading"],
  [
    "the server refused",
    { refused: { message: "No card has this key.", code: "no_card", class: "not_found" } },
    "No card has this key. not_found · no_card",
  ],
  ["could not be read, since the server is away", { inForce: AWAY }, ""],
];

/**
 * A page with no piece says why, and draws nothing of one.
 *
 * Scenario: the page is drawn of a piece that is being read, of one that the server refused, and of one that was
 * never read since the server is out of reach.
 *
 * Expected behavior:
 * - the first says that it is read, the second what the server wrote alone, and the third nothing, since the
 *   bar's own line says that the server is away.
 */
test.for(NONE)("a piece that %s has a page that says so", ([, has, says]) => {
  const { piece: _piece, may: _may, acts: _acts, ...frame } = waiting;

  expect(wordsOf(Without({ port: { ...frame, ...has } }))).toBe(says);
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
    framed(pausedWith({ brief: whole, asks: brief.piece.asks }), "desk"),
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
 * Scenario: the paused piece is drawn with a person's comment that has not reached the agent, one that has, and
 * one of which that is not known; their question for one person; a comment of a person whom nobody named; and a
 * comment of the piece's agent, and a question for everyone of the agent on Jun Hale's laptop.
 *
 * Expected behavior:
 * - a person's words stand under their initials and their name, and their comment says whether it
 *   reached the agent, where that is known, and their question whom it asks;
 * - those of a person whom nobody named stand under their part, and no initials;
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
      { kind: "comment", at, by: tomas, says, reached: false },
      { kind: "comment", at, by: tomas, says, reached: "2026-12-11T12:30:00Z" },
      { kind: "comment", at, by: tomas, says },
      { kind: "asked", at, by: tomas, to: "Mira Okafor", says },
      { kind: "comment", at, by: { kind: "part", name: "The reporter" }, says },
      { kind: "comment", at, by: agent, says },
      { kind: "asked", at, by: juns, to: undefined, says },
    ],
  });
  const page = framed(port, "desk", still({ earlier: true }));
  const words = partsAs(page, "k-comment").map((lines) =>
    lines.filter((one) => one.startsWith('"')).map((one) => one.slice(1, -1)),
  );

  expect(words).toEqual([
    ["TR", "Tomás Reyes", "12:00", says, "not yet reached"],
    ["TR", "Tomás Reyes", "12:00", says, "reached the agent at 12:30"],
    ["TR", "Tomás Reyes", "12:00", says],
    ["TR", "Tomás Reyes asked Mira Okafor", "12:00", says],
    ["The reporter", "12:00", says],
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
 * Everybody who paused a piece is said, the first first, each in a line of their own.
 *
 * Scenario: the paused piece is drawn as its board has it, paused by its reader, and by Mira Okafor after them.
 *
 * Expected behavior:
 * - the head has the line of its board, and after it one of the same form for Mira, with her own instant.
 */
test("the others who paused a piece are said too", () => {
  const also = [{ by: { name: "Mira Okafor", you: false }, at: "2026-12-11T12:05:00Z" }];
  const standing = { kind: "paused", by: { name: "Jun Hale", you: true }, also } as const;
  const port = pausedWith({ standing: { ...standing, at: "2026-12-11T11:34:00Z" } });
  const [board] = partsAs(framed(paused, "desk"), "k-text-m");
  const [first, second] = partsAs(framed(port, "desk"), "k-text-m");

  expect(first).toEqual(board);
  expect(second).toEqual(
    board?.map((one) => one.replace("by you", "by Mira Okafor").replace("11:34", "12:05")),
  );
});

/**
 * A refusal stands where its act was taken, and says what the server wrote and no word of the page's.
 *
 * Scenario: the page is drawn three times with one refusal: of an act of the head, of the second step of
 * Close and of a comment.
 *
 * Expected behavior:
 * - each page holds one alert more than the page without it, whose words are the refusal's own;
 * - each stands after the last thing that its act's place holds, or before the two presses of Close's
 *   second step.
 */
test("a refusal says the server's words, where the act was taken", () => {
  const refused = {
    message: "It is paused already.",
    code: "already_paused",
    class: "conflict",
    retryable: false,
    details: { since: "11:34", by: "Jun Hale" },
  };
  const alert = [
    "div role=alert",
    "div .k-problem",
    "div .k-problem-head",
    "span .k-problem-title",
    '"It is paused already."',
    "span .k-problem-meta",
    '"conflict · already_paused · retryable: no"',
    "span .k-problem-meta",
    '"since: 11:34 · by: Jun Hale"',
  ];
  const before = (["head", "closing", "comment"] as const).map((at) => {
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
    ["closing", "textarea .k-input .k-input--multi rows=2", "div .k-preview-acts"],
    ["comment", '"Send"', "aside .col"],
  ]);
});

/** Reads nothing again: a page that is only drawn is pressed by nobody. */
function readAgain(): void {
  // no test presses what it draws so
}

/** Two more refusals of an answer: the ask is there no more, and the answer itself does not hold. */
const GONE = {
  message: "No ask has this id.",
  code: "no_ask",
  class: "not_found",
  details: { ask: "refunds-day" },
};
const EMPTY = { message: "The words are empty.", code: "empty_words", class: "invalid" };

/** Returns the code of a refusal as the ask's line says it. */
function coded(code: string): string[] {
  return ["span .k-mono-s .note", `"${code}"`];
}

/** The question, as the ask's own line says it. */
const QUESTION = [
  "p .k-text-s .now",
  '"Count the refunds by the day they settled, or by the day they were made?"',
] as const;

/** The press that reads the page again, and the two answers of the question. */
const AGAIN = ["button .k-button .k-button--quiet .k-button--small type=button", '"Read it again"'];
const BOTH = [
  "button .k-button .k-button--person .k-button--small type=button",
  '"By the day they settled"',
  "button .k-button .k-button--quiet .k-button--small type=button",
  '"By the day they were made"',
];

/** Each way that an answer is refused, on a page that can be read again or not: the refusal, what its line says after the message, and what the ask has of its question and of presses. */
const REFUSALS = [
  ["since the piece moved on", { ...question, readAgain }, LATE, coded(LATE.code), [], AGAIN],
  ["since its ask is gone", { ...question, readAgain }, GONE, coded(GONE.code), [], AGAIN],
  ["on a page that cannot be read again", question, LATE, coded(LATE.code), QUESTION, BOTH],
  ["for its own words", { ...question, readAgain }, EMPTY, coded(EMPTY.code), QUESTION, BOTH],
  [
    "by none, since nothing answered",
    { ...question, readAgain },
    { message: "No." },
    [],
    QUESTION,
    BOTH,
  ],
] as const;

/**
 * The refusal of an answer stands in the ask itself, with the next move.
 *
 * Scenario: the page that asks its reader something is drawn with their answer refused: since the piece
 * moved on, from a port that can be read again and from one that cannot; since the ask is gone; for what the
 * answer says; and then where nothing answered.
 *
 * Expected behavior:
 * - the ask is as it was before the answer, but for a line that says the refusal's message in bold, with its
 *   code where it has one and none of its details, and that is read out;
 * - where another reading can help, and the page can be read again, that line stands in the place of the
 *   question, and one press in the place of the answers, which reads the page again;
 * - else the question stands with the line beneath it, and its answers, to be pressed again.
 */
test.for(REFUSALS)(
  "an answer that was refused %s is drawn in its ask",
  ([, port, refused, code, asks, presses]) => {
    const holding = still({}, { refusal: { at: "ask refunds-day", refused } });
    const page = Body({ port, width: "desk", holding });
    const before = partsAs(framed(question, "desk"), "k-item").flat();

    expect(partsAs(page, "k-item").flat()).toEqual([
      ...before.slice(0, before.indexOf(QUESTION[1]) - 1),
      ...asks,
      "p .k-text-s .now role=alert",
      "b",
      `"${refused.message}"`,
      ...code,
      "div .k-item-acts",
      ...presses,
    ]);
    expect(partsAs(page, "k-problem")).toEqual([]);
  },
);

/**
 * The press "Read it again" reads the page again, and takes no act.
 *
 * Scenario: an answer was refused since the piece moved on, and the press that stands in the answers' place is taken.
 *
 * Expected behavior:
 * - the port is asked to read again, once, at that ask, and none of its acts is called;
 * - the page is told that the refusal at that ask goes, and nothing else of what it holds changes.
 */
test("Read it again reads the page again", () => {
  const reads = vi.fn<(at: string) => void>();
  const { port, calls } = recorded({ ...question, readAgain: reads });
  const { holding, taken, changes } = told<Held, ActPlace>(AT_FIRST);
  const refusal = new Map([["ask refunds-day" as const, { refused: LATE, of: undefined }]]);
  press(Body({ port, width: "desk", holding: { ...holding, refusal } }), "Read it again");

  expect(reads.mock.calls).toEqual([["ask refunds-day"]]);
  expect([...calls, ...taken]).toEqual([]);
  expect(changes).toEqual([[{}, "ask refunds-day"]]);
});
