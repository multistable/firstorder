// SPDX-License-Identifier: Apache-2.0
// The area `refusal` of the kit, held by its markup to the board of the design system that draws one:
// no signed screen draws a refusal.
import { expect, test } from "vitest";

import { Refusal, type RefusalDrawn } from "../src/refusal/index.ts";
import { onPage, parts } from "./helpers/page.ts";
import { drawn, signed } from "./helpers/signed.ts";

/** The refusal that the board draws. */
const DRAWN: RefusalDrawn = {
  message: "The piece moved on before your answer arrived.",
  code: "stale_answer",
  class: "conflict",
  retryable: false,
  fix: "Next: read the piece again; its question has changed.",
};

/**
 * A refusal is drawn as the design system's board draws it.
 *
 * Scenario: the refusal of the board, a conflict that is not to be sent again, is drawn with the kit.
 *
 * Expected behavior:
 * - the board draws one refusal, and the kit's is the same.
 */
test("a refusal is drawn as the design system draws it", () => {
  const boards = onPage(signed("k-problem", "additions").map(({ markup }) => markup));

  expect(boards).toHaveLength(1);
  expect(parts([<Refusal key="refusal" refused={DRAWN} />])).toEqual(boards);
});

/**
 * A refusal says what the server wrote and nothing else, and is drawn as a failure where the program
 * failed or did not answer.
 *
 * Scenario: four refusals are drawn: one of each of the two classes that are the program's own fault,
 * one of an older program's, which gives no class, and one of whoever asked, where nothing answered.
 *
 * Expected behavior:
 * - each says its message, then the class, the code and whether to ask again as far as it has them, and
 *   no line for what it lacks;
 * - all but the older program's are drawn as failures.
 */
test("a refusal says no more than it was given, and a failure is drawn as one", () => {
  const said = [
    { message: "Try later.", code: "away", class: "transient", retryable: true },
    { message: "It failed.", code: "bug", class: "bug", retryable: false },
    { message: "It is taken.", code: "taken", retryable: false },
    { message: "Nothing answered." },
  ].map((refused) => drawn(<Refusal refused={refused} />));

  const fault = '<div class="k-problem k-problem--fault"><div class="k-problem-head">';
  expect(said).toEqual([
    `${fault}<span class="k-problem-title">Try later.</span></div><span class="k-problem-meta">transient · away · retryable: yes</span></div>`,
    `${fault}<span class="k-problem-title">It failed.</span></div><span class="k-problem-meta">bug · bug · retryable: no</span></div>`,
    '<div class="k-problem"><div class="k-problem-head"><span class="k-problem-title">It is taken.</span></div><span class="k-problem-meta">taken · retryable: no</span></div>',
    `${fault}<span class="k-problem-title">Nothing answered.</span></div></div>`,
  ]);
});
