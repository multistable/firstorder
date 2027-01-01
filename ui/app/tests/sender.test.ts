// SPDX-License-Identifier: Apache-2.0
// When an act is done on a page that is kept right: once the page shows what the act wrote.
import { afterEach, expect, test, vi } from "vitest";

import { actsOn, sender } from "../src/shell/calls.ts";
import { inTurn, REFUSED } from "./helpers/card.ts";
import { CREDENTIALS } from "./helpers/read.ts";
import { serve } from "./helpers/serve.ts";

afterEach(() => {
  vi.unstubAllGlobals();
});

/** The card that each act is on. */
const TO = { org: "quillmoor", card: "c-1", revision: 7 };

/** The answer to a command that wrote two lines. */
const WRITTEN = {
  ok: true,
  command: "take",
  result: { seqs: [41, 42] },
  next_actions: [],
};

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
