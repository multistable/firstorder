// SPDX-License-Identifier: Apache-2.0
// What a page does with a press while its rows move: a click is at a point, and another row may stand there by
// then. The clock is the test's.
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { Answers, type Holding, STILL, takes, turns, useHolding } from "../src/shell/holding.tsx";
import type { Done } from "../src/shell/port.ts";
import { does, type Running, running } from "./helpers/hook.ts";
import { press } from "./helpers/presses.ts";

/** What the page of these tests holds. */
interface Held {
  readonly words: string;
  readonly all: boolean;
}

/** The page: the rows that it is given to draw, and what it holds. */
type Page = Running<readonly string[], Holding<Held, string>>;

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** Opens a page that draws the rows of two asks, and a third once every one of them is drawn, and lets it stand still. */
async function opened(): Promise<Page> {
  const page = await running<readonly string[], Holding<Held, string>>(
    (rows) =>
      useHolding<Held, string>({ words: "", all: false }, ({ all }) => [
        ...rows,
        ...(all ? ["3"] : []),
      ]),
    ["1", "2"],
  );
  await vi.advanceTimersByTimeAsync(STILL);
  return page;
}

/** Presses the answer of a row, the act of which ends so, and returns how often it was called. */
async function answers({ now }: Page, row: string, ended?: Awaited<Done>): Promise<number> {
  const send = vi.fn<() => Done>(() =>
    ended === undefined ? Promise.withResolvers<never>().promise : Promise.resolve(ended),
  );
  await does(takes(now(), row, { named: "accept", send, of: `c-${row}` }));
  return send.mock.calls.length;
}

const REFUSED = { message: "The card moved on.", code: "stale", class: "conflict" };

/** What moves the rows of a page, by the reader or by anybody. */
const MOVES: readonly (readonly [string, (page: Page) => Promise<unknown>])[] = [
  ["a row went", ({ give }) => give(["2"])],
  ["a row came", ({ give }) => give(["0", "1", "2"])],
  ["two rows changed places", ({ give }) => give(["2", "1"])],
  ["a press brought in a row", ({ now }) => does(turns(now(), { all: true }))],
  ["a mark came in a row", (page) => answers(page, "1")],
  ["a refusal came in a row", (page) => answers(page, "1", REFUSED)],
];

/**
 * No press is taken for half a second after the rows of a page moved.
 *
 * Scenario: a page stands still with two asks, and then its rows move: one goes, one comes, two change their
 * places, a press of the reader's brings one in, and the mark or the refusal of an act comes in one. The reader
 * presses the answer of the second ask at once, then as half a second is all but over, and then as it is.
 *
 * Expected behavior:
 * - the first two presses call nothing, and nothing says that an act is under way;
 * - the third is taken.
 */
test.for(MOVES)("no press is taken for half a second after %s", async ([, moves]) => {
  const page = await opened();
  await moves(page);
  const calls = [await answers(page, "2")];
  await vi.advanceTimersByTimeAsync(STILL - 1);
  calls.push(await answers(page, "2"));
  const isMarked = page.now().sending.has("2");
  await vi.advanceTimersByTimeAsync(1);
  calls.push(await answers(page, "2"));

  expect(calls).toEqual([0, 0, 1]);
  expect(isMarked).toBe(false);
});

/**
 * Rows that are read again and stand as they did hold up no press, and what is written is never held up.
 *
 * Scenario: a page is given the same rows again, and the reader presses an answer at once. Then a row goes, and
 * they write in a box at once.
 *
 * Expected behavior:
 * - the press is taken, and the words are kept.
 */
test("rows that stand as they did hold up no press, and no words are held up", async () => {
  const page = await opened();
  await page.give(["1", "2"]);
  const calls = await answers(page, "2", "done");
  await page.give(["1"]);
  await does(() => {
    page.now().change({ words: "Mind the lag" });
  });

  expect(calls).toBe(1);
  expect(page.now().held.words).toBe("Mind the lag");
});

/**
 * "Read it again" is a press as any other: the second click of an answer that was refused at once does not take it.
 *
 * Scenario: an answer is refused at once, since the card moved on, and that press comes to stand where the answer
 * did. It is pressed at once, and again once half a second is over.
 *
 * Expected behavior:
 * - the first reads nothing, and the refusal stands;
 * - the second reads the page again, and says at which ask, and the refusal goes.
 */
test("Read it again is not taken by the second click of the answer that was refused", async () => {
  const page = await opened();
  const readAgain = vi.fn<(at: string) => void>();
  await answers(page, "1", REFUSED);
  const again = (): Promise<void> =>
    does(() => {
      const holding = page.now();
      const port = { readAgain };
      press(
        Answers({ at: "1", of: "c-1", answers: [], holding, port, size: "small" }),
        "Read it again",
      );
    });
  await again();
  const stood = [page.now().refusal.size, readAgain.mock.calls.length];
  await vi.advanceTimersByTimeAsync(STILL);
  await again();

  expect(stood).toEqual([1, 0]);
  expect(readAgain.mock.calls).toEqual([["1"]]);
  expect(page.now().refusal.size).toBe(0);
});
