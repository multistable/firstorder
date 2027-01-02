// SPDX-License-Identifier: Apache-2.0
// What the calls of a page wait for: an act, until the page shows what it wrote, where the page is kept right;
// and a call of a reading, for its answer and no longer than its time.
import { Unanswered } from "firstorder/send";
import { afterEach, expect, test, vi } from "vitest";

import { actsOn, inTime, PATIENCE, sender } from "../src/shell/server/calls.ts";
import { REFUSED } from "./helpers/card.ts";
import { answerOf } from "./helpers/envelope.ts";
import { CREDENTIALS } from "./helpers/read.ts";
import { inTurn, serve } from "./helpers/serve.ts";

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** The card that each act is on. */
const TO = { org: "quillmoor", card: "c-1", revision: 7 };

/** The answer to a command that wrote two lines. */
const WRITTEN = answerOf({ seqs: [41, 42] });

/**
 * An act is done once the page shows the last line that it wrote, and a refused one waits for nothing.
 *
 * Scenario: the reader takes over a piece, which writes the lines 41 and 42, and the page takes its time to be read
 * again. Then they take it over once more, which is refused.
 *
 * Expected behavior:
 * - the page is told once, of the line 42, and the act is done as the page says that it shows it, and not before;
 * - the refusal is told at once, and the page is told of no line.
 */
test("an act is done once the page shows what it wrote", async () => {
  const shown = Promise.withResolvers<void>();
  const shows = vi.fn<(line: number) => Promise<void>>(() => shown.promise);
  const acts = actsOn(CREDENTIALS, TO, sender(shows));
  serve(inTurn(WRITTEN, REFUSED));
  const ended = vi.fn<(as: unknown) => void>();
  const taken = acts.takeOver().then(ended);
  await vi.waitFor(() => {
    expect(shows).toHaveBeenCalledTimes(1);
  });
  expect(ended).not.toHaveBeenCalled();
  shown.resolve();
  await taken;
  const refused = await acts.takeOver();

  expect(ended.mock.calls).toEqual([["done"]]);
  expect(refused).toMatchObject({ code: REFUSED.error.code });
  expect(shows.mock.calls).toEqual([[42]]);
});

/** Returns a call that is answered after as many milliseconds. */
function answers(after: number): Promise<string> {
  return new Promise((resolve) => {
    setTimeout(() => {
      resolve("answered");
    }, after);
  });
}

/**
 * A call is given up once it took its time, as one that nothing answered, and what it gives after that is dropped.
 *
 * Scenario: one call is answered as its time is all but over, one fails at once, and one is answered a second
 * after its time.
 *
 * Expected behavior:
 * - the first gives its answer, and the second its own fault;
 * - the third fails as its time is over, in the words of a call that nothing answered in time;
 * - no clock runs on for any of them.
 */
test("a call is given up once it took its time", async () => {
  vi.useFakeTimers();
  const fault = new TypeError("no such field");
  const ended = Promise.allSettled([
    inTime(answers(PATIENCE - 1)),
    inTime(Promise.reject(fault)),
    inTime(answers(PATIENCE + 1000)),
  ]);
  await vi.advanceTimersByTimeAsync(PATIENCE);
  const clocks = vi.getTimerCount();

  expect(await ended).toEqual([
    { status: "fulfilled", value: "answered" },
    { status: "rejected", reason: fault },
    { status: "rejected", reason: new Unanswered("Nothing answered in time.") },
  ]);
  expect(clocks).toBe(1);
});
