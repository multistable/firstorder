// SPDX-License-Identifier: Apache-2.0
// What each press of Overview does: one call of its port, or something that opens on the page.
import type { ReactNode } from "react";
import { expect, test, vi } from "vitest";

import { Body } from "../../src/pages/overview/body.tsx";
import { type ActPlace, AT_FIRST, type Drawn, type Held } from "../../src/pages/overview/drawn.ts";
import { offline, today, unfolded } from "../../src/pages/overview/invented.ts";
import { partsAs, wordsOf } from "../helpers/markup.ts";
import { framed, still } from "../helpers/overview.tsx";
import { kept, told } from "../helpers/page.tsx";
import { focusedIn, press, pressesOf } from "../helpers/presses.ts";

/** What a press did: the calls of the port, where each act was taken with what its mark calls it, and each change of what the page holds. */
interface Did {
  readonly calls: unknown[][];
  readonly taken: unknown[];
  readonly changes: unknown[];
}

/** Takes a press of the ordinary day, on a page that holds this. */
function take(words: string, held: Held = AT_FIRST): Did {
  const { acts, calls } = kept(today.acts);
  const { holding, taken, changes } = told<Held, ActPlace>(held);
  press(Body({ port: { ...today, acts }, width: "desk", holding }), words);
  return { calls, taken: taken.map(([at, named]) => [at, named]), changes };
}

/**
 * Each answer of the page is one call of its port, its own, of the ask that it stands in.
 *
 * Scenario: each press that acts is taken once: those of the first three asks, and, once the rest are
 * drawn, those of the question, of the held words and of the pull request.
 *
 * Expected behavior:
 * - each makes one call, of the act that its word names, with the ask's id, and an option where it takes one;
 * - each is taken at its own ask, under the name that its mark is to call it, and changes nothing of what the
 *   page holds.
 */
test("each answer is its own call of the port, of its own ask", () => {
  const acts = [
    take("Sign off"),
    take("Accept"),
    take("Raise to $250"),
    take("Take over"),
    take("By the day they settled", unfolded),
    take("By the day they were made", unfolded),
    take("Pass on", unfolded),
    take("Link it", unfolded),
    take("Not this piece", unfolded),
  ];

  expect(acts.map(({ calls }) => calls)).toEqual([
    [["signOff", "limits-sign-off"]],
    [["accept", "postgres-revision-4"]],
    [["raise", "workers-budget"]],
    [["takeOver", "workers-budget"]],
    [["answer", "refunds-day", "settled"]],
    [["answer", "refunds-day", "made"]],
    [["passOn", "currency-reply"]],
    [["answer", "limits-pull-request", "link"]],
    [["answer", "limits-pull-request", "other"]],
  ]);
  expect(acts.flatMap(({ taken }) => taken)).toEqual([
    ["limits-sign-off", "sign-off"],
    ["postgres-revision-4", "accept"],
    ["workers-budget", "raise"],
    ["workers-budget", "take over"],
    ["refunds-day", "By the day they settled"],
    ["refunds-day", "By the day they were made"],
    ["currency-reply", "pass on"],
    ["limits-pull-request", "Link it"],
    ["limits-pull-request", "Not this piece"],
  ]);
  expect(acts.flatMap(({ changes }) => changes)).toEqual([]);
});

/**
 * While the answer to an ask is sending, its mark stands in the place of that ask's answers alone.
 *
 * Scenario: the ordinary day is drawn, in which the raise of a budget, the third of its asks, is sending.
 *
 * Expected behavior:
 * - the page has every press of the same day with nothing on its way, but that ask's two;
 * - the third ask says that the raise is sending, and no other ask says so of anything.
 */
test("while an answer is sending, its mark takes the place of its own ask's presses", () => {
  const sending = { at: "workers-budget", act: "raise" };
  const day = Body({ port: today, width: "desk", holding: still() });
  const page = Body({ port: today, width: "desk", holding: still(undefined, { sending }) });

  const gone = pressesOf(day).filter((word) => !pressesOf(page).includes(word));
  expect(gone).toEqual(["Raise to $250", "Take over"]);
  expect(pressesOf(page)).toHaveLength(pressesOf(day).length - 2);
  expect(partsAs(page, "k-item").map((lines) => lines.includes('"raise\u00A0· sending"'))).toEqual([
    false,
    false,
    true,
  ]);
});

/**
 * While an answer to one ask of a piece is sending, the answers of its other asks are off and say why, and those of
 * every other piece can be given.
 *
 * Scenario: every ask of the ordinary day is drawn, of which the first and the last are of one piece, while the
 * sign-off of the first is sending.
 *
 * Expected behavior:
 * - of the last ask no answer is a press; each stands in its place, and under them stands why, once;
 * - the page has every other press that it has with nothing on its way, but those of the first ask.
 */
test("while an answer about a piece is sending, its other asks are off, with the reason", () => {
  const sending = { at: "limits-sign-off", act: "sign-off", of: "c-29" };
  const day = Body({ port: today, width: "desk", holding: still(unfolded) });
  const page = Body({ port: today, width: "desk", holding: still(unfolded, { sending }) });

  const own = new Set(["Link it", "Not this piece"]);
  const others = pressesOf(day).filter((word) => !own.has(word));
  expect(others).toHaveLength(pressesOf(day).length - own.size);
  expect(others.slice(0, 2)).toEqual(["Sign off", "Ask for changes"]);
  expect(pressesOf(page)).toEqual(others.slice(2));
  expect(wordsOf(page)).toContain(
    "Link it Not this piece Another act on this piece is on its way. Once it has ended you can answer.",
  );
  expect(partsAs(page, "k-off")).toHaveLength(1);
});

/** Returns whether the words of each ask that the page draws take the focus as they come. */
function focused(held: Held): boolean[] {
  return focusedIn(Body({ port: today, width: "desk", holding: still(held) }), "k-item-body");
}

/**
 * The press under the asks brings in the rest, and puts them back: the words of the first of them take the
 * focus.
 *
 * Scenario: "and 3 more" is taken, then "Show fewer". The page is drawn as each leaves it, and as a state
 * of the check opens it, with every ask and nobody's press.
 *
 * Expected behavior:
 * - neither calls anything of the port;
 * - after the first, the words of the fourth of the six asks take the focus, and no other's;
 * - after the second, and where nobody pressed, none does.
 */
test("the press under the asks brings in the rest, and puts them back", () => {
  const brought = { all: true, brought: "refunds-day" };

  expect([take("and 3 more"), take("Show fewer", brought)]).toEqual([
    { calls: [], taken: [], changes: [[brought]] },
    { calls: [], taken: [], changes: [[AT_FIRST]] },
  ]);
  expect([brought, AT_FIRST, unfolded].map((held) => focused(held))).toEqual([
    [false, false, false, true, false, false],
    [false, false, false],
    [false, false, false, false, false, false],
  ]);
});

/**
 * A press that opens where the reader writes is one call of the port, and no act: Ask for changes, and Edit.
 *
 * Scenario: each is taken once, Edit once every ask is drawn.
 *
 * Expected behavior:
 * - each calls what the port gives for it, with its own ask; nothing is taken, and the page holds what it did.
 */
test("Ask for changes and Edit open what the port gives for them", () => {
  expect([take("Ask for changes"), take("Edit", unfolded)]).toEqual([
    { calls: [["write", "postgres-revision-4"]], taken: [], changes: [] },
    { calls: [["write", "currency-reply"]], taken: [], changes: [] },
  ]);
});

/** Returns the page with the asks of the ordinary day that are left once some are gone, as the answer to one leaves it. */
function after(answered: string, gone: readonly string[], held: Held = AT_FIRST): ReactNode {
  const { holding, taken } = told<Held, ActPlace>(held);
  press(Body({ port: today, width: "desk", holding }), answered);
  const [, , spent] = taken[0] ?? [];
  const { stands } = today;
  const asks = stands.kind === "today" ? stands.asks.filter(({ ask }) => !gone.includes(ask)) : [];
  const port: Drawn["port"] = { ...today, stands: { kind: "today", asks, projects: [] } };
  return Body({ port, width: "desk", holding: still({ ...held, ...spent }) });
}

/**
 * Once the reader's own answer took its ask away, the next one has the focus.
 *
 * Scenario: the first ask of the ordinary day is answered and gone; the third, the last that is drawn; the second,
 * as somebody else answered the third meanwhile; and the last of all. Then the only ask of the day is answered. And
 * the first is answered after a press had brought in another.
 *
 * Expected behavior:
 * - the ask that takes the place of the one that is gone has the focus: the next after it that is still there,
 *   and else the nearest before it;
 * - where none is left the words that nothing needs the reader have it;
 * - the ask that a press had brought in has it no more.
 */
test("the ask after one that was answered has the focus once it is gone", () => {
  const all = ["limits-sign-off", "postgres-revision-4", "workers-budget", "refunds-day"];
  const last = ["currency-reply", "limits-pull-request"];
  const focus = [
    after("Sign off", all.slice(0, 1)),
    after("Raise to $250", all.slice(2, 3)),
    after("Accept", all.slice(1, 3)),
    after("Raise to $250", [...all.slice(2), ...last]),
  ].map((page) => focusedIn(page, "k-item-body"));
  const none = after("Sign off", [...all, ...last]);
  const brought = after("Sign off", all.slice(0, 1), { all: true, brought: "refunds-day" });

  expect(focus).toEqual([
    [true, false, false],
    [false, false, true],
    [false, true, false],
    [false, true],
  ]);
  expect(focusedIn(none, "k-text-m now")).toEqual([true]);
  expect(focusedIn(brought, "k-item-body")).toEqual([true, false, false, false, false]);
  expect(focusedIn(Body({ port: today, width: "desk", holding: still() }), "k-item-body")).toEqual([
    false,
    false,
    false,
  ]);
});

/**
 * While the server is out of reach no answer can be sent, and Try again asks it once more.
 *
 * Scenario: the page is drawn in its frame while the server is out of reach, with every ask, and Try again
 * is taken.
 *
 * Expected behavior:
 * - the presses that the page has are Search, Try again and Show fewer: no answer of an ask is one;
 * - Try again is one call of what the port gives for it.
 */
test("out of reach, Try again is a press and no answer is", () => {
  const tryAgain = vi.fn<() => void>();
  const inForce = { kind: "out-of-reach", read: today.now, tryAgain } as const;
  const page = framed({ ...offline, inForce }, "desk", still(unfolded));
  press(page, "Try again");

  expect(pressesOf(page)).toEqual(["Search⌘K", "Try again", "Show fewer"]);
  expect(tryAgain).toHaveBeenCalledTimes(1);
});

/**
 * An ask that its reader has read again takes the focus, since the press that they took for it is gone.
 *
 * Scenario: the second ask of the ordinary day was refused, since its piece moved on, and the press that stands in the
 * place of its answers is taken.
 *
 * Expected behavior:
 * - the page is read again, for that ask;
 * - the words of that ask take the focus, and no other's.
 */
test("an ask that is read again takes the focus", () => {
  const refused = { message: "The card moved on.", code: "stale", class: "conflict" };
  const at = "postgres-revision-4";
  const refusal = new Map([[at, { act: "accept", of: undefined, refused }]]);
  const readAgain = vi.fn<(at: string) => void>();
  const { holding, changes } = told<Held, ActPlace>(AT_FIRST);
  const port = { ...today, readAgain };
  press(Body({ port, width: "desk", holding: { ...holding, refusal } }), "Read it again");
  const [change] = changes;

  expect(readAgain.mock.calls).toEqual([[at]]);
  expect(change?.[1]).toBe(at);
  expect(focused({ ...AT_FIRST, ...change?.[0] })).toEqual([false, true, false]);
});
