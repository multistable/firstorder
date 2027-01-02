// SPDX-License-Identifier: Apache-2.0
// What the page of a piece does of its own as its next port comes, by a clock of the test's: no press is taken for a
// moment after the acts of its head changed, since a click is at a point; and what its reader opened is shut for good
// once the port gives it no more.
import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { paused, takenOver, waiting } from "../../src/pages/piece/invented.ts";
import type { PiecePort } from "../../src/pages/piece/port.ts";
import { STILL } from "../../src/shell/holding.tsx";
import { partsAs } from "../helpers/markup.ts";
import { open, recorded } from "../helpers/piece.tsx";

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

/** An act of the head, and the one that stands in its place once it is done, by its word and its name, with the piece as it is then. */
const TURNED = [
  ["Pause", "Resume", "resume", paused],
  ["Take over", "Hand back", "handBack", takenOver],
] as const;

/**
 * The second click of a double click is never the opposite act.
 *
 * Scenario: a piece that waits to start is paused from its head, or taken over, and is read again as that is done.
 * The press that stands in the place of the first then is pressed at once, as half a second is all but over, and as
 * it is.
 *
 * Expected behavior:
 * - the first two presses send nothing;
 * - the third is one act.
 */
test.for(TURNED)("a press just after %s became %s sends nothing", async (turned) => {
  const [word, other, act, after] = turned;
  const next = recorded(after);
  const { give, takes } = await open(waiting);
  await takes(word);
  await give(next.port);
  await takes(other, 0);
  await takes(other, STILL - 1);
  const early = [...next.calls];
  await takes(other, 1);

  expect(early).toEqual([]);
  expect(next.calls).toEqual([[act]]);
});

/** The piece that waits to start, whose menu holds Close alone, as the app gives it; and the same once it takes none, so that nothing is left under More. */
const { restart: _restart, ...acts } = waiting.acts;
const { close: _close, ...without } = acts;
const takesClose: PiecePort = { ...waiting, acts };
const takesNone: PiecePort = { ...waiting, acts: without };

/** What a press opens at a desk, by the presses that open it, the last of them last; and the part that the page draws of it. */
const OPENED = [
  ["the second step of Close", ["More", "Close"], "k-preview"],
  ["the menu", ["More"], "k-chooser"],
] as const;

/**
 * What its reader opened is shut for good once the port does not give it, and nothing opens without a press.
 *
 * Scenario: the second step of Close stands open, and then the menu that holds Close alone. The page is given a port
 * without Close, as once somebody else closed the piece, and then one with it again. Close is taken once more.
 *
 * Expected behavior:
 * - with the second port what was open is gone, and with the third it is not there again, so that it takes the focus
 *   from nothing;
 * - it opens again by a press, as it did at first.
 */
test.for(OPENED)("%s is shut for good once the piece takes no Close", async ([, by, part]) => {
  const { now, give, takes } = await open(takesClose);
  const opens = async (): Promise<void> => {
    for (const word of by) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one press at a time, as a hand gives them
      await takes(word);
    }
  };
  const stands = (): number => partsAs(now(), part).length;
  await opens();
  const stood = [stands()];
  for (const port of [takesNone, takesClose]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- one port after the other
    await give(port);
    stood.push(stands());
  }
  await opens();
  stood.push(stands());

  expect(stood).toEqual([1, 0, 0, 1]);
});

/**
 * Send is quiet beside the second step of Close, and only while that is drawn.
 *
 * Scenario: the second step of Close is opened, and the page is given a port without Close.
 *
 * Expected behavior:
 * - Send is the page's filled button before, quiet beside the step, and filled again once the step is gone.
 */
test("Send is filled again once the step of Close is gone", async () => {
  const { now, give, takes } = await open(takesClose);
  const send = (): string | undefined =>
    partsAs(now(), "k-comment-box")
      .flat()
      .find((line) => line.startsWith("button "));
  const looks = [send()];
  await takes("More");
  await takes("Close");
  looks.push(send());
  await give(takesNone);
  looks.push(send());

  const filled = "button .k-button .k-button--small type=button";
  const quiet = "button .k-button .k-button--quiet .k-button--small type=button";
  expect(looks).toEqual([filled, quiet, filled]);
});
