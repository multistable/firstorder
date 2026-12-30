// SPDX-License-Identifier: Apache-2.0
// What each press of a piece's page does: one call of its port, or something that opens on the page.
import type { Width } from "firstorder-kit/text";
import { expect, test } from "vitest";

import { Body } from "../../src/pages/piece/body.tsx";
import { type ActPlace, AT_FIRST, type Held } from "../../src/pages/piece/drawn.ts";
import {
  answered,
  brief,
  paused,
  quarantined,
  question,
  takenOver,
  waiting,
} from "../../src/pages/piece/invented.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import type { Holding } from "../../src/shell/holding.tsx";
import { recorded, still } from "../helpers/piece.tsx";
import { press, pressesOf } from "../helpers/presses.ts";

/** What a press did: the calls of the port, where the act was taken and what it uses up, and each change of what the page holds, with the step that it opened or shut. */
interface Did {
  readonly calls: unknown[][];
  readonly taken: [at: ActPlace, spent: Partial<Held> | undefined][];
  readonly changes: [part: Partial<Held>, step?: ActPlace][];
}

/** Takes a press of a page that holds these things. */
function take(port: PiecePort, width: Width, words: string, held: Partial<Held> = {}): Did {
  const { port: kept, calls } = recorded(port);
  const taken: Did["taken"] = [];
  const changes: Did["changes"] = [];
  const holding: Holding<Held, ActPlace> = {
    held: { ...AT_FIRST, ...held },
    refusal: undefined,
    change: (part, step) => {
      changes.push(step === undefined ? [part] : [part, step]);
    },
    take: (at, act, spent) => {
      taken.push([at, spent]);
      void act();
    },
  };
  press(Body({ port: kept, width, holding }), words);
  return { calls, taken, changes };
}

/**
 * Each act of the page is one call of its port, its own, taken where the page draws it.
 *
 * Scenario: each press that acts is taken once, in a state that offers it: at a desk, and those of a
 * phone's menu there; with words in the comment's box, and a reason in the second step of Close.
 *
 * Expected behavior:
 * - each makes one call, of the act that its word names, with the option or the words that it takes;
 * - each says where it was taken, and what it uses up once it is done: the words that it sent, or the
 *   second step.
 */
test("each act is its own call of the port", () => {
  const words = "By the ledger's day";
  const acts = [
    take(question, "desk", "Pause"),
    take(question, "desk", "Take over"),
    take(question, "desk", "By the day they settled"),
    take(question, "desk", "By the day they were made"),
    take(question, "desk", "Send", { words }),
    take(question, "phone", "Pause", { menu: true }),
    take(question, "phone", "Take over", { menu: true }),
    take(brief, "desk", "Accept"),
    take(brief, "desk", "Ask for changes", { words }),
    take(paused, "desk", "Resume"),
    take(takenOver, "desk", "Hand back"),
    take(quarantined, "desk", "Clear it"),
    take(waiting, "desk", "Close", { closing: true, why: "Not needed" }),
    take(answered, "desk", "Reopen", { words }),
  ].map(({ calls, taken }) => calls.concat(taken));

  expect(acts).toEqual([
    [["pause"], ["head", undefined]],
    [["takeOver"], ["head", undefined]],
    [
      ["answer", "settled"],
      ["ask", undefined],
    ],
    [
      ["answer", "made"],
      ["ask", undefined],
    ],
    [
      ["comment", words],
      ["comment", { words: "" }],
    ],
    [["pause"], ["head", undefined]],
    [["takeOver"], ["head", undefined]],
    [["accept"], ["ask", undefined]],
    [
      ["askForChanges", words],
      ["ask", { words: "" }],
    ],
    [["resume"], ["head", undefined]],
    [["handBack"], ["head", undefined]],
    [["clear"], ["ask", undefined]],
    [
      ["close", "Not needed"],
      ["closing", { closing: false, why: "" }],
    ],
    [
      ["reopen", words],
      ["head", { words: "" }],
    ],
  ]);
});

/**
 * A press that opens something on the page calls nothing.
 *
 * Scenario: each press that opens or shuts is taken once: the menu, both ways; Close in the menu and
 * beside a stopped piece, and the way back from it; the rest of a brief; and, on a phone, the earlier
 * lines, and the checks both ways.
 *
 * Expected behavior:
 * - none makes a call of the port;
 * - each changes what the page holds, and nothing else of it;
 * - what opens or shuts the second step of Close says so, by the place where that step takes its act.
 */
test("a press that opens something calls nothing", () => {
  const opened = [
    take(paused, "desk", "More"),
    take(paused, "desk", "More", { menu: true }),
    take(paused, "desk", "Close", { menu: true }),
    take(quarantined, "desk", "Close it"),
    take(quarantined, "desk", "Cancel", { closing: true }),
    take(paused, "desk", "more"),
    take(paused, "phone", "earlier"),
    take(paused, "phone", "Checks"),
    take(paused, "phone", "Checks", { proof: true }),
  ];

  expect(opened.flatMap(({ calls, taken }) => [...calls, ...taken])).toEqual([]);
  expect(opened.map(({ changes }) => changes)).toEqual([
    [[{ menu: true }]],
    [[{ menu: false }]],
    [[{ menu: false }], [{ closing: true }, "closing"]],
    [[{ closing: true }, "closing"]],
    [[{ closing: false }, "closing"]],
    [[{ brief: true }]],
    [[{ earlier: true }]],
    [[{ proof: true }]],
    [[{ proof: false }]],
  ]);
});

/**
 * A press whose next step no signed board draws does nothing: Restart, which cannot be undone, and Trace.
 *
 * Scenario: Restart is taken in an open menu, at a desk and on a phone, from a port that gives it; then
 * each side of the control of Activity and Trace is taken. An act of a phone's menu is taken beside them.
 *
 * Expected behavior:
 * - Restart shuts the menu, as an act of it does, and calls nothing of the port;
 * - neither side of the control changes what the page holds, nor calls anything.
 */
test("Restart and Trace do nothing yet", () => {
  const shuts = [[{ menu: false }]];
  expect([
    take(paused, "desk", "Restart", { menu: true }),
    take(paused, "phone", "Restart", { menu: true }),
    take(paused, "phone", "Take over", { menu: true }),
  ]).toEqual([
    { calls: [], taken: [], changes: shuts },
    { calls: [], taken: [], changes: shuts },
    { calls: [["takeOver"]], taken: [["head", undefined]], changes: shuts },
  ]);
  expect([take(paused, "desk", "Activity"), take(paused, "desk", "Trace")]).toEqual([
    { calls: [], taken: [], changes: [] },
    { calls: [], taken: [], changes: [] },
  ]);
});

/**
 * A page whose port gives no restart and no trace draws neither.
 *
 * Scenario: the paused piece is drawn with its menu open, from a port that has no `restart` and whose
 * work cannot be read as a trace.
 *
 * Expected behavior:
 * - its presses are those of its board, but Restart, Activity and Trace.
 */
test("a page stands without Restart and Trace", () => {
  const { restart: _restart, ...acts } = paused.acts;
  const port = { ...paused, acts, piece: { ...paused.piece, traced: false } };

  expect(pressesOf(Body({ port, width: "desk", holding: still({ menu: true }) }))).toEqual([
    "Resume",
    "Take over",
    "More",
    "Close",
    "more",
    "earlier",
    "Send",
  ]);
});
